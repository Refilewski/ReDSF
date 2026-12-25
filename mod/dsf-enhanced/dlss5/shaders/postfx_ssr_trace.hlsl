// SPDX-License-Identifier: MIT
//
// Screen-space reflections, ray march at half resolution: one ray per texel and frame, reflected off a
// slightly tilted normal (g.ssrTune.y, the width of the lobe) so that the temporal pass and the filter
// average a blurred reflection, longer towards the viewer.
//
// The ray is marched along its line on the screen, where 1 / view depth is linear, in up to kSteps steps
// that grow with the distance (contact reflections need the short ones) and start at a per-frame
// dither. A step behind the depth buffer after one in front of it is refined by bisection and counts as
// a hit only when the ray then lies within the thickness behind the surface; otherwise the ray passed
// behind something in front and marches on. What lies in the reflecting surface's own plane never
// counts: at shallow angles a pixel of it spans metres of depth and would reflect itself.
// A ray that finds nothing (sky, off screen, hidden) leaves the pixel as the game drew it, with
// the reflection of its own cube map.
//
// t0 depth slot, t1 normalDepth, t2 colorHalf, t3 colorLow; u0 ssrRaw (rgb reflected colour times
// confidence, a confidence), u1 ssrHit (x view depth of the reflecting surface, 0 = does not reflect,
// y distance to the hit in metres).

#include "postfx_ssr.hlsli"

Texture2D<float> t_depth : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
Texture2D<float4> t_colorHalf : register(t2);
Texture2D<float4> t_colorLow : register(t3);
RWTexture2D<float4> u_raw : register(u0);
RWTexture2D<float2> u_hit : register(u1);

static const int kSteps = 48;
static const int kRefineSteps = 6;
static const float kMinStride = 1.5;      // px
static const float kStepExponent = 1.5;   // step positions (i / steps) ^ exponent
static const float kEdgeFade = 0.08;      // of the screen, towards its borders
static const float kMaxRelativeLuma = 12.0;  // of the local average: single sparks would crawl

struct Ray {
  float2 start, delta;  // px
  float k0, dk;         // 1 / view depth at t = 0 and its change to t = 1
  float3 origin, normal;
};

float RayDepth(Ray r, float t) { return 1.0 / (r.k0 + r.dk * t); }

// How far behind the depth buffer the ray is at t (m); negative in front of it, over the sky and over
// the reflecting surface's own plane.
float Behind(Ray r, float t, out float sceneZ) {
  const float2 s = r.start + r.delta * t;
  const int2 p = int2(s);
  const float z = t_depth.Load(int3(p, 0));
  sceneZ = 0.0;
  if (!IsSurface(z)) return -1.0;
  sceneZ = LinearDepth(z);
  const float3 offset = ViewPosition(float2(p) + 0.5, sceneZ) - r.origin;
  if (dot(offset, r.normal) < 0.03 + 0.008 * length(offset)) return -1.0;
  return RayDepth(r, t) - sceneZ;
}

[numthreads(8, 8, 1)]
void SsrTraceCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= SsrSize())) return;
  const int2 p = int2(id * kSsrScale);
  u_raw[id] = 0.0;
  u_hit[id] = 0.0;
  const float hardwareDepth = t_depth.Load(int3(p, 0));
  if (!IsSurface(hardwareDepth)) return;
  const float viewZ = LinearDepth(hardwareDepth);
  if (SsrSurface(t_colorHalf.Load(int3(id, 0)).a > 0.5, viewZ) <= 0.0) return;
  const float3 n = SmoothNormal(t_normalDepth, p, float4(t_normalDepth.Load(int3(p, 0)).xyz, viewZ));
  u_hit[id] = float2(viewZ, 0.0);

  const float3 position = ViewPosition(float2(p) + 0.5, viewZ);
  const float3 view = normalize(position);

  const float frameShift = 5.588238 * float(g.frame.x & 63u);
  const float noiseA = InterleavedGradientNoise(float2(id) + frameShift);
  const float noiseB = frac(R2Dither(float2(id)) + 0.61803399 * float(g.frame.x & 255u));
  const float noiseC = InterleavedGradientNoise(float2(id.yx) + 71.0 + frameShift);

  // A slope distribution like GGX's, its long tail cut at u = 0.85; tangents as in Duff et al. 2017.
  const float s = n.z >= 0.0 ? 1.0 : -1.0;
  const float a = -1.0 / (s + n.z);
  const float b = n.x * n.y * a;
  const float3 t1 = float3(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
  const float3 t2 = float3(b, s + n.y * n.y * a, -n.y);
  const float u = 0.85 * noiseA;
  const float slope = g.ssrTune.y * sqrt(u / (1.0 - u));
  float2 dir;
  sincos(2.0 * kPi * noiseB, dir.y, dir.x);
  const float3 tilted = normalize(n + slope * (dir.x * t1 + dir.y * t2));
  float3 r = reflect(view, tilted);
  const float below = dot(r, n);
  if (below < 0.0) r -= 2.0 * below * n;

  Ray ray;
  ray.normal = n;
  ray.origin = position;
  const float3 from = position + n * (0.005 + 0.0005 * viewZ);
  const float nearZ = 1.05 * g.proj.x;
  float reach = g.ssr.y;
  if (from.z <= nearZ) return;
  if (r.z < 0.0) reach = min(reach, (nearZ - from.z) / r.z);
  const float3 to = from + r * reach;
  ray.start = ProjectToPixel(from);
  ray.delta = ProjectToPixel(to) - ray.start;
  ray.k0 = 1.0 / from.z;
  ray.dk = 1.0 / to.z - ray.k0;
  const float2 low = 0.5, high = g.size.xy - 0.5;
  if (any(ray.start < low) || any(ray.start > high)) return;
  // Clip the line at the screen's borders.
  const float2 safe = select(abs(ray.delta) < 1e-4, (float2)1e-4, ray.delta);
  const float2 room = select(safe > 0.0, high - ray.start, low - ray.start) / safe;
  const float clip = saturate(min(room.x, room.y));
  ray.delta *= clip;
  ray.dk *= clip;
  const float pixels = max(abs(ray.delta.x), abs(ray.delta.y));
  if (pixels < 1.0) return;

  const int steps = clamp(int(pixels / kMinStride), 4, kSteps);
  float before = 0.0;
  bool wasBehind = false;
  float hitT = -1.0, hitZ = 0.0;
  [loop] for (int i = 0; i < steps; ++i) {
    const float t = pow((float(i) + noiseC) / float(steps), kStepExponent);
    float sceneZ;
    const float behind = Behind(ray, t, sceneZ);
    const bool isBehind = behind > 0.0;
    if (isBehind) {
      float lo = before, hi = t, hiBehind = behind, hiZ = sceneZ;
      if (!wasBehind) {
        [loop] for (int k = 0; k < kRefineSteps; ++k) {
          const float mid = 0.5 * (lo + hi);
          float midZ;
          const float midBehind = Behind(ray, mid, midZ);
          if (midBehind > 0.0) {
            hi = mid;
            hiBehind = midBehind;
            hiZ = midZ;
          } else {
            lo = mid;
          }
        }
      }
      const float travelled = wasBehind ? 0.0 : abs(RayDepth(ray, hi) - RayDepth(ray, lo));
      if (hiBehind < 0.15 + 0.01 * hiZ + 2.0 * travelled) {
        hitT = hi;
        hitZ = hiZ;
        break;
      }
    }
    wasBehind = isBehind;
    before = t;
  }
  if (hitT < 0.0) return;

  const float2 hitPixel = ray.start + ray.delta * hitT;
  const float distance = length(ViewPosition(hitPixel, hitZ) - position);
  const float2 uv = hitPixel * g.size.zw;
  const float2 border = min(uv, 1.0 - uv);
  float confidence = smoothstep(0.0, kEdgeFade, border.x) * smoothstep(0.0, kEdgeFade, border.y);
  confidence *= 1.0 - smoothstep(0.7, 1.0, distance / g.ssr.y);
  // The ray meets the back of what the camera sees the front of: that side's colour is not on screen.
  const float3 hitNormal = t_normalDepth.Load(int3(int2(hitPixel), 0)).xyz;
  confidence *= smoothstep(-0.1, 0.1, -dot(hitNormal, r));
  if (confidence <= 0.0) return;

  float3 colour = max(Sanitize(t_colorHalf.SampleLevel(s_linear, uv, 0.0)).rgb, 0.0);
  const float local = max(Luma(t_colorLow.SampleLevel(s_linear, uv, 0.0).rgb), Luma(t_colorLow.Load(int3(p / 16, 0)).rgb));
  colour *= min(1.0, kMaxRelativeLuma * max(local, 1e-4) / max(Luma(colour), 1e-6));
  u_raw[id] = float4(colour * confidence, confidence);
  u_hit[id] = float2(viewZ, distance);
}
