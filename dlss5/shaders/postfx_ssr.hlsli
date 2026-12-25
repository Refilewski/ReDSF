// SPDX-License-Identifier: MIT
//
// What the SSR passes share: which surfaces reflect, how much, and the projection of view positions.

#ifndef DSF_DLSS5_POSTFX_SSR_HLSLI_
#define DSF_DLSS5_POSTFX_SSR_HLSLI_

#include "postfx_common.hlsli"

// SSR resolution is always half: SSR texel t stands for the full-res pixel t * 2, as with half-res AO.
static const uint kSsrScale = 2;
uint2 SsrSize() { return (uint2(g.size.xy) + 1) / 2; }

// 0..1: whether a surface reflects at all. The game has no roughness or wetness buffer, so it is the
// direction (roads and pavements face up: g.ssr.w is the smallest cosine) and the distance (far roads
// are mostly haze, which a reflection must not cut through). 0 while world up is unknown.
float SsrSurface(float3 normal, float viewZ) {
  if (viewZ <= 0.0 || g.upView.w < 0.5) return 0.0;
  const float up = smoothstep(g.ssr.w, lerp(g.ssr.w, 1.0, 0.3), dot(normal, g.upView.xyz));
  return up * (1.0 - smoothstep(g.ssrTune.z, g.ssrTune.w, viewZ));
}

// Schlick's Fresnel term with the grazing value limited by the roughness (Lagarde): a dry road seen at a
// shallow angle is no mirror. g.ssr.z = F0, g.ssrTune.x = the value at 90 degrees.
float SsrFresnel(float cosine) {
  const float m = 1.0 - saturate(cosine);
  const float m2 = m * m;
  return g.ssr.z + (g.ssrTune.x - g.ssr.z) * m2 * m2 * m;
}

// The pixel position (this frame's jittered raster, like SV_DispatchThreadID + 0.5) of a view-space
// position in front of the camera: the inverse of ViewPosition.
float2 ProjectToPixel(float3 p) {
  const float2 ndc = p.xy / (p.z * g.proj.zw);
  return float2(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * g.size.xy + g.jitter.xy;
}

#endif  // DSF_DLSS5_POSTFX_SSR_HLSLI_
