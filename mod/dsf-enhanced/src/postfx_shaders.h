// HLSL of the tone map replacement and the RCAS sharpening pass (postfx.inl compiles them with
// d3dcompiler_47 at run time; tests/postfx_test.cpp compiles every variant at build time).
#pragma once

namespace pfx {

// The game's tone map combiner with another curve (docs/postfx.md, "Tone map"). One variant per
// DSF_LAYOUT and TONEMAP, ps_3_0 like the shader it replaces, which keeps the game's vertex
// shader valid. The game's constants and samplers stay on their registers, so the game's effect
// feeds the replacement as it fed its own shader; DSF Enhanced's own are c200-c208, which no game
// pixel shader reads (the highest is c58).
//   DSF_LAYOUT 0: the game's PS 85C8C224 (TEXCOORD0 uv, TEXCOORD1.w the adapted exposure).
//   DSF_LAYOUT 1: PostProcess_Enable's 2F0359F4 or the console's DE0D9B5F: also two 16^3 grading
//                 LUTs (s3, s4), grain (s5) and a vignette (TEXCOORD2, TEXCOORD3).
//   TONEMAP 0 the game's extended Reinhard (the original with neutral settings), 1 ACES (Hill's
//           fit), 2 AgX (Sobotka; Wrensch's polynomial; looks through c205/c206), 3 Hable
//           (Uncharted 2), 4 Lottes 2016 (max channel and crosstalk), 5 ACES (Narkowicz).
// Curves take exposed scene-linear Rec.709 and give display-linear values; the output is encoded
// only with dsfOutput.x (OutputEncode). No user LUT: the s8 sampler of the research draft is left
// out, so nothing has to stay bound there.
const char kToneMapShaderSource[] = R"(
#ifndef DSF_LAYOUT
#define DSF_LAYOUT 0
#endif
#ifndef TONEMAP
#define TONEMAP 0
#endif

sampler2D g_samDiffuseMap  : register(s0);
sampler2D g_samBloomSource : register(s1);
sampler2D g_samParticles   : register(s2);
float4 g_BloomTintColour   : register(c0);
#if DSF_LAYOUT == 1
sampler3D g_samColourGradingFrom : register(s3);
sampler3D g_samColourGradingTo   : register(s4);
sampler2D g_samNoise             : register(s5);
float4 g_SaturationParams        : register(c1);   // x: the blend from one LUT to the other
float4 g_NoiseParams2            : register(c2);   // x amount, z bias
float4 g_NoiseParams3            : register(c3);
float4 g_ppeEdgeVignetteParams2  : register(c4);
float4 g_v4LuminanceParams       : register(c5);   // W, 1 / W^2, 1, 1 - 1 / W^2
#else
float4 g_v4LuminanceParams       : register(c1);
#endif

float4 dsfTone     : register(c200);   // x curve factor k, y 2^ExposureBias, z saturation, w white normalisation 0/1
float4 dsfGrade    : register(c201);   // x the game's LUTs (layout 1) mixed in 0..1
float4 dsfGrain    : register(c202);   // x amount, y shadow response, z 1 / grain size (px), w frame seed
float4 dsfVignette : register(c203);   // x strength, y inner radius, z 1 / (outer - inner), w width / height
float4 dsfOutput   : register(c204);   // x sRGB encode 0/1, y dither (LSB), z the game's grain 0/1, w its vignette 0/1
float4 dsfAgxLook  : register(c205);   // x power, y saturation, z offset
float4 dsfAgxSlope : register(c206);   // rgb slope
float4 dsfLottes   : register(c207);   // a, a * d, b, c
float4 dsfLottesX  : register(c208);   // x saturation / cross saturation, y crosstalk, z cross saturation

struct PSIn
{
    float4 uv  : TEXCOORD0;   // xy screen; zw grain (layout 1)
    float4 lum : TEXCOORD1;   // w: the adapted exposure from the vertex shader
#if DSF_LAYOUT == 1
    float4 vig0 : TEXCOORD2;
    float4 vig1 : TEXCOORD3;
#endif
    float2 vpos : VPOS;
};

static const float3 kLumGame = float3(0.2125, 0.7154, 0.0721);
static const float3 kLum709  = float3(0.2126, 0.7152, 0.0722);

float3 GameReinhard(float3 c, float e, float4 lp)
{
    float s = dot(c, kLumGame) * e + lp.z;   // 1 + Lw
    float n = (s * lp.y + lp.w) * e;         // e (1 + Lw / W^2)
    return c * (n / s);
}

static const float3x3 kAcesIn  = { 0.59719, 0.35458, 0.04823,  0.07600, 0.90834, 0.01566,  0.02840, 0.13383, 0.83777 };
static const float3x3 kAcesOut = { 1.60475, -0.53108, -0.07367,  -0.10208, 1.10813, -0.00605,  -0.00327, -0.07276, 1.07602 };
float3 AcesHill(float3 c)
{
    c = mul(kAcesIn, c);
    float3 a = c * (c + 0.0245786) - 0.000090537;
    float3 b = c * (0.983729 * c + 0.4329510) + 0.238081;
    return mul(kAcesOut, a / b);
}

float3 AcesNarkowicz(float3 x)
{
    return (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
}

// The inset and outset matrices as rows: mul(v, M) here is GLSL's M * v with M built from columns.
static const float3x3 kAgxInset = {
    0.842479062253094, 0.0423282422610123, 0.0423756549057051,
    0.0784335999999992, 0.878468636469772, 0.0784336,
    0.0792237451477643, 0.0791661274605434, 0.879142973793104 };
static const float3x3 kAgxOutset = {
    1.19687900512017, -0.0528968517574562, -0.0529716355144438,
    -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
    -0.0990297440797205, -0.0989611768448433, 1.15107367264116 };
float3 AgX(float3 c)
{
    const float minEv = -12.47393, maxEv = 4.026069;
    c = mul(max(c, 0), kAgxInset);
    c = saturate((log2(max(c, 1e-10)) - minEv) / (maxEv - minEv));
    float3 x2 = c * c;
    float3 x4 = x2 * x2;
    c = 15.5 * x4 * x2 - 40.14 * x4 * c + 31.96 * x4 - 6.868 * x2 * c + 0.4298 * x2 + 0.1191 * c - 0.00232;
    c = pow(max(c * dsfAgxSlope.rgb + dsfAgxLook.z, 1e-6), dsfAgxLook.x);
    float l = dot(c, kLum709);
    c = l + dsfAgxLook.y * (c - l);
    c = mul(c, kAgxOutset);
    return pow(max(c, 1e-6), 2.2);
}

float3 HableF(float3 x)
{
    const float A = 0.15, B = 0.50, C = 0.10, D = 0.20, E = 0.02, F = 0.30;
    return ((x * (A * x + C * B) + D * E) / (x * (A * x + B) + D * F)) - E / F;
}
float3 Hable(float3 c)
{
    return HableF(2.0 * c) * 1.37906425;   // 1 / HableF(11.2), the white point
}

float LottesCurve(float x)
{
    x = max(x, 1e-6);
    return pow(x, dsfLottes.x) / (pow(x, dsfLottes.y) * dsfLottes.z + dsfLottes.w);
}
float3 Lottes(float3 c)
{
    c = max(c, 0);
    float peak = max(max(c.r, c.g), max(c.b, 1e-6));
    float3 ratio = c / peak;
    float tp = LottesCurve(peak);
    ratio = pow(max(ratio, 1e-6), dsfLottesX.x);
    ratio = lerp(ratio, 1, pow(saturate(tp), dsfLottesX.y));
    ratio = pow(max(ratio, 1e-6), dsfLottesX.z);
    return ratio * tp;
}

#if TONEMAP == 1
#define CURVE AcesHill
#elif TONEMAP == 2
#define CURVE AgX
#elif TONEMAP == 3
#define CURVE Hable
#elif TONEMAP == 4
#define CURVE Lottes
#elif TONEMAP == 5
#define CURVE AcesNarkowicz
#endif

float Hash12(float2 p)   // Dave Hoskins' hash without sine
{
    float3 p3 = frac(p.xyx * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return frac((p3.x + p3.y) * p3.z);
}

float3 SrgbEncode(float3 x)
{
    x = saturate(x);
    float3 hi = 1.055 * pow(max(x, 1e-6), 1.0 / 2.4) - 0.055;
    return (x <= 0.0031308) ? x * 12.92 : hi;
}

float4 main(PSIn i) : COLOR0
{
    // The game's composite: the scene through the particle layer, plus tinted bloom.
    float3 c = tex2D(g_samDiffuseMap, i.uv.xy).rgb;
    float4 p = tex2D(g_samParticles, i.uv.xy);
    float4 b = tex2D(g_samBloomSource, i.uv.xy);
    c = c * p.a + p.rgb + b.rgb * b.a * g_BloomTintColour.rgb;

    // The game's adapted exposure, the bias, the curve.
    float e = i.lum.w;
    float4 lp = g_v4LuminanceParams;
#if TONEMAP == 0
    float3 t = GameReinhard(c * dsfTone.y, e, lp);
#else
    float3 t = CURVE(c * (e * dsfTone.x * dsfTone.y));
    float3 tw = CURVE((lp.x * dsfTone.x).xxx);   // 1.0 where the game's curve reaches it (exposed W), bias excluded
    t = lerp(t, t / max(tw.g, 1e-4), dsfTone.w);
#endif
    t = saturate(t);
    t = saturate(lerp(dot(t, kLum709).xxx, t, dsfTone.z));

#if DSF_LAYOUT == 1
    // The game's grade, authored on its own curve: GameLutMix.
    float3 uvw = t * 0.9375 + 0.03125;
    float3 g = lerp(tex3D(g_samColourGradingFrom, uvw).rgb, tex3D(g_samColourGradingTo, uvw).rgb, g_SaturationParams.x);
    t = lerp(t, g, dsfGrade.x);
    float2 nz = tex2D(g_samNoise, i.uv.zw).xy * 2 - 1;
    float3 gg = t * ((nz.xxy / dot(float4(t, 1), g_NoiseParams3)) * g_NoiseParams2.x + g_NoiseParams2.z);
    t = lerp(t, gg, dsfOutput.z);
#endif

    // Own grain: triangular noise per grain cell, stronger in the shadows.
    float2 cell = floor(i.vpos * dsfGrain.z) + dsfGrain.w * float2(1031.0, 1979.0);
    float n = Hash12(cell) + Hash12(cell + 17.13) - 1.0;
    float response = lerp(1.0, saturate(1.0 - sqrt(dot(t, kLum709))), dsfGrain.y);
    t = max(t * (1.0 + dsfGrain.x * n * response), 0);

#if DSF_LAYOUT == 1
    float2 q = saturate(i.vig0.zw) * i.vig1.xy + i.vig1.zw;
    float v = saturate(g_ppeEdgeVignetteParams2.y - dot(q, q) * g_ppeEdgeVignetteParams2.x);
    t *= lerp(1.0, v * v, dsfOutput.w);
#endif
    float r = length((i.uv.xy - 0.5) * float2(dsfVignette.w, 1.0));
    t *= 1.0 - dsfVignette.x * saturate((r - dsfVignette.y) * dsfVignette.z);

    // Encode (OutputEncode) and +-1 LSB triangular dither before the 8-bit target.
    float3 o = lerp(saturate(t), SrgbEncode(t), dsfOutput.x);
    float dn = Hash12(i.vpos + dsfGrain.w * 389.0) - Hash12(i.vpos.yx + 71.0 + dsfGrain.w * 113.0);
    o += dn * (dsfOutput.y / 255.0);
    return float4(o, 1);
}
)";

// RCAS (robust contrast-adaptive sharpening) on the finished LDR frame before the HUD, at 1:1.
// A port of FsrRcasF from AMD FidelityFX FSR 1 (ffx_fsr1.h), which is under this licence:
//
//   Copyright (C) 2026 Advanced Micro Devices, Inc.
//
//   Permission is hereby granted, free of charge, to any person obtaining a copy
//   of this software and associated documentation files(the "Software"), to deal
//   in the Software without restriction, including without limitation the rights
//   to use, copy, modify, merge, publish, distribute, sublicense, and /or sell
//   copies of the Software, and to permit persons to whom the Software is
//   furnished to do so, subject to the following conditions :
//
//   The above copyright notice and this permission notice shall be included in
//   all copies or substantial portions of the Software.
//
//   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//   IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//   FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//   AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//   LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//   OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
//   THE SOFTWARE.
//
// Changes from the original: SM 2/3 HLSL (ps_2_b, drawn by D5DrawQuad without a vertex shader);
// point-sampled taps instead of loads; no input transform, no noise removal (FSR_RCAS_DENOISE
// off, as FSR's default); the limiter divisions guarded against 0 so a black or white
// neighbourhood gives no NaN; alpha passed through (FSR_RCAS_PASSTHROUGH_ALPHA).
const char kRcasShaderSource[] = R"(
sampler2D dsfSource : register(s0);
float4 dsfTexel : register(c0);   // x 1 / width, y 1 / height
float4 dsfRcas  : register(c1);   // x sharpness: exp2(-stops), 1 the strongest

#define FSR_RCAS_LIMIT (0.25 - (1.0 / 16.0))

float4 main(float2 uv : TEXCOORD0) : COLOR0
{
    //    b
    //  d e f
    //    h
    float3 b = tex2D(dsfSource, uv + float2(0.0, -dsfTexel.y)).rgb;
    float3 d = tex2D(dsfSource, uv + float2(-dsfTexel.x, 0.0)).rgb;
    float4 ee = tex2D(dsfSource, uv);
    float3 e = ee.rgb;
    float3 f = tex2D(dsfSource, uv + float2(dsfTexel.x, 0.0)).rgb;
    float3 h = tex2D(dsfSource, uv + float2(0.0, dsfTexel.y)).rgb;
    // Luma times 2.
    float bL = b.b * 0.5 + (b.r * 0.5 + b.g);
    float dL = d.b * 0.5 + (d.r * 0.5 + d.g);
    float eL = e.b * 0.5 + (e.r * 0.5 + e.g);
    float fL = f.b * 0.5 + (f.r * 0.5 + f.g);
    float hL = h.b * 0.5 + (h.r * 0.5 + h.g);
    // Min and max of the ring.
    float3 mn4 = min(min(min(b, d), f), h);
    float3 mx4 = max(max(max(b, d), f), h);
    const float2 peakC = float2(1.0, -1.0 * 4.0);
    // Limiters.
    float lowerLimiterMultiplier = saturate(eL / max(min(min(min(bL, dL), fL), hL), 1.0e-5));
    float3 hitMin = mn4 / max(4.0 * mx4, 1.0e-5) * lowerLimiterMultiplier;
    float3 hitMax = (peakC.x - mx4) / min(4.0 * mn4 + peakC.y, -1.0e-5);
    float3 lobe3 = max(-hitMin, hitMax);
    float lobe = max(-FSR_RCAS_LIMIT, min(max(max(lobe3.r, lobe3.g), lobe3.b), 0.0)) * dsfRcas.x;
    // Resolve.
    float rcpL = 1.0 / (4.0 * lobe + 1.0);
    float3 o = (lobe * b + lobe * d + lobe * h + lobe * f + e) * rcpL;
    return float4(o, ee.a);
}
)";

} // namespace pfx
