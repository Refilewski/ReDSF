// SPDX-License-Identifier: MIT
//
// Contact shadows, spatial filter: the trace's dither repeats its whole range in every 3x3 pixels, so their
// mean is the shadow without the pattern. Pixels of another surface (by the distance from this one's
// tangent plane) do not count, or a lit body panel would pick up the shadow on the road behind it.
//
// t0 contactRaw, t1 normalDepth; u0 contactFull.

#include "postfx_contact.hlsli"

Texture2D<float> t_raw : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
RWTexture2D<float> u_contact : register(u0);

[numthreads(8, 8, 1)]
void ContactFilterCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  const float4 nd = t_normalDepth.Load(int3(id, 0));
  if (ContactFade(nd.w) <= 0.0) {
    u_contact[id] = 1.0;
    return;
  }
  const float3 position = ViewPosition(float2(id) + 0.5, nd.w);
  const float tolerance = g.temporal.w * nd.w + 0.01;
  float sum = 0.0, weightSum = 0.0;
  [unroll] for (int dy = -1; dy <= 1; ++dy) {
    [unroll] for (int dx = -1; dx <= 1; ++dx) {
      const int2 p = int2(id) + int2(dx, dy);
      if (any(p < 0) || any(p >= int2(g.size.xy))) continue;
      const float4 other = t_normalDepth.Load(int3(p, 0));
      if (other.w <= 0.0) continue;
      const float off = abs(dot(ViewPosition(float2(p) + 0.5, other.w) - position, nd.xyz));
      const float w = saturate(1.0 - off / tolerance) * saturate(4.0 * dot(other.xyz, nd.xyz) - 2.0) + (dx == 0 && dy == 0 ? 1e-3 : 0.0);
      sum += w * t_raw.Load(int3(p, 0));
      weightSum += w;
    }
  }
  u_contact[id] = sum / weightSum;
}
