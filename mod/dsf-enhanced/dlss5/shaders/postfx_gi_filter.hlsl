// SPDX-License-Identifier: MIT
//
// GI upsample, at full resolution: giBlur -> giFull, the light to add (rgb: bounced light times the
// surface's estimated albedo, as bright as at strength 1) and the weight the composite adds it with (a:
// strength times the distance fade). The 3x3 window is weighted as in the AO filter, by distance and by
// how far a texel's surface lies from the pixel's tangent plane; a pixel whose whole window is another
// surface takes the best-fitting texel.
//
// The albedo is estimated as for the AO's multi-bounce (postfx_composite.hlsl): the colour against the local
// brightness, an average surface as 0.35, the chroma kept. Its upper limit is lower here, since a sunlit patch
// reads as bright paint and must not gain even more.
//
// t0 giBlur, t1 normalDepth, t2 colour slot, t3 colorLow; u0 giFull.

#include "postfx_gi.hlsli"

Texture2D<float4> t_blur : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
Texture2D<float4> t_color : register(t2);
Texture2D<float4> t_colorLow : register(t3);
RWTexture2D<float4> u_giFull : register(u0);

static const float kAverageAlbedo = 0.35;
static const float kMaxAlbedo = 0.6;

[numthreads(8, 8, 1)]
void GiFilterCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  const float4 nd = t_normalDepth.Load(int3(id, 0));
  const float fade = GiFade(nd.w);
  if (fade <= 0.0) {
    u_giFull[id] = 0.0;
    return;
  }
  const float2 pixel = float2(id) + 0.5;
  const float3 position = ViewPosition(pixel, nd.w);
  const float scale = float(GiScale());
  const int2 size = int2(GiSize());
  const int2 centre = int2(round((pixel - 0.5) / scale));
  const float tolerance = g.temporal.w * nd.w + 0.02;
  const float spatial = -0.5 / (scale * scale);
  float3 sum = 0.0, best = 0.0;
  float weightSum = 0.0, bestDistance = 1e30;
  [unroll] for (int dy = -1; dy <= 1; ++dy) {
    [unroll] for (int dx = -1; dx <= 1; ++dx) {
      const int2 t = centre + int2(dx, dy);
      if (any(t < 0) || any(t >= size)) continue;
      const float4 c = t_blur.Load(int3(t, 0));
      if (c.a <= 0.0) continue;
      const float2 texelPixel = float2(t) * scale + 0.5;
      const float planeDistance = abs(dot(ViewPosition(texelPixel, c.a) - position, nd.xyz));
      const float2 d = texelPixel - pixel;
      const float w = exp(spatial * dot(d, d)) * saturate(1.0 - planeDistance / tolerance);
      sum += w * c.rgb;
      weightSum += w;
      if (planeDistance < bestDistance) {
        bestDistance = planeDistance;
        best = c.rgb;
      }
    }
  }
  float3 light = weightSum > 1e-4 ? sum / weightSum : best;
  light = max(lerp(Luma(light), light, g.gi.z), 0.0);
  uint lowWidth, lowHeight;
  t_colorLow.GetDimensions(lowWidth, lowHeight);
  const float3 local = t_colorLow.SampleLevel(s_linear, pixel / 16.0 / float2(lowWidth, lowHeight), 0.0).rgb;
  const float3 colour = max(Sanitize(t_color.Load(int3(id, 0))).rgb, 0.0);
  const float3 albedo = clamp(kAverageAlbedo * colour / max(Luma(local), 1e-4), 0.02, kMaxAlbedo);
  u_giFull[id] = float4(Sanitize(light * albedo), g.gi.x * fade);
}
