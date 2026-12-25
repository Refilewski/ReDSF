// SPDX-License-Identifier: MIT
//
// Screen-space GI, ray march: one ray per texel and frame, cosine-weighted over the hemisphere around
// the normal and up to g.gi.y metres long. The mean over many rays is then the light that surfaces
// nearby throw onto this one (their radiance on screen, weighted as a diffuse surface receives it).
//
// The march is the one of postfx_ssr_trace.hlsl with fewer and longer steps, since a diffuse bounce needs
// the colour of what lies around, not its outline. A ray that meets nothing (sky, off screen, hidden,
// too far) adds nothing: the game's own ambient light already holds the sky.
//
// t0 depth slot, t1 normalDepth, t2 colorHalf, t3 colorLow; u0 giRaw (rgb radiance, 0 on a miss, a view
// depth of the receiving surface, 0 = no GI here).

#include "postfx_gi.hlsli"

Texture2D<float> t_depth : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
Texture2D<float4> t_colorHalf : register(t2);
Texture2D<float4> t_colorLow : register(t3);
RWTexture2D<float4> u_raw : register(u0);

static const int kSteps = 16;
static const int kRefineSteps = 3;
static const float kMinStride = 1.5;     // px
static const float kStepExponent = 1.7;  // step positions (i / steps) ^ exponent
static const float kEdgeFade = 0.04;     // of the screen, towards its borders

struct Ray {
  float2 start, delta;  // px
  float k0, dk;         // 1 / view depth at t = 0 and its change to t = 1
  float3 origin, normal;
};

float RayDepth(Ray r, float t) { return 1.0 / (r.k0 + r.dk * t); }

// How far behind the depth buffer the ray is at t (m); negative in front of it, over the sky and over
// the receiving surface's own plane.
float Behind(Ray r, float t, out float sceneZ) {
  const int2 p = int2(r.start + r.delta * t);
  const float z = t_depth.Load(int3(p, 0));
  sceneZ = 0.0;
  if (!IsSurface(z)) return -1.0;
  sceneZ = LinearDepth(z);
  const float3 offset = ViewPosition(float2(p) + 0.5, sceneZ) - r.origin;
  if (dot(offset, r.normal) < 0.02 + 0.008 * length(offset)) return -1.0;
  return RayDepth(r, t) - sceneZ;
}

[numthreads(8, 8, 1)]
void GiTraceCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= GiSize())) return;
  const int2 p = int2(id * GiScale());
  u_raw[id] = 0.0;
  const float hardwareDepth = t_depth.Load(int3(p, 0));
  if (!IsSurface(hardwareDepth)) return;
  const float viewZ = LinearDepth(hardwareDepth);
  if (GiFade(viewZ) <= 0.0) return;
  u_raw[id] = float4(0.0, 0.0, 0.0, viewZ);

  const float3 n = t_normalDepth.Load(int3(p, 0)).xyz;
  const float3 position = ViewPosition(float2(p) + 0.5, viewZ);
  const float frameShift = 5.588238 * float(g.frame.x & 63u);
  const float u = InterleavedGradientNoise(float2(id) + frameShift);
  const float v = frac(R2Dither(float2(id)) + 0.61803399 * float(g.frame.x & 255u));
  const float start = InterleavedGradientNoise(float2(id.yx) + 37.0 + frameShift);
  float3 t1, t2;
  Tangents(n, t1, t2);
  float2 dir;
  sincos(2.0 * kPi * v, dir.y, dir.x);
  const float3 r = normalize(sqrt(u) * (dir.x * t1 + dir.y * t2) + sqrt(max(1.0 - u, 1e-3)) * n);

  Ray ray;
  ray.normal = n;
  ray.origin = position;
  const float3 from = position + n * (0.005 + 0.0005 * viewZ);
  const float nearZ = 1.05 * g.proj.x;
  float reach = g.gi.y;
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
    const float t = pow((float(i) + start) / float(steps), kStepExponent);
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
      if (hiBehind < 0.2 + 0.01 * hiZ + 2.0 * travelled) {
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
  const float2 uv = hitPixel * g.size.zw;
  const float2 border = min(uv, 1.0 - uv);
  const float distance = length(ViewPosition(hitPixel, hitZ) - position);
  float weight = smoothstep(0.0, kEdgeFade, border.x) * smoothstep(0.0, kEdgeFade, border.y);
  weight *= 1.0 - smoothstep(0.8, 1.0, distance / g.gi.y);
  // The ray meets the back of what the camera sees the front of: that side's colour is not on screen.
  const float3 hitNormal = t_normalDepth.Load(int3(int2(hitPixel), 0)).xyz;
  weight *= smoothstep(-0.1, 0.1, -dot(hitNormal, r));
  if (weight <= 0.0) return;

  // Lamps and the sun's glints are a few pixels that few rays find: without a limit they would crawl.
  float3 colour = max(Sanitize(t_colorHalf.SampleLevel(s_linear, uv, 0.0)).rgb, 0.0);
  const float local = max(Luma(t_colorLow.SampleLevel(s_linear, uv, 0.0).rgb), Luma(t_colorLow.Load(int3(p / 16, 0)).rgb));
  colour *= min(1.0, g.giTune.z * max(local, 1e-4) / max(Luma(colour), 1e-6));
  u_raw[id] = float4(colour * weight, viewZ);
}
