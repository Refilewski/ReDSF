// SPDX-License-Identifier: MIT
//
// GI temporal accumulation at the GI resolution: giRaw + last frame's history -> this frame's.
//
// Diffuse light stays on the surface that receives it, so the history is reprojected and checked as the
// AO's is (postfx_ao_temporal.hlsl): the Motion slot says where the surface was, its depth must fit either
// the static world or a surface that moves with the camera. The history is not limited to the raw
// neighbourhood as the SSR's is: near a small source few rays hit anything, a neighbourhood without a hit
// is normal there, and the limit would take most of that light away. The light of a car that has left
// fades with the history instead (about ten frames at the default weight).
//
// t0 giRaw, t1 and t2 last frame's history and its length, t3 motion slot, t4 normalDepth; u0 this frame's
// history (rgb radiance, a view depth), u1 its length (frames / g.temporal.y).

#include "postfx_gi.hlsli"

Texture2D<float4> t_raw : register(t0);
Texture2D<float4> t_history : register(t1);
Texture2D<float> t_frames : register(t2);
Texture2D<float2> t_motion : register(t3);
Texture2D<float4> t_normalDepth : register(t4);
RWTexture2D<float4> u_history : register(u0);
RWTexture2D<float> u_frames : register(u1);

[numthreads(8, 8, 1)]
void GiTemporalCS(uint2 id : SV_DispatchThreadID) {
  const int2 size = int2(GiSize());
  if (any(int2(id) >= size)) return;
  const float4 raw = t_raw.Load(int3(id, 0));
  const float viewZ = raw.a;
  if (viewZ <= 0.0) {
    u_history[id] = 0.0;
    u_frames[id] = 0.0;
    return;
  }
  float3 result = raw.rgb;
  float frames = 1.0;
  if ((g.frame.w & PFX_FLAG_RESET_GI) == 0u) {
    const float scale = float(GiScale());
    const int2 p = int2(id * GiScale());
    const float2 previous = float2(p) + 0.5 + t_motion.Load(int3(p, 0)) * g.jitter.zw;
    if (all(isfinite(previous)) && all(previous >= 0.0) && all(previous < g.size.xy)) {
      const float3 position = ViewPosition(float2(p) + 0.5, viewZ);
      const float3 normal = t_normalDepth.Load(int3(p, 0)).xyz;
      const float expectedZ = dot(g.prevW, float4(position, 1.0));
      const float tolerance = g.temporal.z * (1.0 + 3.0 * (1.0 - abs(dot(normal, normalize(-position)))));
      const float2 u = (previous - 0.5) / scale;
      const int2 base = int2(floor(u));
      const float2 f = u - float2(base);
      float3 historySum = 0.0;
      float framesSum = 0.0, weightSum = 0.0;
      [unroll] for (uint i = 0; i < 4; ++i) {
        const int2 o = int2(i & 1, i >> 1);
        const int2 t = base + o;
        if (any(t < 0) || any(t >= size)) continue;
        const float4 h = t_history.Load(int3(t, 0));
        const bool fits = h.a > 0.0 && (abs(h.a - expectedZ) < tolerance * max(expectedZ, 1e-3) || abs(h.a - viewZ) < tolerance * viewZ);
        if (!fits) continue;
        const float2 w2 = lerp(1.0 - f, f, float2(o));
        const float w = w2.x * w2.y;
        historySum += w * h.rgb;
        framesSum += w * t_frames.Load(int3(t, 0));
        weightSum += w;
      }
      if (weightSum > 0.01) {
        frames = min(framesSum / weightSum * g.temporal.y + 1.0, g.temporal.y);
        result = lerp(historySum / weightSum, raw.rgb, max(1.0 / frames, 1.0 - g.temporal.x));
      }
    }
  }
  u_history[id] = float4(max(Sanitize(result), 0.0), viewZ);
  u_frames[id] = saturate(frames / g.temporal.y);
}
