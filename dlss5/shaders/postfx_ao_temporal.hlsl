// SPDX-License-Identifier: MIT
//
// AO temporal accumulation at the AO resolution: aoRaw + last frame's history -> this frame's history
// (ping-pong, x = AO, y = view depth, z = frames accumulated). The noise in GtaoCS changes every frame,
// so the running average converges on the integral the few slices only sample.
//
// Reprojection: the Motion slot (previous minus current position, pixels, without jitter) gives where
// the surface was. History taps are bilinear, each kept only when its depth fits this surface: either
// the depth the point had last frame if the world stood still (prev_view_proj, constants prevW), or
// the depth it has now (it moves with the camera, like the player's car in the chase view). Off-screen
// and rejected history, camera cuts and new configurations start over from the raw value.
//
// t0 aoRaw, t1 last frame's history, t2 motion slot, t3 normalDepth; u0 this frame's history.

#include "postfx_common.hlsli"

Texture2D<float2> t_aoRaw : register(t0);
Texture2D<float4> t_history : register(t1);
Texture2D<float2> t_motion : register(t2);
Texture2D<float4> t_normalDepth : register(t3);
RWTexture2D<float4> u_history : register(u0);

[numthreads(8, 8, 1)]
void AoTemporalCS(uint2 id : SV_DispatchThreadID) {
  const uint2 aoSize = uint2(g.aoSize.xy);
  if (any(id >= aoSize)) return;
  const float2 raw = t_aoRaw.Load(int3(id, 0));
  const float viewZ = raw.y;
  if (viewZ <= 0.0) {
    u_history[id] = float4(1.0, 0.0, 0.0, 0.0);
    return;
  }
  float ao = raw.x;
  float frames = 1.0;
  const float scale = g.aoSize.z;
  const int2 p = int2(id * uint(scale));
  if ((g.frame.w & PFX_FLAG_RESET_HISTORY) == 0u) {
    const float2 motion = t_motion.Load(int3(p, 0)) * g.jitter.zw;
    const float2 previous = float2(p) + 0.5 + motion;
    if (all(isfinite(previous)) && all(previous >= 0.0) && all(previous < g.size.xy)) {
      const float3 position = ViewPosition(float2(p) + 0.5, viewZ);
      const float3 normal = t_normalDepth.Load(int3(p, 0)).xyz;
      const float expectedZ = dot(g.prevW, float4(position, 1.0));
      // Seen at a grazing angle, depth changes fast from texel to texel: allow more there.
      const float tolerance = g.temporal.z * (1.0 + 3.0 * (1.0 - abs(dot(normal, normalize(-position)))));
      // AO texel t stands for the full-res pixel centre t * scale + 0.5.
      const float2 u = (previous - 0.5) / scale;
      const int2 base = int2(floor(u));
      const float2 f = u - float2(base);
      float4 sum = 0.0;
      float weightSum = 0.0;
      [unroll] for (uint i = 0; i < 4; ++i) {
        const int2 o = int2(i & 1, i >> 1);
        const int2 t = base + o;
        if (any(t < 0) || any(t >= int2(aoSize))) continue;
        const float4 h = t_history.Load(int3(t, 0));
        const bool fits = h.y > 0.0 && (abs(h.y - expectedZ) < tolerance * max(expectedZ, 1e-3) || abs(h.y - viewZ) < tolerance * viewZ);
        if (!fits) continue;
        const float2 b = lerp(1.0 - f, f, float2(o));
        const float w = b.x * b.y;
        sum += w * h;
        weightSum += w;
      }
      if (weightSum > 0.01) {
        const float4 history = sum / weightSum;
        frames = min(history.z + 1.0, g.temporal.y);
        const float alpha = max(1.0 / frames, 1.0 - g.temporal.x);
        ao = lerp(history.x, raw.x, alpha);
      }
    }
  }
  u_history[id] = float4(ao, viewZ, frames, 0.0);
}
