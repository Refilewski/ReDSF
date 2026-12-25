// SPDX-License-Identifier: MIT
//
// Ground-truth-based ambient occlusion: horizon-based, cosine-weighted visibility after Jimenez, Wu,
// Pesce and Jarabo, "Practical Realtime Strategies for Accurate Indirect Occlusion" (SIGGRAPH 2016),
// written from the paper's equations. Output: aoRaw = (visibility 0..1, view depth), at half or full
// resolution (PostFxConstants::aoSize); one AO texel stands for the full-res pixel at texel * scale.
//
// Per pixel: kSlices screen-space directions, each a plane through the eye and the pixel's view ray.
// In each plane the highest horizon on both sides is found from kSteps depth samples per side, then
// the cosine-weighted visible arc between the two horizons, around the normal projected into the plane,
// is integrated in closed form (the paper's eq. 7/8). Slice rotation and step offsets vary per pixel
// and per frame (interleaved gradient noise, R2), the temporal pass averages them out.
//
// Not in the paper's form:
//   - Falloff: a sample's horizon fades out between radius * (1 - w/2) and radius * (1 + w/2) (w =
//     aoTune.x), so half of it counts at exactly the radius: the reference (rays that hit something
//     closer than the radius) has a hard cut there.
//   - Thickness: a sample below the current horizon pulls the horizon down by aoTune.y (times its
//     falloff weight) instead of being ignored. Thin things (poles, railings) then stop casting the
//     endless shadow behind them that a height field implies; far samples leave the horizon alone, so
//     walls and kerbs keep theirs.
//   - The screen radius is capped at aoTune.z pixels (cache use near the camera), and AO fades out when
//     it falls below aoTune.w pixels (far away, where the depth buffer is too coarse for normals).
//
// t0 depth slot, t1 normalDepth; u0 aoRaw.

#include "postfx_common.hlsli"

Texture2D<float> t_depth : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
RWTexture2D<float2> u_aoRaw : register(u0);

// Many steps on few slices: the steps find the occluders (6 of them left contacts too open, 0.11 off the ray traced
// reference where occluded against 0.07 with 16), the slices' noise is gone after the temporal pass (3 slices measure
// the same as 2).
static const uint kSlices = 2;
static const uint kSteps = 16;

// acos to about 1e-3 rad over [-1, 1] (Lagarde's first-order fit), much cheaper than the intrinsic.
float FastAcos(float x) {
  const float a = abs(x);
  const float r = (-0.156583 * a + kHalfPi) * sqrt(1.0 - a);
  return x >= 0.0 ? r : kPi - r;
}

struct Slice {
  float3 centre;  // view position of the pixel
  float3 view;    // towards the camera, unit
  float lowCos;   // the horizon with nothing in the way: the tangent plane, this side
  float falloffEnd;
  float falloffScale;
  float thickness;
};

// One sample on one side: returns the new horizon (as the cosine of its angle to the view vector).
float Horizon(Slice s, float2 samplePos, float horizonCos) {
  const int2 t = int2(floor(samplePos));
  // Off screen or sky: no information, the horizon stays.
  if (any(t < 0) || any(t >= int2(g.size.xy))) return horizonCos;
  const float z = t_depth.Load(int3(t, 0));
  if (!IsSurface(z)) return horizonCos;
  const float3 delta = ViewPosition(float2(t) + 0.5, LinearDepth(z)) - s.centre;
  const float distance = length(delta);
  const float weight = saturate((s.falloffEnd - distance) * s.falloffScale);
  const float sampleCos = lerp(s.lowCos, dot(delta, s.view) / max(distance, 1e-6), weight);
  return sampleCos > horizonCos ? sampleCos : lerp(horizonCos, sampleCos, s.thickness * weight);
}

// The cosine-weighted visible arc from the normal's direction n to the horizon h (angles from the view
// vector in the slice plane), the paper's inner integral for one side.
float Arc(float h, float n, float cosN, float sinN) { return 0.25 * (cosN + 2.0 * h * sinN - cos(2.0 * h - n)); }

[numthreads(8, 8, 1)]
void GtaoCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.aoSize.xy))) return;
  const int2 p = int2(id * uint(g.aoSize.z));
  const float z = t_depth.Load(int3(p, 0));
  if (!IsSurface(z)) {
    u_aoRaw[id] = float2(1.0, 0.0);
    return;
  }
  const float viewZ = LinearDepth(z);
  const float3 centre = ViewPosition(float2(p) + 0.5, viewZ);
  const float3 normal = t_normalDepth.Load(int3(p, 0)).xyz;
  const float3 view = normalize(-centre);

  const float radius = g.ao.y;
  const float radiusPx = radius * g.depth.w / viewZ;
  const float fade = saturate((radiusPx - g.aoTune.w) / g.aoTune.w);
  if (fade <= 0.0) {
    u_aoRaw[id] = float2(1.0, viewZ);
    return;
  }
  Slice s;
  s.centre = centre;
  s.view = view;
  s.falloffEnd = radius * (1.0 + 0.5 * g.aoTune.x);
  s.falloffScale = 1.0 / max(radius * g.aoTune.x, 1e-4);
  s.thickness = g.aoTune.y;
  // Samples reach the end of the falloff; nothing beyond it could count.
  const float samplePx = min(s.falloffEnd * g.depth.w / viewZ, g.aoTune.z);
  // The first sample at least a pixel and a bit away: the centre's own pixel tells nothing.
  const float minStep = min(1.4 / samplePx, 1.0);

  const float frameShift = 5.588238 * float(g.frame.x & 63u);
  const float sliceNoise = InterleavedGradientNoise(float2(id) + frameShift);
  const float stepNoise = frac(R2Dither(float2(id)) + 0.61803399 * float(g.frame.x & 255u));

  float visibility = 0.0;
  [unroll] for (uint slice = 0; slice < kSlices; ++slice) {
    const float phi = (float(slice) + sliceNoise) * (kPi / float(kSlices));
    const float2 omega = float2(cos(phi), sin(phi));     // pixel space, y down
    const float3 direction = float3(omega.x, -omega.y, 0.0);  // the same direction in view space
    const float3 ortho = direction - dot(direction, view) * view;
    const float3 axis = normalize(cross(direction, view));
    const float3 projected = normal - axis * dot(normal, axis);
    const float projectedLength = length(projected);
    const float cosN = saturate(dot(projected, view) / max(projectedLength, 1e-6));
    const float n = (dot(ortho, projected) >= 0.0 ? 1.0 : -1.0) * FastAcos(cosN);
    const float sinN = sin(n);
    // + side: samples along omega; - side: against it. Each starts at its half of the tangent plane.
    Slice plus = s, minus = s;
    plus.lowCos = cos(n + kHalfPi);
    minus.lowCos = cos(n - kHalfPi);
    float horizonPlus = plus.lowCos, horizonMinus = minus.lowCos;
    [unroll] for (uint step = 0; step < kSteps; ++step) {
      float t = (float(step) + stepNoise) / float(kSteps);
      t = minStep + (1.0 - minStep) * t * t;  // denser near the centre, where occluders matter most
      const float2 offset = t * samplePx * omega;
      horizonPlus = Horizon(plus, float2(p) + 0.5 + offset, horizonPlus);
      horizonMinus = Horizon(minus, float2(p) + 0.5 - offset, horizonMinus);
    }
    const float h1 = n + min(FastAcos(horizonPlus) - n, kHalfPi);
    const float h0 = n + max(-FastAcos(horizonMinus) - n, -kHalfPi);
    visibility += projectedLength * (Arc(h0, n, cosN, sinN) + Arc(h1, n, cosN, sinN));
  }
  // Not clamped to 1: with few slices a single pixel's estimate of an open surface scatters around 1,
  // and cutting off the high side would darken it once the temporal pass averages (as XeGTAO notes).
  visibility = clamp(visibility / float(kSlices), 0.0, 2.0);
  u_aoRaw[id] = float2(lerp(1.0, visibility, fade), viewZ);
}
