// SPDX-License-Identifier: MIT
//
// What the GI passes share: their resolution, the distance fade, tangents and the projection.

#ifndef DSF_DLSS5_POSTFX_GI_HLSLI_
#define DSF_DLSS5_POSTFX_GI_HLSLI_

#include "postfx_common.hlsli"

// GI texel t stands for the full-res pixel t * scale: 2 (half resolution) or 1 (FRAME_PARAMS::gi[3]).
uint GiScale() { return uint(g.gi.w); }
uint2 GiSize() { return (uint2(g.size.xy) + GiScale() - 1) / GiScale(); }

// 1 near the camera, 0 where the haze has taken over: bounced light must not cut through it.
float GiFade(float viewZ) { return viewZ > 0.0 ? 1.0 - smoothstep(g.giTune.x, g.giTune.y, viewZ) : 0.0; }

// Two unit tangents of n, without a singularity (Duff et al. 2017).
void Tangents(float3 n, out float3 t1, out float3 t2) {
  const float s = n.z >= 0.0 ? 1.0 : -1.0;
  const float a = -1.0 / (s + n.z);
  const float b = n.x * n.y * a;
  t1 = float3(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
  t2 = float3(b, s + n.y * n.y * a, -n.y);
}

// The pixel position of a view-space position in front of the camera: the inverse of ViewPosition.
float2 ProjectToPixel(float3 p) {
  const float2 ndc = p.xy / (p.z * g.proj.zw);
  return float2(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * g.size.xy + g.jitter.xy;
}

#endif  // DSF_DLSS5_POSTFX_GI_HLSLI_
