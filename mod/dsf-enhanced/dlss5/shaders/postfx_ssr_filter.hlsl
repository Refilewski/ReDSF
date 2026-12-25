// SPDX-License-Identifier: MIT
//
// SSR upsample and spatial filter, at full resolution: this frame's SSR history -> ssrFull, the
// reflected colour (rgb) and the weight the composite blends it in with (a):
//   a = confidence * strength * Fresnel * how much the surface reflects (SsrSurface)
// The 5x5 window of half-res texels is weighted as in the AO filter, by distance and by how far a texel's
// surface lies from the pixel's tangent plane. The history is premultiplied with its confidence, so a
// texel without a hit lowers the weight and does not darken the colour.
//
// t0 this frame's SSR history, t1 its info, t2 normalDepth, t3 colour slot; u0 ssrFull.

#include "postfx_ssr.hlsli"

Texture2D<float4> t_history : register(t0);
Texture2D<float2> t_info : register(t1);
Texture2D<float4> t_normalDepth : register(t2);
Texture2D<float4> t_color : register(t3);
RWTexture2D<float4> u_ssrFull : register(u0);

static const int kRadius = 2;

[numthreads(8, 8, 1)]
void SsrFilterCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  const float4 nd = t_normalDepth.Load(int3(id, 0));
  const float surface = SsrSurface(IsReflective(t_color.Load(int3(id, 0)).a), nd.w);
  if (surface <= 0.0) {
    u_ssrFull[id] = 0.0;
    return;
  }
  const float2 pixel = float2(id) + 0.5;
  const float3 position = ViewPosition(pixel, nd.w);
  const float scale = float(kSsrScale);
  const int2 size = int2(SsrSize());
  const int2 centre = int2(round((pixel - 0.5) / scale));
  const float tolerance = g.temporal.w * nd.w + 0.02;
  const float sigma = 1.2 * scale;
  const float spatial = -0.5 / (sigma * sigma);
  float4 sum = 0.0;
  float weightSum = 0.0;
  [unroll] for (int dy = -kRadius; dy <= kRadius; ++dy) {
    [unroll] for (int dx = -kRadius; dx <= kRadius; ++dx) {
      const int2 t = centre + int2(dx, dy);
      if (any(t < 0) || any(t >= size)) continue;
      const float viewZ = t_info.Load(int3(t, 0)).x;
      if (viewZ <= 0.0) continue;
      const float2 texelPixel = float2(t) * scale + 0.5;
      const float planeDistance = abs(dot(ViewPosition(texelPixel, viewZ) - position, nd.xyz));
      const float2 d = texelPixel - pixel;
      const float w = exp(spatial * dot(d, d)) * saturate(1.0 - planeDistance / tolerance);
      sum += w * t_history.Load(int3(t, 0));
      weightSum += w;
    }
  }
  if (weightSum < 1e-4 || sum.a < 1e-4 * weightSum) {
    u_ssrFull[id] = 0.0;
    return;
  }
  const float confidence = saturate(sum.a / weightSum);
  const float cosine = dot(SmoothNormal(t_normalDepth, int2(id), nd), -normalize(position));
  u_ssrFull[id] = float4(Sanitize(sum.rgb / sum.a), saturate(confidence * g.ssr.x * SsrFresnel(cosine) * surface));
}
