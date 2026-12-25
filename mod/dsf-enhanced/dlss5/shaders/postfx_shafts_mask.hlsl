// SPDX-License-Identifier: MIT
//
// Sun shafts, the source: what lights the haze is the sky around the sun, so every quarter-res texel keeps
// its sky pixels' colour, weighted by how close they are to the sun (a lobe of about 15 degrees), and
// nothing where a surface is in front. Buildings and trees cut the shafts out of it in the next pass.
// The sun's own disc is limited against its surroundings: the light must come from an area, not a point,
// or a sun that slips behind a lamp post would switch the shafts on and off.
//
// t0 depth slot, t1 colour slot, t2 colorLow; u0 shafts0 (rgb, a the sky's share of the texel).

#include "postfx_common.hlsli"

Texture2D<float> t_depth : register(t0);
Texture2D<float4> t_color : register(t1);
Texture2D<float4> t_colorLow : register(t2);
RWTexture2D<float4> u_shafts : register(u0);

static const float kMaxRelativeLuma = 4.0;

[numthreads(8, 8, 1)]
void ShaftsMaskCS(uint2 id : SV_DispatchThreadID) {
  const uint2 fullSize = uint2(g.size.xy);
  if (any(id * 4 >= fullSize)) return;
  const float limit = kMaxRelativeLuma * max(Luma(t_colorLow.Load(int3(id / 4, 0)).rgb), 1e-4);
  float3 sum = 0.0;
  float sky = 0.0, count = 0.0;
  [unroll] for (uint y = 0; y < 4; ++y) {
    [unroll] for (uint x = 0; x < 4; ++x) {
      const uint2 p = id * 4 + uint2(x, y);
      if (any(p >= fullSize)) continue;
      count += 1.0;
      if (t_depth.Load(int3(p, 0)) < 1.0) continue;
      const float3 c = max(Sanitize(t_color.Load(int3(p, 0))).rgb, 0.0);
      sum += c * min(1.0, limit / max(Luma(c), 1e-6));
      sky += 1.0;
    }
  }
  const float3 direction = normalize(ViewPosition(float2(id * 4) + 2.0, 1.0));
  const float lobe = exp(-g.shaftsTune.x * (1.0 - dot(direction, g.sunRay.xyz)));
  u_shafts[id] = float4(Sanitize(sum * lobe / max(count, 1.0)), sky / max(count, 1.0));
}
