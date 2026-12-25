#pragma once

// [Windows]: building windows set back into the wall. The game draws a facade as one flat quad; the
// alpha of its texture is the glass mask the cube map reflection uses (saturate(a - 0.5) * 2). A
// patched copy of those pixel shaders starts with a prologue that marches the view ray into the
// wall where the mask says glass, and hands the rest of the shader the texture coordinate it hits;
// the shader ends with the frame's shadow on the result. Depth and motion stay the flat wall's.
//
// With a height map of the facade atlas (mod/tools/wypuklosci.py) the whole wall is marched, not the glass
// alone: cornices, window frames and boards stand out of it, joints go in, on walls without glass too.
// And where the game's own texture coordinates smear a tile along a wall, that texture is rebuilt.
//
// The patched shaders and the car paint also tell the helper what reflects (its SSR). The game's opaque
// shaders write 1 - z/w to alpha, always above 0, and nothing after the scene reads it: glass and paint
// get its negative.
//
// The prologue is HLSL (kPrologueSource), compiled once for each of the ways the game reads the
// facade texture, and spliced into the game's bytecode. Anything the patcher does not recognise
// leaves the shader as it is. No Windows dependency: tests/window_parallax_test.cpp runs the same
// code over the shaders in the game's packages.

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <vector>

#include "vs_jitter_patch.h"   // the token helpers

namespace winpar {

// The prologue's literals go to c192 and up; the game's pixel shaders stay below c59. They are defs,
// inside the patched shader only: the tone map's c200-c208 (postfx_shaders.h) do not mind.
constexpr int kFirstConstant = 192;
constexpr int kLastConstant = 223;
constexpr int kHeightSampler = 13;   // the game's shaders stay below s8
constexpr int kEyeConstant = 63;     // the height variant's one input from the mod: `eye` in the prologue

// DSF_ATLAS: 1 when uv.xy counts tiles of the 4096 atlas and uv.zw is the tile's corner, 0 for a plain
// texture. DEPTH (metres), SHADOW (0-1), FADE_START and FADE_END (metres).
constexpr char kPrologueSource[] = R"hlsl(
sampler2D facade : register(s0);

static const float kTile = 0.02734375;   // 112 of 4096 texels, as the game's readAtlasTexture2D
static const int kSteps = 12;

struct Out { float4 uv : COLOR0; float4 gradients : COLOR1; float4 shade : COLOR2; };

// 0 wall, 1 glass. The artists' glass is about 0.88 in alpha, shiny paint and metal mostly below 0.6.
// WALL is the reverse, blurred, for the shadow.
#if DSF_ATLAS
#define UV float4
#define GLASS(p) saturate(tex2Dlod(facade, float4(frac(p) * kTile + uv.zw, 0, lod)).a * 5 - 2.75)
#define WALL(p) (1 - saturate(tex2Dlod(facade, float4(frac(p) * kTile + uv.zw, 0, max(lod, 0) + 1.5)).a * 4 - 2))
#else
#define UV float2   // all the game's shader declares
#define GLASS(p) saturate(tex2Dgrad(facade, (p), gx, gy).a * 5 - 2.75)
#define WALL(p) (1 - saturate(tex2Dgrad(facade, (p), gx * 3, gy * 3).a * 4 - 2))
#endif

#if DSF_HEIGHT
// Height map: r how far below the highest point, 1 = RELIEF_RANGE metres; a the glass, DEPTH further in.
sampler2D heights : register(s1);   // bound at kHeightSampler
#define RELIEF_RANGE 0.13            // SKALA in wypuklosci.py
#define FULL (RELIEF_RANGE * RELIEF + DEPTH)
#define MAP(p) tex2Dlod(heights, float4(frac(p) * kTile + uv.zw, 0, max(lod, 0)))
float Below(float4 map) { return map.r * (RELIEF_RANGE * RELIEF) + map.a * DEPTH; }   // metres
float4 eye : register(c63);   // kEyeConstant: the camera from the object's origin, metres in the world's axes; w 1 if known
// What a stretched wall may take from beside its column, in tiles to each side, and how far that may differ
// from the column (seen in the second mip, where the grain of a wall is gone and window frames are not).
#define SPREAD 0.04
#define ALIKE 0.06
#define FACE(p) tex2Dlod(facade, float4(frac(p) * kTile + uv.zw, 0, max(lod, 1))).rgb

Out main(float4 uv : TEXCOORD0, float4 view : TEXCOORD2)
{
    Out o;
    float2 gx = ddx(uv.xy);
    float2 gy = ddy(uv.xy);
    float2 sx = abs(gx * 128);
    float2 sy = abs(gy * 128);
    float lod = 0.5 * log2(max((sx.x + sx.y) * (sy.x + sy.y), 1e-6));
    float3 px = -1000 * ddx(view.xyz);
    float3 py = -1000 * ddy(view.xyz);
    float range = length(view.xyz);
    float fade = saturate((FADE_END - range) / (FADE_END - FADE_START));
    float2 flat = uv.xy;   // the point on the flat wall
    float2 grain = uv.xy;  // the same for the fine second layer over it (CustomClosedupDetailedMapping)
    float2 hit = flat;
    float shade = 1;
    float4 at = MAP(flat);
    [branch] if (fade > 0.02) {
        // The wall's plane, and what a step in it is in texture coordinates.
        float3 v = view.xyz / range;
        float3 n = normalize(cross(px, py));
        float nv = dot(n, v);
        n *= nv < 0 ? -1 : 1;
        nv = abs(nv);
        float e = dot(px, px), f = dot(px, py), g = dot(py, py);
        float inv = 1000 / max(e * g - f * f, 1e-6);
        float3 cu = (px * g - py * f) * inv;
        float3 cv = (py * e - px * f) * inv;
        #define TO_UV(t) (dot(t, cu) * gx + dot(t, cv) * gy)

        // The sides of many bay windows, and ledges, have one coordinate of the texture for their whole width:
        // one column of a tile smeared into stripes. There the texture runs on along the wall, to and fro
        // within SPREAD of the column, wherever that looks like the column.
        float3 along_u = cu * gx.x + cv * gy.x, along_v = cu * gx.y + cv * gy.y;   // tiles a metre
        float lu = length(along_u), lv = length(along_v), dense = max(lu, lv);
        [branch] if (min(lu, lv) < 0.12 * dense && dense < 4 && eye.w * (60 - range) > 0) {
            float2 which = lu < lv ? float2(1, 0) : float2(0, 1);
            float3 side = abs(cross(n, lu < lv ? along_v : along_u) / dense);
            // Along the nearest axis of the world, and in steps of the density: both must not waver from
            // pixel to pixel. A wall at 45 degrees is well inside the first of its two.
            float3 axis = side.y > 0.8 ? float3(0, 1, 0) : side.x > 0.9 * side.z ? float3(1, 0, 0) : float3(0, 0, 1);
            float rate = exp2(0.5 * round(2 * log2(dense / dot(side, axis))));
            float onward = dot(eye.xyz - view.xyz, axis) * rate;
            float turn = frac(onward / (4 * SPREAD));
            grain += onward * which;   // a pattern without tiles: no turning back, and nothing it must look like
            float column = dot(floor(flat), which) + clamp(dot(frac(flat), which), SPREAD, 1 - SPREAD);
            float2 moved = lerp(flat, column + SPREAD * (abs(4 * turn - 2) - 1), which);
            // The whole stretch is looked at, not only this pixel's part: a row of the wall is rebuilt or it is not.
            float3 own = FACE(flat);
            float3 differs = 0;
            [unroll] for (int k = 0; k < 4; ++k) {
                float2 beside = lerp(flat, column + SPREAD * (k < 2 ? k * 0.5 - 1 : k * 0.5 - 0.5), which);
                differs = max(differs, abs(FACE(beside) - own));
                float4 step = abs(MAP(beside) - at);   // a frame in the colour of the wall
                differs = max(differs, 0.25 * max(step.r, step.a));
            }
            [flatten] if (max(differs.r, max(differs.g, differs.b)) < ALIKE * saturate((60 - range) / 20)) {
                flat = moved;
                float slope = (turn < 0.5 ? -0.001 : 0.001) * rate;
                gx = lerp(gx, slope * dot(px, axis), which);
                gy = lerp(gy, slope * dot(py, axis), which);
                at = MAP(flat);
            }
        }

        // A tile is about 4 m of wall. On a small object (a junction box) the same picture is smaller and its
        // relief next to nothing: what is a board on a wall is a stain there.
        float size = saturate(0.35 / max(length(cu * gx.x + cv * gy.x), 1e-3));
        size *= size * fade;

        float full = FULL * size;
        float2 shift = TO_UV((n * nv - v) * (full / max(nv, 0.3)));
        // The step that goes under the surface: from before.x (before.y above it) to after.x (after.y below).
        float2 last = float2(0, Below(at) / FULL);
        float2 before = float2(1, 1e-4), after = float2(1, -1e-4);
        float open = 1;   // still in front of the surface
        [unroll] for (int i = 1; i <= HEIGHT_STEPS; ++i) {
            float layer = i / (float)HEIGHT_STEPS;
            float2 step = float2(layer, Below(MAP(flat + shift * layer)) / FULL - layer);
            float now = step.y < 0 ? open : 0;
            before = lerp(before, last, now);
            after = lerp(after, step, now);
            open -= now;
            last = step;
        }
        // Where in that step, or edges would be cut into the steps' layers.
        [unroll] for (int k = 0; k < 3; ++k) {
            float t = k < 2 ? 0.5 * (before.x + after.x) : lerp(before.x, after.x, before.y / max(before.y - after.y, 1e-4));
            float2 step = float2(t, Below(MAP(flat + shift * t)) / FULL - t);
            float under = step.y < 0 ? 1 : 0;
            before = lerp(step, before, under);
            after = lerp(after, step, under);
        }
        float s = saturate(lerp(before.x, after.x, before.y / max(before.y - after.y, 1e-4)));
        // What lies past the tile's edge may be another tile on another wall, and the opposite side of this one
        // would show there: from halfway to the edge on the shift gets shorter and never crosses it.
        float2 off = shift * s;
        float2 room = max(off > 0 ? 1 - frac(flat) : frac(flat), 1e-4);
        float2 far = max(abs(off), 1e-6);
        off *= far < 0.5 * room ? 1 : (room - 0.25 * room * room / far) / far;
        hit = flat + off;
        at = MAP(hit);

        // Light comes from the sky: what stands out above and beside a point takes some of it, and an upper
        // edge with nothing in front of it gets more. Elevations as the sine of their angle.
        float here = Below(at) * size;
        float3 up = float3(0, 1, 0) - n * n.y;
        float2 u = TO_UV(up) * size;
        float2 w = TO_UV(cross(up, n)) * size;
        #define OVER(to, t) (here - Below(MAP(hit + (to) * (t))) * size)
        #define SINE(d, t) (saturate(d) / sqrt((d) * (d) + (t) * (t) * size * size + 1e-6))
        float d0 = OVER(u, 0.05), d1 = OVER(u, 0.11), d2 = OVER(u, 0.2), d3 = OVER(u, 0.34);
        float above = max(max(SINE(d0, 0.05), SINE(d1, 0.11)), max(SINE(d2, 0.2), SINE(d3, 0.34)));
        float d4 = OVER(w, 0.07), d5 = OVER(-w, 0.07);
        float beside = SINE(d4, 0.07) + SINE(d5, 0.07);
        shade = (1 - SHADOW * (0.5 * above + 0.13 * beside)) * (1 + 0.2 * SHADOW * saturate(d0 * -25));
        shade = lerp(1, shade, fade);
    }
    o.uv = float4(hit, uv.zw);
    o.gradients = float4(grain, uv.zw);   // these shaders make their own gradients
    o.shade = lerp(shade, 1, saturate(view.w));
    o.shade.y = at.a > 0.5 ? -1 : 1;
    return o;
}
#else
Out main(UV uv : TEXCOORD0, float4 view : TEXCOORD2)   // view.xyz: camera - surface, metres; w: fog
{
    Out o;
    float2 gx = ddx(uv.xy);
    float2 gy = ddy(uv.xy);
    float2 sx = abs(gx * 128);
    float2 sy = abs(gy * 128);
    float lod = 0.5 * log2(max((sx.x + sx.y) * (sy.x + sy.y), 1e-6));
    float3 px = -1000 * ddx(view.xyz);
    float3 py = -1000 * ddy(view.xyz);
    float range = length(view.xyz);
    float fade = saturate((FADE_END - range) / (FADE_END - FADE_START));
    float2 hit = uv.xy;
    float shade = 1;
    float mask = GLASS(uv.xy);
    [branch] if (mask * fade > 0.02) {
        // The wall's plane, and what a step in it is in texture coordinates.
        float3 v = view.xyz / range;
        float3 n = normalize(cross(px, py));
        float nv = dot(n, v);
        n *= nv < 0 ? -1 : 1;
        nv = abs(nv);
        float e = dot(px, px), f = dot(px, py), g = dot(py, py);
        float inv = 1000 / max(e * g - f * f, 1e-6);
        float3 cu = (px * g - py * f) * inv;
        float3 cv = (py * e - px * f) * inv;
        #define TO_UV(t) (dot(t, cu) * gx + dot(t, cv) * gy)

        float3 slide = (n * nv - v) * (DEPTH * fade / max(nv, 0.3));
        float2 shift = TO_UV(slide);
        float last = mask;
        float s = 1;
        float open = 1;   // still in front of the surface
        [unroll] for (int i = 1; i <= kSteps; ++i) {
            float layer = i / (float)kSteps;
            float h = GLASS(uv.xy + shift * layer) - layer;
            float at = layer + (1.0 / kSteps) * h / max(last - h, 1e-4);
            float now = h < 0 ? open : 0;
            s = lerp(s, at, now);
            open -= now;
            last = h;
        }
        s = saturate(s);
        hit = uv.xy + shift * s;

        // What the frame hides from the sky: mostly from above, less from the sides.
        float3 up = float3(0, 1, 0) - n * n.y;
        float2 u = TO_UV(up) * DEPTH;
        float3 across = cross(up, n);
        float2 w = TO_UV(across) * DEPTH;
        float hidden = WALL(hit + u * 0.3) * 0.20 + WALL(hit + u * 0.7) * 0.16 +
            WALL(hit + u * 1.1) * 0.12 + WALL(hit + u * 1.6) * 0.08 +
            WALL(hit + w * 0.4) * 0.10 + WALL(hit - w * 0.4) * 0.10;
        shade = 1 - SHADOW * fade * saturate(mask * 4) * lerp(hidden, 0.35, saturate((1 - s) * 4));   // and the sides of the hole
    }
    o.uv = 0;
    o.uv.xy = hit;
#if DSF_ATLAS
    o.uv.zw = uv.zw;
#endif
    o.gradients = float4(gx, gy);
    o.shade = lerp(shade, 1, saturate(view.w));
    o.shade.y = GLASS(hit) > 0.5 ? -1 : 1;
    return o;
}
#endif
)hlsl";

// The ways the game reads the facade texture, and the height map's.
enum { kPlain = 0, kAtlas = 1, kHeight = 2, kVariants = 3 };
inline const char* VariantName(int variant)
{
    static const char* const names[kVariants] = {"plain texture", "atlas", "atlas with heights"};
    return variant >= 0 && variant < kVariants ? names[variant] : "?";
}

enum Result
{
    kPatched,
    kNotGlass,        // not a ps_3_0 building shader with reflecting glass
    kMalformed,
    kUnexpected,      // the constant table matches, the code is not as the known ones
    kNoRegisters,
    kBadPrologue,
    kResultCount
};

inline const char* ResultName(Result result)
{
    static const char* const names[kResultCount] = {"patched", "not a glass shader", "malformed", "unexpected code", "no free registers", "bad prologue"};
    return result < kResultCount ? names[result] : "?";
}

enum : std::uint32_t
{
    kOpAdd = 2, kOpMul = 5, kOpFrc = 19, kOpTexld = 66, kOpDsx = 91, kOpTexldd = 93,
    kRegColorOut = 8, kRegSampler = 10, kUsageTexcoord = 5, kPs30 = 0xFFFF0300u,
};

struct Instruction
{
    std::size_t at = 0;         // index of the opcode token
    std::uint32_t opcode = 0;
    int length = 0;             // parameter tokens
};

struct Shader
{
    std::vector<Instruction> code;      // dcl and def too, comments left out
    int uv = -1;                        // the input registers of TEXCOORD0 and TEXCOORD2
    int view = -1;
    std::uint32_t uv_mask = 0;
    int max_temp = -1;
    int max_constant = -1;
    int diffuse = -1;                   // samplers by the constant table
    bool cube = false;
    bool perturbation = false;
    bool boost = false;                 // g_hCubemapLuminanceBoost: a car's reflecting material
    int alpha = -1;                     // the last instruction that writes oC0.w alone
};

inline void ReadSamplers(const std::uint32_t* comment, std::uint32_t words, Shader* s)
{
    if (words < 8 || comment[0] != 0x42415443u) {   // 'CTAB'
        return;
    }
    const auto* base = reinterpret_cast<const char*>(comment + 1);
    const std::size_t size = (words - 1) * 4u;
    const std::uint32_t count = comment[4];
    const std::uint32_t info = comment[5];
    for (std::uint32_t c = 0; c < count; ++c) {
        const std::size_t at = static_cast<std::size_t>(info) + 20u * c;
        if (at + 20 > size) {
            return;
        }
        std::uint32_t name = 0;
        std::uint16_t set_index[2] = {};
        std::memcpy(&name, base + at, 4);
        std::memcpy(set_index, base + at + 4, 4);
        if (name >= size || std::memchr(base + name, 0, size - name) == nullptr) {
            continue;
        }
        if (std::strcmp(base + name, "g_hCubemapLuminanceBoost") == 0) {
            s->boost = true;
        }
        if (set_index[0] != 3) {   // D3DXRS_SAMPLER
            continue;
        }
        if (std::strcmp(base + name, "g_samDiffuseMap") == 0) {
            s->diffuse = set_index[1];
        } else if (std::strcmp(base + name, "g_samCubeMap") == 0) {
            s->cube = true;
        } else if (std::strcmp(base + name, "g_samNormalPerturbation") == 0) {
            s->perturbation = true;
        }
    }
}

// Splits ps_3_0 bytecode (count tokens, end token included) into instructions.
inline bool Parse(const std::uint32_t* code, std::size_t count, Shader* s)
{
    using namespace vsjitter;
    if (count < 2 || code[0] != kPs30 || code[count - 1] != kEndToken) {
        return false;
    }
    std::size_t i = 1;
    while (i < count - 1) {
        const std::uint32_t t = code[i];
        if ((t & 0xFFFF) == kOpComment) {
            const std::uint32_t words = (t >> 16) & 0x7FFF;
            if (i + 1 + words > count - 1) {
                return false;
            }
            ReadSamplers(code + i + 1, words, s);
            i += 1 + words;
            continue;
        }
        Instruction in;
        in.at = i;
        in.opcode = t & 0xFFFF;
        in.length = static_cast<int>((t >> 24) & 0xF);
        if ((t & 0x80000000u) != 0 || i + 1 + in.length > count - 1) {
            return false;
        }
        if (in.opcode == kOpDcl && in.length == 2) {
            const std::uint32_t usage = code[i + 1];
            const std::uint32_t reg = code[i + 2];
            if (RegisterType(reg) == kRegInput && (usage & 0x1F) == kUsageTexcoord) {
                const std::uint32_t index = (usage >> 16) & 0xF;
                if (index == 0) {
                    s->uv = static_cast<int>(RegisterNumber(reg));
                    s->uv_mask = (reg >> 16) & 0xF;
                } else if (index == 2) {
                    s->view = ((reg >> 16) & 0xF) == 0xF ? static_cast<int>(RegisterNumber(reg)) : -1;
                }
            }
        } else {
            const int params = in.opcode == kOpDef ? 1 : in.opcode == kOpDefI || in.opcode == kOpDefB ? 0 : in.length;
            for (int p = 1; p <= params; ++p) {
                const std::uint32_t reg = code[i + p];
                if (IsRelative(reg)) {
                    return false;
                }
                const int number = static_cast<int>(RegisterNumber(reg));
                if (RegisterType(reg) == kRegTemp) {
                    s->max_temp = std::max(s->max_temp, number);
                } else if (RegisterType(reg) == kRegConst) {
                    s->max_constant = std::max(s->max_constant, number);
                } else if (p == 1 && RegisterType(reg) == kRegColorOut && number == 0 && ((reg >> 16) & 0xF) == 8) {
                    s->alpha = static_cast<int>(s->code.size());
                }
            }
        }
        s->code.push_back(in);
        i += 1 + in.length;
    }
    return true;
}

// The prologue variant a game shader takes, -1 for none. heights: there is a height map of the atlas.
inline int Variant(const Shader& s, bool heights)
{
    if (s.diffuse < 0 || s.uv < 0 || s.view < 0) {
        return -1;
    }
    const bool glass = s.cube && s.perturbation;
    for (const Instruction& in : s.code) {
        if (in.opcode == kOpDsx) {   // readAtlasTexture2D
            return s.uv_mask != 0xF ? -1 : heights ? kHeight : glass ? kAtlas : -1;
        }
    }
    return glass && (s.uv_mask & 3) == 3 ? kPlain : -1;
}

inline int VariantOf(const std::uint32_t* code, std::size_t count, bool heights)
{
    Shader s;
    return Parse(code, count, &s) ? Variant(s, heights) : -1;
}

// Whether alpha gets 1 - z/w: mad oC0.w, position.z, -1 / position.w, 1. Others write an opacity there.
inline bool DepthInAlpha(const std::uint32_t* code, const Shader& s)
{
    using namespace vsjitter;
    if (s.alpha < 0) {
        return false;
    }
    const Instruction& in = s.code[s.alpha];
    return in.opcode == kOpMad && in.length == 4 && RegisterType(code[in.at + 2]) == kRegInput && RegisterType(code[in.at + 3]) == kRegTemp &&
        ((code[in.at + 3] >> 24) & 0xF) == 1 && RegisterType(code[in.at + 4]) == kRegConst && ((code[in.at + 4] >> 24) & 0xF) == 0;
}

enum CarMaterial { kNotCar, kCarPaint, kCarGlass };

// A car's reflecting materials. Paint (opaque): out is the shader with alpha negated. Glass has its opacity
// in alpha; the draw's blend states mark it (car_glass in window_parallax.inl).
inline CarMaterial CarPaint(const std::uint32_t* code, std::size_t count, std::vector<std::uint32_t>* out)
{
    out->clear();
    Shader s;
    if (!Parse(code, count, &s) || !s.boost || s.perturbation || s.alpha < 0) {
        return kNotCar;
    }
    if (!DepthInAlpha(code, s)) {
        return kCarGlass;
    }
    out->assign(code, code + count);
    const std::size_t at = s.code[s.alpha].at;
    (*out)[at + 3] ^= 1u << 24;   // the negate modifier of the factor and of the sum
    (*out)[at + 4] ^= 1u << 24;
    return kCarPaint;
}

inline std::uint32_t Renumber(std::uint32_t reg, int number) { return (reg & ~0x7FFu) | static_cast<std::uint32_t>(number); }
inline std::uint32_t Retype(std::uint32_t reg, std::uint32_t type, int number)
{
    return (reg & ~(0x70001800u | 0x7FFu)) | ((type & 7) << 28) | ((type & 0x18) << 8) | static_cast<std::uint32_t>(number);
}

// Whether the first instruction to read what instruction n writes takes it as a texture coordinate.
inline bool FeedsTexture(const std::uint32_t* code, const Shader& s, std::size_t n)
{
    const std::uint32_t written = code[s.code[n].at + 1];
    for (std::size_t i = n + 1; i < s.code.size(); ++i) {
        for (int k = 2; k <= s.code[i].length; ++k) {
            const std::uint32_t reg = code[s.code[i].at + k];
            if (vsjitter::RegisterType(reg) == vsjitter::RegisterType(written) && vsjitter::RegisterNumber(reg) == vsjitter::RegisterNumber(written)) {
                return s.code[i].opcode == kOpTexld && k == 2;
            }
        }
    }
    return false;
}

// Patches a game shader with the prologue compiled for its Variant. `out` stays empty unless kPatched.
inline Result Patch(const std::uint32_t* code, std::size_t count, const std::uint32_t* prologue, std::size_t prologue_count,
    std::vector<std::uint32_t>* out)
{
    using namespace vsjitter;
    out->clear();
    Shader body;
    if (!Parse(code, count, &body)) {
        return count > 0 && code[0] == kPs30 ? kMalformed : kNotGlass;
    }
    Shader pro;
    if (!Parse(prologue, prologue_count, &pro) || pro.uv < 0 || pro.view < 0) {
        return kBadPrologue;
    }
    bool heights = false;   // whether the prologue reads the height map
    for (const Instruction& in : pro.code) {
        heights |= in.opcode == kOpDcl && RegisterType(prologue[in.at + 2]) == kRegSampler && RegisterNumber(prologue[in.at + 2]) == 1;
    }
    const int variant = Variant(body, heights);
    if (variant < 0) {
        return kNotGlass;
    }
    // Three temps carry the prologue's outputs, a fourth the shader's colour. The prologue ends
    // before the body starts, so the two share the rest.
    const int carry = std::max(body.max_temp, pro.max_temp) + 1;
    const int colour = carry + 3;
    if (colour > 31 || body.max_constant >= (heights ? kEyeConstant : kFirstConstant)) {
        return kNoRegisters;
    }

    std::vector<std::uint32_t> defs;
    if (heights) {
        const std::uint32_t declare[] = {kOpDcl | (2u << 24), 0x90000000u, Param(kRegSampler, kHeightSampler, 0xF)};   // dcl_2d
        defs.insert(defs.end(), declare, declare + 3);
    }
    std::vector<std::uint32_t> head;
    int constant[256];
    std::fill(constant, constant + 256, -1);
    int next = kFirstConstant;
    for (const Instruction& in : pro.code) {
        if (in.opcode == kOpDef) {
            const std::uint32_t reg = prologue[in.at + 1];
            if (RegisterNumber(reg) > 255 || next > kLastConstant) {
                return kNoRegisters;
            }
            constant[RegisterNumber(reg)] = next;
            defs.push_back(prologue[in.at]);
            defs.push_back(Renumber(reg, next++));
            defs.insert(defs.end(), prologue + in.at + 2, prologue + in.at + 1 + in.length);
            continue;
        }
        if (in.opcode == kOpDcl) {
            continue;   // the body declares them all
        }
        if (in.opcode == kOpDefI || in.opcode == kOpDefB) {
            return kBadPrologue;
        }
        head.push_back(prologue[in.at]);
        for (int p = 1; p <= in.length; ++p) {
            std::uint32_t reg = prologue[in.at + p];
            const int number = static_cast<int>(RegisterNumber(reg));
            switch (RegisterType(reg)) {
            case kRegTemp:
                break;
            case kRegConst:
                if (number == kEyeConstant && constant[number] < 0) {
                    break;
                }
                if (number > 255 || constant[number] < 0) {
                    return kBadPrologue;
                }
                reg = Renumber(reg, constant[number]);
                break;
            case kRegInput:
                if (number != pro.uv && number != pro.view) {
                    return kBadPrologue;
                }
                reg = Renumber(reg, number == pro.uv ? body.uv : body.view);
                break;
            case kRegSampler:
                reg = Renumber(reg, number == 1 ? kHeightSampler : body.diffuse);
                break;
            case kRegColorOut:
                if (number > 2) {
                    return kBadPrologue;
                }
                reg = Retype(reg, kRegTemp, carry + number);
                break;
            default:
                return kBadPrologue;
            }
            head.push_back(reg);
        }
    }

    // The body: its declarations as they are, the prologue, then the code reading the moved uv.
    std::vector<std::uint32_t> patched(code, code + 1);
    bool defined = false;
    bool started = false;
    int moved = 0;
    std::uint32_t written = 0;
    std::size_t copied = 1;
    for (std::size_t n = 0; n < body.code.size(); ++n) {
        const Instruction& in = body.code[n];
        patched.insert(patched.end(), code + copied, code + in.at);   // comments (the constant table)
        copied = in.at + 1 + in.length;
        if (!defined) {
            defined = true;
            patched.insert(patched.end(), defs.begin(), defs.end());
        }
        const std::uint32_t* p = code + in.at;
        if (in.opcode == kOpDcl || in.opcode == kOpDef || in.opcode == kOpDefI || in.opcode == kOpDefB) {
            patched.insert(patched.end(), p, p + 1 + in.length);
            continue;
        }
        if (!started) {
            started = true;
            patched.insert(patched.end(), head.begin(), head.end());
        }
        const auto reads_uv = [&](std::uint32_t reg) {
            return RegisterType(reg) == kRegInput && static_cast<int>(RegisterNumber(reg)) == body.uv;
        };
        if (in.opcode == kOpTexld && in.length == 3 && reads_uv(p[2])) {
            // The mip level must not jump where the moved uv does: the original's gradients.
            if (variant != kPlain || (p[0] & 0x00FF0000u) != 0 || static_cast<int>(RegisterNumber(p[3])) != body.diffuse) {
                return kUnexpected;
            }
            ++moved;
            patched.push_back(kOpTexldd | (5u << 24));
            patched.push_back(p[1]);
            patched.push_back(Retype(p[2], kRegTemp, carry));
            patched.push_back(p[3]);
            patched.push_back(Param(kRegTemp, static_cast<std::uint32_t>(carry + 1), 0x54));   // .xyyy
            patched.push_back(Param(kRegTemp, static_cast<std::uint32_t>(carry + 1), 0xFE));   // .zwww
            continue;
        }
        const bool grain = heights && in.opcode == kOpMul && FeedsTexture(code, body, n);
        patched.push_back(p[0]);
        for (int k = 1; k <= in.length; ++k) {
            std::uint32_t reg = p[k];
            if (k == 1 && RegisterType(reg) == kRegColorOut) {
                if (RegisterNumber(reg) != 0) {
                    return kUnexpected;
                }
                written |= (reg >> 16) & 0xF;
                reg = Retype(reg, kRegTemp, colour);
            } else if (k > 1 && reads_uv(reg) && grain) {
                reg = Retype(reg, kRegTemp, carry + 1);
            } else if (k > 1 && reads_uv(reg) && in.opcode != kOpMul) {
                // mul: the input of dsx and dsy, and the dirt over the wall. Both stay on the flat wall.
                if (in.opcode != kOpFrc && in.opcode != kOpAdd && in.opcode != kOpMad) {
                    return kUnexpected;
                }
                ++moved;
                reg = Retype(reg, kRegTemp, carry);
            }
            patched.push_back(reg);
        }
    }
    if (moved < (body.cube ? 3 : 2) || written != 0xF) {   // the glass also takes the tile's number from it
        return kUnexpected;
    }
    patched.insert(patched.end(), code + copied, code + count - 1);
    const bool depth_alpha = DepthInAlpha(code, body);
    const std::uint32_t tail[] = {
        kOpMul | (3u << 24), Param(kRegColorOut, 0, 0x7), Param(kRegTemp, static_cast<std::uint32_t>(colour), 0xE4),
        Param(kRegTemp, static_cast<std::uint32_t>(carry + 2), 0x00),
    };
    patched.insert(patched.end(), tail, tail + sizeof(tail) / sizeof(tail[0]));
    patched.push_back(depth_alpha ? kOpMul | (3u << 24) : kOpMov | (2u << 24));
    patched.push_back(Param(kRegColorOut, 0, 0x8));
    patched.push_back(Param(kRegTemp, static_cast<std::uint32_t>(colour), 0xE4));
    if (depth_alpha) {
        patched.push_back(Param(kRegTemp, static_cast<std::uint32_t>(carry + 2), 0x55));   // glass: negative
    }
    patched.push_back(kEndToken);
    out->swap(patched);
    return kPatched;
}

}   // namespace winpar
