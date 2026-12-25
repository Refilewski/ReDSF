// SPDX-License-Identifier: MIT
//
// Post-FX colour downsample: colour -> colorHalf (2x2 average, for later passes) and colorLow (16x16
// average, the composite's local brightness reference). colorHalf's alpha is 1 where the texel's first pixel,
// the one SSR and GI stand on, is a reflecting surface (IsReflective), else 0. One thread per colorHalf texel, one group (8x8
// of them, 16x16 full-res pixels) per colorLow texel.
//
// t0 colour slot; u0 colorHalf, u1 colorLow.

#include "postfx_common.hlsli"

Texture2D<float4> t_color : register(t0);
RWTexture2D<float4> u_colorHalf : register(u0);
RWTexture2D<float4> u_colorLow : register(u1);

groupshared float4 s_low[64];

[numthreads(8, 8, 1)]
void DownsampleCS(uint2 id : SV_DispatchThreadID, uint2 group : SV_GroupID, uint index : SV_GroupIndex) {
  const uint2 fullSize = uint2(g.size.xy);
  const uint2 halfSize = (fullSize + 1) / 2;
  float4 low = 0.0;
  if (all(id < halfSize)) {
    float3 sum = 0.0;
    float count = 0.0;
    [unroll] for (uint i = 0; i < 4; ++i) {
      const uint2 q = id * 2 + uint2(i & 1, i >> 1);
      if (all(q < fullSize)) {
        sum += Sanitize(t_color.Load(int3(q, 0)).rgb);
        count += 1.0;
      }
    }
    const float3 average = sum / max(count, 1.0);
    u_colorHalf[id] = float4(average, IsReflective(t_color.Load(int3(id * 2, 0)).a) ? 1.0 : 0.0);
    // The local reference is a brightness level, so one very bright texel (the sun, a lamp) must not
    // pull up a whole block: weight by 1 / (1 + luma) (Karis's average).
    const float w = 1.0 / (1.0 + max(Luma(average), 0.0));
    low = float4(average * w, w);
  }
  s_low[index] = low;
  GroupMemoryBarrierWithGroupSync();
  [unroll] for (uint stride = 32; stride > 0; stride >>= 1) {
    if (index < stride) s_low[index] += s_low[index + stride];
    GroupMemoryBarrierWithGroupSync();
  }
  if (index == 0) u_colorLow[group] = float4(s_low[0].rgb / max(s_low[0].w, 1e-6), 1.0);
}
