// SPDX-License-Identifier: MIT
//
// AO upsample and spatial filter, at full resolution: this frame's AO history -> aoFull (0..1). A 5x5
// window of AO texels around each pixel, weighted by distance (Gaussian) and by how far the texel's
// surface point lies from the pixel's tangent plane: a joint bilateral filter. At half resolution that
// is the depth-aware upsample, at full resolution a small edge-aware blur; either way the residual
// noise of the temporal pass goes, and the AO stays on its own side of depth edges. A pixel whose
// whole window is another surface (a one-pixel pole) takes the best-fitting texel as it is.
//
// t0 this frame's AO history, t1 normalDepth; u0 aoFull.

#include "postfx_common.hlsli"

Texture2D<float4> t_history : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
RWTexture2D<float> u_aoFull : register(u0);

static const int kRadius = 2;

[numthreads(8, 8, 1)]
void AoFilterCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  const float4 nd = t_normalDepth.Load(int3(id, 0));
  if (nd.w <= 0.0) {
    u_aoFull[id] = 1.0;
    return;
  }
  const float2 pixel = float2(id) + 0.5;
  const float3 position = ViewPosition(pixel, nd.w);
  const float scale = g.aoSize.z;
  const int2 aoSize = int2(g.aoSize.xy);
  const int2 centre = int2(round((pixel - 0.5) / scale));
  const float tolerance = g.temporal.w * nd.w + 0.01;
  const float sigma = 1.2 * scale;
  const float spatial = -0.5 / (sigma * sigma);
  float sum = 0.0, weightSum = 0.0;
  float best = 1.0, bestDistance = 1e30;
  [unroll] for (int dy = -kRadius; dy <= kRadius; ++dy) {
    [unroll] for (int dx = -kRadius; dx <= kRadius; ++dx) {
      const int2 t = centre + int2(dx, dy);
      if (any(t < 0) || any(t >= aoSize)) continue;
      const float4 h = t_history.Load(int3(t, 0));
      if (h.y <= 0.0) continue;
      const float2 texelPixel = float2(t) * scale + 0.5;
      const float planeDistance = abs(dot(ViewPosition(texelPixel, h.y) - position, nd.xyz));
      const float2 d = texelPixel - pixel;
      const float w = exp(spatial * dot(d, d)) * saturate(1.0 - planeDistance / tolerance);
      sum += w * h.x;
      weightSum += w;
      if (planeDistance < bestDistance) {
        bestDistance = planeDistance;
        best = h.x;
      }
    }
  }
  u_aoFull[id] = saturate(weightSum > 1e-4 ? sum / weightSum : best);
}
