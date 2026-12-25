// SPDX-License-Identifier: MIT
//
// Contact shadows, ray march at full resolution: one short ray per pixel towards the sun through the depth
// buffer. The game's shadow map has texels of several centimetres and an offset, so the last bit under
// tyres, sills, kerbs and poles stays lit; these rays (g.contact.y metres, at most g.contactTune.z pixels)
// fill that in.
//
// A pixel is shadowed when the ray passes behind what is on screen by less than g.contact.z metres (the
// assumed thickness), off the pixel's own plane. Hits far along the ray count less, so the shadow has no
// hard end. The start of the march is dithered; postfx_contact_filter.hlsl takes the pattern out. The
// pattern is the same in every frame: there is no history here that would average a changing one.
//
// t0 depth slot, t1 normalDepth; u0 contactRaw (visibility of the sun, 1 = open).

#include "postfx_contact.hlsli"

Texture2D<float> t_depth : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
RWTexture2D<float> u_raw : register(u0);

static const int kSteps = 16;
static const float kMinStride = 1.0;  // px

[numthreads(8, 8, 1)]
void ContactTraceCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  u_raw[id] = 1.0;
  const float4 nd = t_normalDepth.Load(int3(id, 0));
  const float fade = ContactFade(nd.w);
  float facing = smoothstep(0.02, 0.2, dot(nd.xyz, g.sunRay.xyz));  // grazing light only finds the surface itself
  // Only the ground and other floors take them (under tyres, kerbs, feet): on walls, car bodies and people the
  // depth buffer's steps drew dark lines along every edge and darkened the pedestrians (the user's screenshots,
  // 2026-12-11). Without a known up, everything as before.
  if (g.upView.w >= 0.5) facing *= smoothstep(0.45, 0.75, dot(nd.xyz, g.upView.xyz));
  if (fade * facing <= 0.0) return;

  const float viewZ = LinearDepth(t_depth.Load(int3(id, 0)));  // normalDepth's is 16 bit
  const float2 pixel = float2(id) + 0.5;
  const float3 position = ViewPosition(pixel, viewZ);
  const float3 from = position + nd.xyz * (0.005 + 0.0005 * viewZ);
  const float nearZ = 1.05 * g.proj.x;
  if (from.z <= nearZ) return;
  float reach = g.contact.y;
  if (g.sunRay.z < 0.0) reach = min(reach, (nearZ - from.z) / g.sunRay.z);
  const float3 to = from + g.sunRay.xyz * reach;
  const float2 scale = 0.5 * g.size.xy * float2(1.0, -1.0) / g.proj.zw;
  const float2 centre = 0.5 * g.size.xy + g.jitter.xy;
  const float2 start = from.xy / from.z * scale + centre;
  const float2 delta = to.xy / to.z * scale + centre - start;
  const float k0 = 1.0 / from.z, dk = 1.0 / to.z - k0;
  const float pixels = max(abs(delta.x), abs(delta.y));
  if (pixels < 1.0) return;
  const float part = min(1.0, g.contactTune.z / pixels);  // of the ray that is marched
  const int steps = clamp(int(pixels * part / kMinStride), 4, kSteps);
  const float dither = InterleavedGradientNoise(float2(id));

  [loop] for (int i = 0; i < steps; ++i) {
    const float s = (float(i) + dither + 0.05) / float(steps);
    const float t = s * part;
    const float2 q = start + delta * t;
    if (any(q < 0.0) || any(q >= g.size.xy)) return;
    const int2 p = int2(q);
    if (all(p == int2(id))) continue;
    const float z = t_depth.Load(int3(p, 0));
    if (!IsSurface(z)) continue;
    const float sceneZ = LinearDepth(z);
    const float behind = 1.0 / (k0 + dk * t) - sceneZ;
    if (behind <= 0.0 || behind > g.contact.z) continue;
    const float3 offset = ViewPosition(float2(p) + 0.5, sceneZ) - position;
    if (dot(offset, nd.xyz) < 0.01 + 0.0005 * viewZ + 0.03 * length(offset)) continue;
    u_raw[id] = 1.0 - fade * facing * (1.0 - smoothstep(0.5, 1.0, s));
    return;
  }
}
