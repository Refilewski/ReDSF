// SPDX-License-Identifier: MIT
//
// Post-FX composite: the colour slot and the effects' results -> the composite target, litColor
// (FSR's colour input) or, with FRAME BYPASS, Output. With no effect and no debug view it is a copy.
//
//   lit = colour * aoTerm             (AO, below)
//   lit *= contactTerm                (contact shadows, below)
//   lit += gi.rgb * gi.a              (GI, postfx_gi_*.hlsl: light to add and its weight)
//   lit = lerp(lit, ssr.rgb, ssr.a)   (SSR, postfx_ssr_*.hlsl: reflection colour and its weight)
//   lit += shafts                     (sun shafts, below)
// Sky (depth 1) is copied unchanged. Alpha is kept. Nothing non-finite comes out (Sanitize).
//
// AO term. The image is lit forward: direct sun is already in the colour, and AO should darken the
// ambient (sky) light, not sunlight. Without the light split, the brightness of a pixel against its
// surroundings stands in for it:
//   local    colorLow around the pixel (16x16 blocks, Karis-averaged, a 5-tap footprint of ~48 px)
//   ratio    luma(colour) / luma(local)
//   sunlit   smoothstep(1.25, 3.0, ratio): clearly brighter than its surroundings, like a sunlit patch
//            next to shade; times saturate(4 N.sun) when the sun's direction is known, since a surface
//            facing away from the sun cannot be sunlit.
//   strength ao.x * (1 - ao.z * sunlit)
// Multi-bounce (the paper's eq. 10, a cubic fit of the light that bounces back into a crease): bright
// surfaces lose less than the raw visibility says. The albedo is estimated from the colour against the
// same local brightness, 0.35 * colour / luma(local), clamped to 0.02..0.9: an average surface reads as
// albedo 0.35, its chroma kept.
//   aoTerm = lerp(1, multibounce(ao, albedo), strength)   for strength <= 1
//            multibounce(ao, albedo) ^ strength            above 1 (lerp would go negative)
// The heuristics fail on bright albedo in shade (read as sunlit: less AO) and on dark albedo in sun
// (read as shade: full AO); ao.z = 0 turns the first off.
//
// Relief (g.relief, after AO): the textures have no height maps, so log luminance stands in for height
// (grout, gaps and recesses are dark). Around the pixel, rings of taps on the surface's tangent plane at
// g.relief.y metres and three times that give per ring
//   cavity    mean height around minus here: > 0 in a groove, which gets darker, < 0 on a ridge
//   gradient  which tilts the normal; the tilted against the flat surface under a light from above (the
//             sun's direction when known) lights upper edges and shades lower ones
// Small height steps count in full, big ones (shadow edges, road markings, signs) fade out (Soft). Taps
// on another surface count as flat. A ring smaller than a pixel fades out with distance. The term is
// luminance only and around 1, so hue and overall brightness stay. Asphalt and pavement get g.relief.z of it,
// or their grain glitters like wet stone; glass and car paint none.
//
// Car windows (IsCarWindow) are blended over the interior and leave no depth: what is computed from depth
// there belongs to the seats behind them, so AO, relief, contact shadows and GI leave them alone.
//
// Contact shadows (postfx_contact_*.hlsl) take away sunlight, and what already lies in a shadow has none:
// pixels clearly darker than their surroundings lose nothing, so the game's own shadows get no second one.
//
// Sun shafts (postfx_shafts_*.hlsl): light scattered by the haze between the camera and the surface, so the
// farther the surface, the more of it (1 - exp(-distance / g.shafts.y)), and the player's car gets next to
// none. The most it can add is g.shaftsTune.y times the local brightness, approached smoothly: shade stays
// shade. The sky is the light's source and has its glow already.
//
// t0 colour slot, t1 normalDepth, t2 aoFull, t3 colorLow, t4 giFull, t5 ssrFull, t6 shafts0, t7 contactFull;
// u0 the target.

#include "postfx_common.hlsli"

Texture2D<float4> t_color : register(t0);
Texture2D<float4> t_normalDepth : register(t1);
Texture2D<float> t_ao : register(t2);
Texture2D<float4> t_colorLow : register(t3);
Texture2D<float4> t_gi : register(t4);
Texture2D<float4> t_ssr : register(t5);
Texture2D<float4> t_shafts : register(t6);
Texture2D<float> t_contact : register(t7);
RWTexture2D<float4> u_target : register(u0);

// Jimenez et al. 2016, eq. 10: visibility with the inter-reflections of a surface of this albedo.
float3 MultiBounce(float visibility, float3 albedo) {
  const float3 a = 2.0404 * albedo - 0.3324;
  const float3 b = -4.7951 * albedo + 0.6417;
  const float3 c = 2.7552 * albedo + 0.6903;
  return max(visibility, ((visibility * a + b) * visibility + c) * visibility);
}

float3 LocalAverage(uint2 id) {
  uint lowWidth, lowHeight;
  t_colorLow.GetDimensions(lowWidth, lowHeight);
  // colorLow texel t covers full-res pixels [16 t, 16 t + 16).
  const float2 texel = 1.0 / float2(lowWidth, lowHeight);
  const float2 uv = (float2(id) + 0.5) / 16.0 * texel;
  float3 sum = 0.5 * t_colorLow.SampleLevel(s_linear, uv, 0.0).rgb;
  sum += 0.125 * t_colorLow.SampleLevel(s_linear, uv + float2(1.0, 1.0) * texel, 0.0).rgb;
  sum += 0.125 * t_colorLow.SampleLevel(s_linear, uv + float2(-1.0, 1.0) * texel, 0.0).rgb;
  sum += 0.125 * t_colorLow.SampleLevel(s_linear, uv + float2(1.0, -1.0) * texel, 0.0).rgb;
  sum += 0.125 * t_colorLow.SampleLevel(s_linear, uv + float2(-1.0, -1.0) * texel, 0.0).rgb;
  return sum;
}

float3 AoTerm(uint2 id, float3 colour, float3 normal) {
  const float ao = t_ao.Load(int3(id, 0));
  const float3 local = LocalAverage(id);
  const float localLuma = max(Luma(local), 1e-4);
  float sunlit = smoothstep(1.25, 3.0, max(Luma(colour), 0.0) / localLuma);
  if (g.sunView.w > 0.5) sunlit *= saturate(4.0 * dot(normal, g.sunView.xyz));
  const float strength = g.ao.x * (1.0 - g.ao.z * sunlit);
  const float3 albedo = clamp(0.35 * max(colour, 0.0) / localLuma, 0.02, 0.9);
  const float3 bounced = MultiBounce(ao, albedo);
  return strength <= 1.0 ? lerp(1.0, bounced, strength) : pow(bounced, strength);
}

static const int kReliefTaps = 8;
static const float kReliefStep = 0.6;  // stops: the height step that counts for half

float Soft(float d) { return d / (1.0 + (d * d) / (kReliefStep * kReliefStep)); }

float Height(float3 colour, float floorLuma) { return log2(max(Luma(colour), 0.0) + floorLuma); }

float ReliefTerm(float2 pixel, float4 nd) {
  const float3 n = nd.xyz;
  const float3 position = ViewPosition(pixel, nd.w);
  // Below 2% of the surroundings' brightness there is noise, not height.
  const float floorLuma = max(0.02 * Luma(LocalAverage(uint2(pixel))), 1e-5);
  // The height here: a small tent filter, so grain and aliasing (this runs before the anti-aliasing) do
  // not read as bumps.
  float3 smooth = 0.0;
  [unroll] for (int c = 0; c < 4; ++c) {
    const float2 corner = float2((c & 1) != 0 ? 0.75 : -0.75, (c & 2) != 0 ? 0.75 : -0.75);
    smooth += 0.25 * Sanitize(t_color.SampleLevel(s_linear, (pixel + corner) * g.size.zw, 0.0)).rgb;
  }
  const float centre = Height(smooth, floorLuma);
  // Tangent plane basis, right-handed and without a singularity for |n| = 1 (Duff et al. 2017).
  const float s = n.z >= 0.0 ? 1.0 : -1.0;
  const float a = -1.0 / (s + n.z);
  const float b = n.x * n.y * a;
  const float3 t1 = float3(1.0 + s * n.x * n.x * a, s * b, -s * n.x);
  const float3 t2 = float3(b, s + n.y * n.y * a, -n.y);

  float cavity = 0.0;
  float2 gradient = 0.0;
  [unroll] for (int ring = 0; ring < 2; ++ring) {
    const float radius = g.relief.y * (ring == 0 ? 1.0 : 3.0);
    const float radiusPx = radius * g.depth.w / nd.w;
    const float fade = smoothstep(0.75, 2.0, radiusPx) * (ring == 0 ? 0.6 : 0.4);
    if (fade <= 0.0) continue;
    // Near surfaces: no more than 24 px, or the few taps would miss what lies between them.
    const float r = radius * min(1.0, 24.0 / radiusPx);
    float ringCavity = 0.0;
    float2 ringGradient = 0.0;
    [unroll] for (int k = 0; k < kReliefTaps; ++k) {
      float2 dir;
      sincos((float(k) + 0.5 * float(ring)) * (2.0 * kPi / float(kReliefTaps)), dir.y, dir.x);
      const float3 p = position + r * (dir.x * t1 + dir.y * t2);
      if (p.z <= g.proj.x) continue;
      const float2 ndc = p.xy / (p.z * g.proj.zw);
      const float2 tap = float2(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * g.size.xy + g.jitter.xy;
      if (any(tap < 0.5) || any(tap > g.size.xy - 0.5)) continue;
      const float4 tapNd = t_normalDepth.Load(int3(int2(tap), 0));
      if (tapNd.w <= 0.0) continue;
      const float off = abs(dot(ViewPosition(floor(tap) + 0.5, tapNd.w) - position, n));
      const float onSurface = saturate(2.0 - off / (0.25 * r + 0.002 * nd.w)) * saturate(4.0 * dot(tapNd.xyz, n) - 2.0);
      const float d = onSurface * Soft(Height(Sanitize(t_color.SampleLevel(s_linear, tap * g.size.zw, 0.0)).rgb, floorLuma) - centre);
      ringCavity += d;
      ringGradient += d * dir;
    }
    cavity += fade * ringCavity / float(kReliefTaps);
    gradient += fade * ringGradient * (2.0 / float(kReliefTaps));
  }

  const float ground = g.upView.w > 0.5 ? smoothstep(0.8, 0.95, dot(n, g.upView.xyz)) : 0.0;
  const float strength = g.relief.x * lerp(1.0, g.relief.z, ground);
  // Ridges gain half of what grooves lose.
  const float cavityStops = -strength * 1.6 * (cavity > 0.0 ? cavity : 0.5 * cavity);
  const float3 tilted = normalize(n - strength * 1.5 * (gradient.x * t1 + gradient.y * t2));
  const float3 light = g.sunView.w > 0.5 ? g.sunView.xyz : normalize(float3(0.0, 0.9, -0.45));
  const float shade = (0.7 + 0.5 * dot(tilted, light)) / (0.7 + 0.5 * dot(n, light));
  return clamp(exp2(cavityStops) * shade, 0.45, 1.5);
}

float ContactTerm(uint2 id, float3 colour) {
  const float shadow = 1.0 - t_contact.Load(int3(id, 0));
  if (shadow <= 0.0) return 1.0;
  const float ratio = max(Luma(colour), 0.0) / max(Luma(LocalAverage(id)), 1e-4);
  return 1.0 - g.contact.x * shadow * smoothstep(0.3, 0.8, ratio);
}

// What the shafts add in front of a surface at this view depth.
float3 Shafts(uint2 id, float viewZ) {
  uint width, height;
  t_shafts.GetDimensions(width, height);
  const float3 light = t_shafts.SampleLevel(s_linear, (float2(id) + 0.5) * 0.25 / float2(width, height), 0.0).rgb;
  const float haze = 1.0 - exp(-viewZ / g.shafts.y);
  const float3 add = g.shafts.x * haze * light * g.shaftsTint.rgb;
  const float limit = g.shaftsTune.y * max(Luma(LocalAverage(id)), 1e-4);
  return add * (limit / (limit + Luma(add)));
}

float4 DebugView(uint view, uint2 id, float4 colour, float4 nd, uint effects) {
  float3 rgb = 0.0;
  if (view == PFX_DEBUG_AO) {
    rgb = t_ao.Load(int3(id, 0));
  } else if (view == PFX_DEBUG_NORMALS) {
    rgb = nd.w > 0.0 ? nd.xyz * 0.5 + 0.5 : 0.0;
  } else if (view == PFX_DEBUG_DEPTH) {
    // Logarithmic from the near plane (black) to 1 km (white); the sky white too.
    rgb = nd.w > 0.0 ? saturate(log2(nd.w / g.proj.x) / log2(1000.0 / g.proj.x)) : 1.0;
  } else if (view == PFX_DEBUG_GI) {
    // What GI adds at strength 1, four times as strong.
    rgb = (effects & PFX_FX_GI) != 0u ? 4.0 * t_gi.Load(int3(id, 0)).rgb : 0.0;
  } else if (view == PFX_DEBUG_SSR) {
    // What SSR adds, four times as strong; black where nothing reflects or SSR cannot run.
    const float4 ssr = (effects & PFX_FX_SSR) != 0u ? t_ssr.Load(int3(id, 0)) : 0.0;
    rgb = ssr.rgb * saturate(4.0 * ssr.a);
  } else if (view == PFX_DEBUG_SHAFTS) {
    // What the shafts add, four times as strong.
    rgb = (effects & PFX_FX_SHAFTS) != 0u && nd.w > 0.0 ? 4.0 * Shafts(id, nd.w) : 0.0;
  } else if (view == PFX_DEBUG_CONTACT) {
    rgb = (effects & PFX_FX_CONTACT) != 0u ? t_contact.Load(int3(id, 0)) : 1.0;
  }
  return float4(rgb, colour.a);
}

[numthreads(8, 8, 1)]
void CompositeCS(uint2 id : SV_DispatchThreadID) {
  if (any(id >= uint2(g.size.xy))) return;
  const float4 colour = Sanitize(t_color.Load(int3(id, 0)));
  const uint effects = g.frame.y;
  const uint debugView = g.frame.z;
  if (effects == 0u && debugView == PFX_DEBUG_OFF) {
    u_target[id] = colour;
    return;
  }
  const float4 nd = t_normalDepth.Load(int3(id, 0));
  if (debugView != PFX_DEBUG_OFF) {
    u_target[id] = Sanitize(DebugView(debugView, id, colour, nd, effects));
    return;
  }
  if (nd.w <= 0.0) {
    u_target[id] = colour;
    return;
  }
  float3 lit = colour.rgb;
  const bool solid = !IsCarWindow(colour.a);
  if (solid && (effects & PFX_FX_AO) != 0u) lit *= AoTerm(id, colour.rgb, nd.xyz);
  if (solid && g.relief.x > 0.0 && !IsReflective(colour.a)) lit *= ReliefTerm(float2(id) + 0.5, nd);
  // The effect bits in g.frame.y are set only for the effects that ran.
  if (solid && (effects & PFX_FX_CONTACT) != 0u) lit *= ContactTerm(id, colour.rgb);
  if (solid && (effects & PFX_FX_GI) != 0u) {
    const float4 gi = t_gi.Load(int3(id, 0));
    lit += gi.rgb * gi.a;
  }
  if ((effects & PFX_FX_SSR) != 0u) {
    const float4 ssr = t_ssr.Load(int3(id, 0));
    lit = lerp(lit, ssr.rgb, saturate(ssr.a));
  }
  if ((effects & PFX_FX_SHAFTS) != 0u) lit += Shafts(id, nd.w);
  u_target[id] = float4(Sanitize(lit), colour.a);
}
