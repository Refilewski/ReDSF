// SPDX-License-Identifier: MIT
//
// GI spatial filter at the GI resolution: this frame's history -> giBlur. One ray per texel leaves noise
// that the few frames of history cannot average away, and bounced light changes slowly across a surface,
// so the neighbourhood's rays count too: kTaps points on a disc of g.giTune.w metres in the surface's
// tangent plane (an ellipse on a road seen at a shallow angle), twice as wide while the history is young.
// A tap counts by how well its surface fits the plane and faces the same way. The disc is turned per
// texel in a pattern that does not change with time (nothing for FSR to see flicker); the 3x3 window of
// the upsample averages the pattern.
//
// t0 this frame's history, t1 its length, t2 normalDepth; u0 giBlur (rgb radiance, a view depth).

#include "postfx_gi.hlsli"

Texture2D<float4> t_history : register(t0);
Texture2D<float> t_frames : register(t1);
Texture2D<float4> t_normalDepth : register(t2);
RWTexture2D<float4> u_blur : register(u0);

static const int kTaps = 12;
static const float kMinRadiusPx = 4.0;
static const float kMaxRadiusPx = 64.0;

[numthreads(8, 8, 1)]
void GiBlurCS(uint2 id : SV_DispatchThreadID) {
  const int2 size = int2(GiSize());
  if (any(int2(id) >= size)) return;
  const float4 centre = t_history.Load(int3(id, 0));
  if (centre.a <= 0.0) {
    u_blur[id] = 0.0;
    return;
  }
  const int2 p = int2(id * GiScale());
  const float3 n = t_normalDepth.Load(int3(p, 0)).xyz;
  const float3 position = ViewPosition(float2(p) + 0.5, centre.a);
  float3 t1, t2;
  Tangents(n, t1, t2);
  const float pxPerMetre = g.depth.w / centre.a;
  const float young = 1.0 - saturate(t_frames.Load(int3(id, 0)) * g.temporal.y / 8.0);
  const float radius = clamp(g.giTune.w * (1.0 + young) * pxPerMetre, kMinRadiusPx, kMaxRadiusPx) / pxPerMetre;
  const float tolerance = g.temporal.w * centre.a + 0.02;
  const float turn = 2.0 * kPi * InterleavedGradientNoise(float2(id));
  float3 sum = centre.rgb;
  float weightSum = 1.0;
  [loop] for (int k = 0; k < kTaps; ++k) {
    // Vogel's spiral: even coverage of the disc.
    const float r = sqrt((float(k) + 0.5) / float(kTaps));
    float2 dir;
    sincos(turn + 2.39996323 * float(k), dir.y, dir.x);
    const float3 q = position + radius * r * (dir.x * t1 + dir.y * t2);
    if (q.z <= g.proj.x) continue;
    const int2 t = int2(round((ProjectToPixel(q) - 0.5) / float(GiScale())));
    if (any(t < 0) || any(t >= size)) continue;
    const float4 h = t_history.Load(int3(t, 0));
    if (h.a <= 0.0) continue;
    const int2 tp = t * int(GiScale());
    const float planeDistance = abs(dot(ViewPosition(float2(tp) + 0.5, h.a) - position, n));
    const float facing = saturate(4.0 * dot(t_normalDepth.Load(int3(tp, 0)).xyz, n) - 3.0);
    const float w = exp(-1.5 * r * r) * saturate(1.0 - planeDistance / tolerance) * facing;
    sum += w * h.rgb;
    weightSum += w;
  }
  u_blur[id] = float4(sum / weightSum, centre.a);
}
