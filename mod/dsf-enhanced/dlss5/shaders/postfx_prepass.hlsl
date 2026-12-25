// SPDX-License-Identifier: MIT
//
// Post-FX prepass, run before every effect: hardware depth -> normalDepth, the view-space normal (xyz)
// and the view depth in metres (w), all zero on the sky. The game has no G-buffer, so the normal is
// reconstructed from the depth.
//
// t0 depth slot; u0 normalDepth.

#include "postfx_common.hlsli"

Texture2D<float> t_depth : register(t0);
RWTexture2D<float4> u_normalDepth : register(u0);

// xyz the view-space position of a pixel's surface, w 1; or all zero for the sky and off screen.
float4 SurfaceAt(int2 p) {
  if (any(p < 0) || any(p >= int2(g.size.xy))) return 0.0;
  const float z = t_depth.Load(int3(p, 0));
  if (!IsSurface(z)) return 0.0;
  return float4(ViewPosition(float2(p) + 0.5, LinearDepth(z)), 1.0);
}

// The tangent along one axis: towards the neighbour whose depth is closer to the centre's. Across an
// edge the other neighbour belongs to another surface, and taking it would bend the normal there.
float3 Tangent(float3 centre, float4 before, float4 after) {
  const bool useAfter = after.w != 0.0 && (before.w == 0.0 || abs(after.z - centre.z) <= abs(before.z - centre.z));
  if (useAfter) return after.xyz - centre;
  if (before.w != 0.0) return centre - before.xyz;
  return 0.0;
}

[numthreads(8, 8, 1)]
void PrepassCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  const int2 p = int2(id);
  const float4 c = SurfaceAt(p);
  if (c.w == 0.0) {
    u_normalDepth[id] = 0.0;
    return;
  }
  // x grows to the right and pixel y downwards (view y up): cross(right, down) faces the camera.
  const float3 dx = Tangent(c.xyz, SurfaceAt(p - int2(1, 0)), SurfaceAt(p + int2(1, 0)));
  const float3 dy = Tangent(c.xyz, SurfaceAt(p - int2(0, 1)), SurfaceAt(p + int2(0, 1)));
  float3 n = cross(dx, dy);
  const float length2 = dot(n, n);
  // A pixel with no usable neighbour on an axis (a one-pixel sliver) faces the camera.
  n = length2 > 1e-20 ? n * rsqrt(length2) : -normalize(c.xyz);
  if (dot(n, c.xyz) > 0.0) n = -n;
  u_normalDepth[id] = float4(n, c.z);
}
