#pragma once

// [Windows]: building windows set back into the wall. The game draws a facade as one flat quad; the
// alpha of its texture is the glass mask the cube map reflection uses (saturate(a - 0.5) * 2). A
// patched copy of those pixel shaders starts with a prologue that marches the view ray into the
// wall where the mask says glass, and hands the rest of the shader the texture coordinate it hits;
// the shader ends with the frame's shadow on the result. Depth and motion stay the flat wall's.
//
// The prologue is HLSL (kPrologueSource), compiled once for each of the two ways the game reads the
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
    return o;
}
)hlsl";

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
        if (name >= size || set_index[0] != 3 || std::memchr(base + name, 0, size - name) == nullptr) {   // D3DXRS_SAMPLER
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
                }
            }
        }
        s->code.push_back(in);
        i += 1 + in.length;
    }
    return true;
}

// The prologue variant a game shader takes: 1 atlas, 0 plain texture, -1 not a glass shader.
inline int Variant(const Shader& s)
{
    if (!s.cube || !s.perturbation || s.diffuse < 0 || s.uv < 0 || s.view < 0) {
        return -1;
    }
    for (const Instruction& in : s.code) {
        if (in.opcode == kOpDsx) {
            return s.uv_mask == 0xF ? 1 : -1;
        }
    }
    return (s.uv_mask & 3) == 3 ? 0 : -1;
}

inline int VariantOf(const std::uint32_t* code, std::size_t count)
{
    Shader s;
    return Parse(code, count, &s) ? Variant(s) : -1;
}

inline std::uint32_t Renumber(std::uint32_t reg, int number) { return (reg & ~0x7FFu) | static_cast<std::uint32_t>(number); }
inline std::uint32_t Retype(std::uint32_t reg, std::uint32_t type, int number)
{
    return (reg & ~(0x70001800u | 0x7FFu)) | ((type & 7) << 28) | ((type & 0x18) << 8) | static_cast<std::uint32_t>(number);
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
    const int variant = Variant(body);
    if (variant < 0) {
        return kNotGlass;
    }
    Shader pro;
    if (!Parse(prologue, prologue_count, &pro) || pro.uv < 0 || pro.view < 0) {
        return kBadPrologue;
    }
    // Three temps carry the prologue's outputs, a fourth the shader's colour. The prologue ends
    // before the body starts, so the two share the rest.
    const int carry = std::max(body.max_temp, pro.max_temp) + 1;
    const int colour = carry + 3;
    if (colour > 31 || body.max_constant >= kFirstConstant) {
        return kNoRegisters;
    }

    std::vector<std::uint32_t> defs;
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
                reg = Renumber(reg, body.diffuse);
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
    for (const Instruction& in : body.code) {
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
            if (variant != 0 || (p[0] & 0x00FF0000u) != 0 || static_cast<int>(RegisterNumber(p[3])) != body.diffuse) {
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
        patched.push_back(p[0]);
        for (int k = 1; k <= in.length; ++k) {
            std::uint32_t reg = p[k];
            if (k == 1 && RegisterType(reg) == kRegColorOut) {
                if (RegisterNumber(reg) != 0) {
                    return kUnexpected;
                }
                written |= (reg >> 16) & 0xF;
                reg = Retype(reg, kRegTemp, colour);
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
    if (moved < 3 || written != 0xF) {
        return kUnexpected;
    }
    patched.insert(patched.end(), code + copied, code + count - 1);
    const std::uint32_t tail[] = {
        kOpMul | (3u << 24), Param(kRegColorOut, 0, 0x7), Param(kRegTemp, static_cast<std::uint32_t>(colour), 0xE4),
        Param(kRegTemp, static_cast<std::uint32_t>(carry + 2), 0x00),
        kOpMov | (2u << 24), Param(kRegColorOut, 0, 0x8), Param(kRegTemp, static_cast<std::uint32_t>(colour), 0xE4),
        kEndToken,
    };
    patched.insert(patched.end(), tail, tail + sizeof(tail) / sizeof(tail[0]));
    out->swap(patched);
    return kPatched;
}

}   // namespace winpar
