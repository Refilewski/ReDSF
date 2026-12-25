// SPDX-License-Identifier: MIT
//
// What every post-FX compute shader shares: the root signature's constants and samplers, and the
// conversions between pixels, hardware depth and view space (conventions in postfx_shared.h).
//
// Root signature (src/postfx_d3d12.cpp): b0 PostFxConstants (root CBV), b1 PostFxPassConstants (4 root
// constants), t0..t11 and u0..u3 (one descriptor table each, filled per dispatch in the order the
// C++ side lists them; unused entries hold null descriptors), s0 point clamp, s1 linear clamp.

#ifndef DSF_DLSS5_POSTFX_COMMON_HLSLI_
#define DSF_DLSS5_POSTFX_COMMON_HLSLI_

#include "postfx_shared.h"

ConstantBuffer<PostFxConstants> g : register(b0);
ConstantBuffer<PostFxPassConstants> g_pass : register(b1);

SamplerState s_point : register(s0);
SamplerState s_linear : register(s1);

static const float kPi = 3.14159265;
static const float kHalfPi = 1.57079633;

// Hardware depth (z/w, 0 = near, 1 = far) to view depth in metres. Sky (1) and nothing (0) are not
// surfaces: no AO, no change.
bool IsSurface(float z) { return z > 0.0 && z < 1.0; }
float LinearDepth(float z) { return g.depth.x / (g.depth.z - z * g.depth.y); }

// The view-space position of the surface seen at a full-res pixel position (pixel centre = px + 0.5),
// with this frame's jitter removed: the protocol's NDC with the symmetric projection's tangents.
float3 ViewPosition(float2 pixelPos, float viewZ) {
  const float2 s = pixelPos - g.jitter.xy;
  const float2 ndc = float2(2.0 * s.x * g.size.z - 1.0, 1.0 - 2.0 * s.y * g.size.w);
  return float3(ndc * g.proj.zw * viewZ, viewZ);
}

// The scene's alpha says what a surface is. The game's opaque shaders write 1 - z/w, always above 0, and
// nothing reads it after the scene; the mod's versions of the glass and car paint shaders turn the sign
// (src/window_parallax.h), and the draws of car windows, which leave no depth, set it to 0.
bool IsReflective(float alpha) { return alpha < 0.0; }
bool IsCarWindow(float alpha) { return alpha == 0.0; }

float Luma(float3 c) { return dot(c, float3(0.2126, 0.7152, 0.0722)); }

// Non-finite values become 0 and the rest stay within f16 range, so nothing written here can carry a
// NaN or Inf into FSR or the game. Finite f16 input comes back bit for bit.
float4 Sanitize(float4 c) { return select(isfinite(c), clamp(c, -65504.0, 65504.0), (float4)0.0); }
float3 Sanitize(float3 c) { return select(isfinite(c), clamp(c, -65504.0, 65504.0), (float3)0.0); }

// Interleaved gradient noise (Jimenez 2014): cheap per-pixel noise whose neighbourhoods are well
// spread, animated by shifting the pattern every frame.
float InterleavedGradientNoise(float2 p) { return frac(52.9829189 * frac(dot(p, float2(0.06711056, 0.00583715)))); }

// The R2 sequence (Roberts 2018) over the pixel grid: a second, independent dither.
float R2Dither(float2 p) { return frac(dot(p, float2(0.75487767, 0.56984029))); }

#endif  // DSF_DLSS5_POSTFX_COMMON_HLSLI_
