// SPDX-License-Identifier: MIT
//
// Sun shafts, the blur towards the sun: the mean of the source (postfx_shafts_mask.hlsl) along the line
// from the texel to the sun, fading out over g.sunScreen.w pixels of distance (cutting the line off there would
// draw a disc around the sun). The first pass
// takes 64 even steps, the second averages over one such step, which fills the gaps between them. (Two passes
// of 8 would be cheaper but never reach the last tenth of the way, where a sun at a roof's edge is.) No noise
// and no history, so nothing crawls or trails. Taps off the screen do not count.
//
// g_pass.pass.x: 0 the long steps, 1 the short ones. t0 the source or the first pass; u0 the result.

#include "postfx_common.hlsli"

Texture2D<float4> t_source : register(t0);
RWTexture2D<float4> u_shafts : register(u0);

static const int kLongTaps = 64;
static const int kShortTaps = 4;

[numthreads(8, 8, 1)]
void ShaftsBlurCS(uint2 id : SV_DispatchThreadID) {
  if (any(id * 4 >= uint2(g.size.xy))) return;
  uint width, height;
  t_source.GetDimensions(width, height);
  const float2 texel = 0.25 / float2(width, height);  // full-res pixels to uv
  const float2 pixel = float2(id * 4) + 2.0;
  const float2 toSun = g.sunScreen.xy - pixel;
  const float away = saturate(length(toSun) / g.sunScreen.w);
  const float falloff = g_pass.pass.x == 0u ? 1.0 : (1.0 - away * away) * (1.0 - away * away);
  const int taps = g_pass.pass.x == 0u ? kLongTaps : kShortTaps;
  const float2 step = toSun / float(g_pass.pass.x == 0u ? kLongTaps : kLongTaps * kShortTaps);
  float4 sum = 0.0;
  float count = 0.0;
  [loop] for (int i = 0; i < taps; ++i) {
    const float2 p = pixel + step * float(i);
    if (i > 0 && (any(p < 0.0) || any(p > g.size.xy))) continue;
    sum += t_source.SampleLevel(s_linear, p * texel, 0.0);
    count += 1.0;
  }
  u_shafts[id] = Sanitize(sum * falloff / count);
}
