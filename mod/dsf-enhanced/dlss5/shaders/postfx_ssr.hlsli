// SPDX-License-Identifier: MIT
//
// What the SSR passes share: which surfaces reflect, how much, and the projection of view positions.

#ifndef DSF_DLSS5_POSTFX_SSR_HLSLI_
#define DSF_DLSS5_POSTFX_SSR_HLSLI_

#include "postfx_common.hlsli"

// SSR resolution is always half: SSR texel t stands for the full-res pixel t * 2, as with half-res AO.
static const uint kSsrScale = 2;
uint2 SsrSize() { return (uint2(g.size.xy) + 1) / 2; }

// 0..1: how much a surface reflects at all. Only window glass and car paint do (IsReflective): the streets
// are dry. Far ones are mostly haze, which a reflection must not cut through.
float SsrSurface(bool reflective, float viewZ) {
  return reflective && viewZ > 0.0 ? 1.0 - smoothstep(g.ssrTune.z, g.ssrTune.w, viewZ) : 0.0;
}

// The normal averaged over about 6 cm of the same surface. The normals come from depth, so a car's are flat
// per triangle, and a mirror would show every one of them.
float3 SmoothNormal(Texture2D<float4> normalDepth, int2 pixel, float4 nd) {
  const float radius = clamp(0.06 * g.depth.w / nd.w, 1.0, 16.0);
  float3 sum = 2.0 * nd.xyz;
  [unroll] for (int i = 0; i < 12; ++i) {
    float2 dir;
    sincos(2.399963 * float(i), dir.y, dir.x);
    const int2 q = pixel + int2(round(dir * radius * sqrt((float(i) + 1.0) / 12.0)));
    if (any(q < 0) || any(q >= int2(g.size.xy))) continue;
    const float4 tap = normalDepth.Load(int3(q, 0));
    if (tap.w > 0.0 && abs(tap.w - nd.w) < 0.1 + 0.01 * nd.w) sum += tap.xyz * smoothstep(0.7, 0.9, dot(tap.xyz, nd.xyz));
  }
  return normalize(sum);
}

// Schlick's Fresnel term with the grazing value limited by the roughness (Lagarde). g.ssr.z = F0,
// g.ssrTune.x = the value at 90 degrees.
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
