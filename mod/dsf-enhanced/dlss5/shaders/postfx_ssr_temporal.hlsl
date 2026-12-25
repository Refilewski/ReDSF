// SPDX-License-Identifier: MIT
//
// SSR temporal accumulation at half resolution: ssrRaw + last frame's history -> this frame's.
//
// Reprojection: a reflection does not move with the road it is seen on but like an object behind it, the
// mirror image at the surface's distance plus the hit's along the view ray. In a static world that
// virtual point keeps its place, so prev_view_proj says where it was last frame. Where the Motion slot
// disagrees with the static world (a moving car's roof), or nothing was hit near the texel, the surface's
// own motion is used. The history is then clamped to the mean and deviation of the raw 3x3
// neighbourhood, which drops what moving cars left behind; its surface depth only has to be plausible.
//
// t0 ssrRaw, t1 ssrHit, t2 and t3 last frame's history and its info, t4 motion slot; u0 this frame's
// history (premultiplied as ssrRaw), u1 its info (view depth, frames accumulated).

#include "postfx_ssr.hlsli"

Texture2D<float4> t_raw : register(t0);
Texture2D<float2> t_hit : register(t1);
Texture2D<float4> t_history : register(t2);
Texture2D<float2> t_info : register(t3);
Texture2D<float2> t_motion : register(t4);
RWTexture2D<float4> u_history : register(u0);
RWTexture2D<float2> u_info : register(u1);

static const float kClampDeviations = 1.5;

// Where a view-space position of this frame's static world was last frame, in this frame's jittered
// raster (no camera motion: the same pixel); false behind the camera.
bool PreviousPixel(float3 position, out float2 pixel) {
  const float4 p = float4(position, 1.0);
  const float w = dot(g.prevW, p);
  pixel = 0.0;
  if (w <= 1e-3) return false;
  const float2 ndc = float2(dot(g.prevX, p), dot(g.prevY, p)) / w;
  pixel = float2(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * g.size.xy + g.jitter.xy;
  return true;
}

[numthreads(8, 8, 1)]
void SsrTemporalCS(uint2 id : SV_DispatchThreadID) {
  const int2 size = int2(SsrSize());
  if (any(int2(id) >= size)) return;
  const float viewZ = t_hit.Load(int3(id, 0)).x;
  if (viewZ <= 0.0) {
    u_history[id] = 0.0;
    u_info[id] = 0.0;
    return;
  }
  const float4 raw = t_raw.Load(int3(id, 0));
  float4 result = raw;
  float frames = 1.0;
  if ((g.frame.w & PFX_FLAG_RESET_SSR) == 0u) {
    float4 sum = 0.0, sum2 = 0.0;
    float count = 0.0, hitSum = 0.0, hitWeight = 0.0;
    [unroll] for (int dy = -1; dy <= 1; ++dy) {
      [unroll] for (int dx = -1; dx <= 1; ++dx) {
        const int2 q = int2(id) + int2(dx, dy);
        if (any(q < 0) || any(q >= size)) continue;
        const float2 hit = t_hit.Load(int3(q, 0));
        if (hit.x <= 0.0) continue;
        const float4 c = t_raw.Load(int3(q, 0));
        sum += c;
        sum2 += c * c;
        count += 1.0;
        hitSum += c.a * hit.y;
        hitWeight += c.a;
      }
    }
    const float4 mean = sum / max(count, 1.0);
    const float4 deviation = sqrt(max(sum2 / max(count, 1.0) - mean * mean, 0.0));

    const float2 pixel = float2(id * kSsrScale) + 0.5;
    const float3 position = ViewPosition(pixel, viewZ);
    const float2 motion = t_motion.Load(int3(id * kSsrScale, 0)) * g.jitter.zw;
    float2 previous = pixel + motion;
    float2 still, mirrored;
    const bool isStatic = PreviousPixel(position, still) && all(abs(still - previous) < 1.0);
    if (isStatic && hitWeight > 0.05 && PreviousPixel(position + normalize(position) * (hitSum / hitWeight), mirrored)) previous = mirrored;

    if (all(isfinite(previous)) && all(previous >= 0.0) && all(previous < g.size.xy)) {
      const float2 u = (previous - 0.5) / float(kSsrScale);
      const int2 base = int2(floor(u));
      const float2 f = u - float2(base);
      float4 historySum = 0.0;
      float framesSum = 0.0, weightSum = 0.0;
      [unroll] for (uint i = 0; i < 4; ++i) {
        const int2 o = int2(i & 1, i >> 1);
        const int2 t = base + o;
        if (any(t < 0) || any(t >= size)) continue;
        const float2 info = t_info.Load(int3(t, 0));
        if (info.x <= 0.5 * viewZ || info.x >= 2.0 * viewZ) continue;
        const float2 w2 = lerp(1.0 - f, f, float2(o));
        const float w = w2.x * w2.y;
        historySum += w * t_history.Load(int3(t, 0));
        framesSum += w * info.y;
        weightSum += w;
      }
      if (weightSum > 0.01) {
        const float4 history = clamp(historySum / weightSum, mean - kClampDeviations * deviation, mean + kClampDeviations * deviation);
        frames = min(framesSum / weightSum + 1.0, g.temporal.y);
        result = lerp(history, raw, max(1.0 / frames, 1.0 - g.temporal.x));
      }
    }
  }
  u_history[id] = max(Sanitize(result), 0.0);
  u_info[id] = float2(viewZ, frames);
}
