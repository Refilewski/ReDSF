// Post-FX, tone map and sharpening: the parts without D3D9 (postfx.inl uses them, and
// tests/postfx_test.cpp checks them on their own).
//  - The camera of the game's view-projection, as dlss5_feed.inl solves it (row-major, applied to
//    column vectors, row 3 = the view direction), and FRAME_PARAMS' camera-relative matrices.
//    Everything is done in double and converted to float at the end: the game's world is
//    kilometres across, and a float view-projection that keeps the world position loses the
//    centimetres post-FX need.
//  - The game's tone map pixel shader recognised by its constant table (names and registers),
//    not by a hash: the hash changes with any rebuild of the same source.
//  - The tone curves offered by [ToneMap] Curve and their calibration (research in docs/postfx.md).
#pragma once

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstring>

#include "../dlss5/include/dsf_dlss5_protocol.h"

namespace pfx {

// ---------------------------------------------------------------------------------------
// 4x4 matrices, row-major (element [r * 4 + c]), applied to column vectors.

inline void Multiply4x4(const double* a, const double* b, double* out)
{
    double r[16] = {};
    for (int row = 0; row < 4; ++row) {
        for (int col = 0; col < 4; ++col) {
            double sum = 0.0;
            for (int k = 0; k < 4; ++k) {
                sum += a[row * 4 + k] * b[k * 4 + col];
            }
            r[row * 4 + col] = sum;
        }
    }
    std::memcpy(out, r, sizeof(r));
}

// Gauss-Jordan with partial pivoting. False for a singular (or non-finite) matrix.
inline bool Invert4x4(const double* m, double* out)
{
    double a[4][8] = {};
    for (int r = 0; r < 4; ++r) {
        for (int c = 0; c < 4; ++c) {
            a[r][c] = m[r * 4 + c];
            a[r][c + 4] = r == c ? 1.0 : 0.0;
        }
    }
    for (int col = 0; col < 4; ++col) {
        int pivot = col;
        for (int r = col + 1; r < 4; ++r) {
            if (std::fabs(a[r][col]) > std::fabs(a[pivot][col])) {
                pivot = r;
            }
        }
        if (!(std::fabs(a[pivot][col]) > 1e-300)) {
            return false;
        }
        if (pivot != col) {
            for (int c = 0; c < 8; ++c) {
                const double t = a[col][c];
                a[col][c] = a[pivot][c];
                a[pivot][c] = t;
            }
        }
        const double inv = 1.0 / a[col][col];
        for (int c = 0; c < 8; ++c) {
            a[col][c] *= inv;
        }
        for (int r = 0; r < 4; ++r) {
            if (r == col) {
                continue;
            }
            const double factor = a[r][col];
            for (int c = 0; c < 8; ++c) {
                a[r][c] -= factor * a[col][c];
            }
        }
    }
    for (int r = 0; r < 4; ++r) {
        for (int c = 0; c < 4; ++c) {
            out[r * 4 + c] = a[r][c + 4];
            if (!std::isfinite(out[r * 4 + c])) {
                return false;
            }
        }
    }
    return true;
}

// ---------------------------------------------------------------------------------------
// The camera of a perspective view-projection VP (D3D clip space: depth 0 at near, 1 at far).
// Rows 0, 1 and 3 vanish at the camera, so the camera solves R * c = -(r0.w, r1.w, r3.w) with R
// the xyz of those rows (dlss5_feed.inl, D5CameraOf, does the same). Row 3 is the view direction
// times the projection's w scale s (1 in this game) and row 2 is parallel to it, so with
// A = |r2.xyz| / s and B = (r2.w - |r2.xyz| / |r3.xyz| * r3.w) / s:
//   depth(d) = A + B / d for a point d metres in front, so near = -B / A and far = -B / (A - 1).
// Rows 0 and 1, with any part along the view direction taken out (an off-centre projection), are
// right / tan(fovX / 2) and up / tan(fovY / 2) times s.
struct Camera
{
    double position[3] = {};
    double right[3] = {};
    double up[3] = {};
    double forward[3] = {};   // into the screen
    double near_m = 0.0;
    double far_m = 0.0;
    double tan_half_x = 0.0;
    double tan_half_y = 0.0;
};

constexpr double kFarLimit = 1.0e7;   // an infinite far plane (A <= 1) is reported as this

inline double Dot3(const double* a, const double* b)
{
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

inline bool CameraOf(const float* vp, Camera* cam)
{
    double m[16] = {};
    for (int i = 0; i < 16; ++i) {
        m[i] = vp[i];
        if (!std::isfinite(m[i])) {
            return false;
        }
    }
    const double* r0 = m;
    const double* r1 = m + 4;
    const double* r2 = m + 8;
    const double* r3 = m + 12;
    const double s = std::sqrt(Dot3(r3, r3));
    if (!(s > 1e-9)) {
        return false;
    }
    // Position: Cramer on the rows 0, 1, 3.
    const double a = r0[0], b = r0[1], c = r0[2], d = r1[0], e = r1[1], f = r1[2], g = r3[0], h = r3[1], k = r3[2];
    const double det = a * (e * k - f * h) - b * (d * k - f * g) + c * (d * h - e * g);
    if (!std::isfinite(det) || std::fabs(det) < 1e-12) {
        return false;
    }
    const double inv[9] = {(e * k - f * h) / det, (c * h - b * k) / det, (b * f - c * e) / det, (f * g - d * k) / det, (a * k - c * g) / det,
        (c * d - a * f) / det, (d * h - e * g) / det, (b * g - a * h) / det, (a * e - b * d) / det};
    const double rhs[3] = {-r0[3], -r1[3], -r3[3]};
    for (int i = 0; i < 3; ++i) {
        cam->position[i] = inv[i * 3 + 0] * rhs[0] + inv[i * 3 + 1] * rhs[1] + inv[i * 3 + 2] * rhs[2];
        cam->forward[i] = r3[i] / s;
    }
    // Right and up: rows 0 and 1 without their part along the view direction.
    double x[3] = {}, y[3] = {};
    const double x_along = Dot3(r0, cam->forward);
    const double y_along = Dot3(r1, cam->forward);
    for (int i = 0; i < 3; ++i) {
        x[i] = r0[i] - x_along * cam->forward[i];
        y[i] = r1[i] - y_along * cam->forward[i];
    }
    const double sx = std::sqrt(Dot3(x, x));
    const double sy = std::sqrt(Dot3(y, y));
    if (!(sx > 1e-9) || !(sy > 1e-9)) {
        return false;
    }
    for (int i = 0; i < 3; ++i) {
        cam->right[i] = x[i] / sx;
        cam->up[i] = y[i] / sy;
    }
    cam->tan_half_x = s / sx;
    cam->tan_half_y = s / sy;
    // Depth: A and B of depth(d) = A + B / d, with the VP scaled so that w is the view distance.
    const double z_length = std::sqrt(Dot3(r2, r2));
    if (Dot3(r2, cam->forward) <= 0.0) {
        return false;   // reversed or not a perspective depth: the solve never produces that
    }
    const double big_a = z_length / s;
    const double big_b = (r2[3] - (z_length / s) * r3[3]) / s;
    if (!(big_a > 1e-12) || !(big_b < 0.0)) {
        return false;
    }
    cam->near_m = -big_b / big_a;
    cam->far_m = big_a - 1.0 > 1e-12 ? (std::min)(-big_b / (big_a - 1.0), kFarLimit) : kFarLimit;
    return std::isfinite(cam->near_m) && cam->near_m > 0.0 && cam->far_m > cam->near_m;
}

// VP * T(c): the matrix for camera-relative positions p - c (T(c) moves p - c back to p).
// Its translation column is VP * (c, 1), worked out in double.
inline void CameraRelative(const float* vp, const double* c, double* out)
{
    for (int row = 0; row < 4; ++row) {
        const double x = vp[row * 4 + 0], y = vp[row * 4 + 1], z = vp[row * 4 + 2], w = vp[row * 4 + 3];
        out[row * 4 + 0] = x;
        out[row * 4 + 1] = y;
        out[row * 4 + 2] = z;
        out[row * 4 + 3] = x * c[0] + y * c[1] + z * c[2] + w;
    }
}

// World up from the camera's up vector: in a driving game the camera mostly looks along the
// ground, so the up vector, averaged over a second or so, lies near one world axis. That axis
// (with its sign) is world up once it has held for a while; a camera rolled or pitched far off
// it (a crash, a top-down replay view) only makes it less certain.
struct UpTracker
{
    double average[3] = {};
    bool started = false;
    int axis = -1;           // 0..2, -1 unknown
    int sign = 0;
    int candidate_axis = -1;
    int candidate_sign = 0;
    int candidate_frames = 0;
    int held_frames = 0;
};

constexpr int kUpSwitchFrames = 30;     // another axis must hold this long to take over
constexpr int kUpConfidentFrames = 10;  // and the axis this long to be reported with w = 1
constexpr double kUpMinAlignment = 0.85;   // |average . axis| for w = 1 (about 32 degrees)

// up: the camera's unit up vector this frame. out: xyz the axis (or the average while there is
// none), w 1 when confident.
inline void TrackUp(UpTracker* t, const double* up, float* out)
{
    if (!t->started) {
        std::memcpy(t->average, up, sizeof(t->average));
        t->started = true;
    } else {
        for (int i = 0; i < 3; ++i) {
            t->average[i] = 0.9 * t->average[i] + 0.1 * up[i];
        }
    }
    const double length = std::sqrt(Dot3(t->average, t->average));
    double unit[3] = {0.0, 0.0, 0.0};
    if (length > 1e-9) {
        for (int i = 0; i < 3; ++i) {
            unit[i] = t->average[i] / length;
        }
    }
    int axis = 0;
    for (int i = 1; i < 3; ++i) {
        if (std::fabs(unit[i]) > std::fabs(unit[axis])) {
            axis = i;
        }
    }
    const int sign = unit[axis] >= 0.0 ? 1 : -1;
    if (axis == t->axis && sign == t->sign) {
        t->candidate_frames = 0;
        t->held_frames = t->held_frames < 1000000 ? t->held_frames + 1 : t->held_frames;
    } else {
        if (axis == t->candidate_axis && sign == t->candidate_sign) {
            ++t->candidate_frames;
        } else {
            t->candidate_axis = axis;
            t->candidate_sign = sign;
            t->candidate_frames = 1;
        }
        if (t->axis < 0 || t->candidate_frames >= kUpSwitchFrames) {
            t->axis = axis;
            t->sign = sign;
            t->held_frames = 1;
            t->candidate_frames = 0;
        }
    }
    const bool confident = t->held_frames >= kUpConfidentFrames && std::fabs(unit[t->axis]) >= kUpMinAlignment &&
        (unit[t->axis] >= 0.0 ? 1 : -1) == t->sign;
    for (int i = 0; i < 3; ++i) {
        out[i] = static_cast<float>(confident ? (i == t->axis ? t->sign : 0) : unit[i]);
    }
    out[3] = confident ? 1.0f : 0.0f;
}

// FRAME_PARAMS' camera fields from this frame's VP and the previous frame's (null: none, so no
// camera motion): view_proj, inv_view_proj, prev_view_proj, view and proj. False (p untouched)
// when vp is not a usable perspective view-projection.
inline bool FillCamera(const float* vp, const float* vp_prev, DsfDlss5FrameParams* p, Camera* cam)
{
    Camera c;
    if (!CameraOf(vp, &c)) {
        return false;
    }
    double rel[16] = {}, inv[16] = {}, prev[16] = {};
    CameraRelative(vp, c.position, rel);
    if (!Invert4x4(rel, inv)) {
        return false;
    }
    CameraRelative(vp_prev != nullptr ? vp_prev : vp, c.position, prev);
    for (int i = 0; i < 16; ++i) {
        if (!std::isfinite(prev[i])) {
            return false;
        }
    }
    const double view[16] = {c.right[0], c.right[1], c.right[2], 0.0, c.up[0], c.up[1], c.up[2], 0.0, c.forward[0], c.forward[1],
        c.forward[2], 0.0, 0.0, 0.0, 0.0, 1.0};
    for (int i = 0; i < 16; ++i) {
        p->view_proj[i] = static_cast<float>(rel[i]);
        p->inv_view_proj[i] = static_cast<float>(inv[i]);
        p->prev_view_proj[i] = static_cast<float>(prev[i]);
        p->view[i] = static_cast<float>(view[i]);
    }
    p->proj[0] = static_cast<float>(c.near_m);
    p->proj[1] = static_cast<float>(c.far_m);
    p->proj[2] = static_cast<float>(c.tan_half_x);
    p->proj[3] = static_cast<float>(c.tan_half_y);
    if (cam != nullptr) {
        *cam = c;
    }
    return true;
}

// ---------------------------------------------------------------------------------------
// The game's tone map pixel shader, by its constant table (the CTAB comment right after the
// version token): exact names on exact registers, and nothing else, so the 6D7CDEC9 (one LUT,
// luminance in c4) and 4FAEF2C2 (g_samAlpha) variants and any edit of the shader are left alone.
//   kToneMapVanilla (0): PS 85C8C224, the game's own (extended Reinhard, no grade).
//   kToneMapGraded (1):  PS 2F0359F4 from PostProcess_Enable, or the console's DE0D9B5F (two LUTs,
//                        grain, vignette): the same twelve inputs.

constexpr int kToneMapNone = -1;
constexpr int kToneMapVanilla = 0;
constexpr int kToneMapGraded = 1;

constexpr std::uint32_t kPs30Version = 0xFFFF0300u;
constexpr std::uint32_t kEndToken = 0x0000FFFFu;
constexpr std::size_t kMaxShaderTokens = 65536;

struct CtabEntry
{
    const char* name;
    int register_set;   // 2 float4, 3 sampler (D3DXREGISTER_SET)
    int index;
};

const CtabEntry kToneMapVanillaTable[] = {
    {"g_BloomTintColour", 2, 0},
    {"g_v4LuminanceParams", 2, 1},
    {"g_samDiffuseMap", 3, 0},
    {"g_samBloomSource", 3, 1},
    {"g_samParticles", 3, 2},
};

const CtabEntry kToneMapGradedTable[] = {
    {"g_BloomTintColour", 2, 0},
    {"g_SaturationParams", 2, 1},
    {"g_NoiseParams2", 2, 2},
    {"g_NoiseParams3", 2, 3},
    {"g_ppeEdgeVignetteParams2", 2, 4},
    {"g_v4LuminanceParams", 2, 5},
    {"g_samDiffuseMap", 3, 0},
    {"g_samBloomSource", 3, 1},
    {"g_samParticles", 3, 2},
    {"g_samColourGradingFrom", 3, 3},
    {"g_samColourGradingTo", 3, 4},
    {"g_samNoise", 3, 5},
};

inline std::uint32_t ReadU32(const std::uint8_t* p)
{
    std::uint32_t v = 0;
    std::memcpy(&v, p, sizeof(v));
    return v;
}

inline std::uint16_t ReadU16(const std::uint8_t* p)
{
    std::uint16_t v = 0;
    std::memcpy(&v, p, sizeof(v));
    return v;
}

template <std::size_t N>
bool CtabMatches(const std::uint8_t* table, std::size_t size, std::uint32_t count, std::uint32_t info_offset, const CtabEntry (&want)[N])
{
    if (count != N) {
        return false;
    }
    bool seen[N] = {};
    for (std::uint32_t i = 0; i < count; ++i) {
        if (info_offset + (i + 1) * 20u > size) {
            return false;
        }
        const std::uint8_t* entry = table + info_offset + i * 20u;
        const std::uint32_t name_offset = ReadU32(entry);
        const int register_set = ReadU16(entry + 4);
        const int index = ReadU16(entry + 6);
        if (name_offset >= size) {
            return false;
        }
        const char* name = reinterpret_cast<const char*>(table + name_offset);
        const std::size_t room = size - name_offset;
        bool found = false;
        for (std::size_t w = 0; w < N; ++w) {
            const std::size_t length = std::strlen(want[w].name);
            if (!seen[w] && length < room && std::memcmp(name, want[w].name, length + 1) == 0) {
                if (want[w].register_set != register_set || want[w].index != index) {
                    return false;
                }
                seen[w] = true;
                found = true;
                break;
            }
        }
        if (!found) {
            return false;
        }
    }
    return true;
}

// kToneMapVanilla, kToneMapGraded or kToneMapNone for a shader's bytecode.
inline int ToneMapLayout(const void* bytecode)
{
    if (bytecode == nullptr) {
        return kToneMapNone;
    }
    const auto* tokens = static_cast<const std::uint32_t*>(bytecode);
    if (tokens[0] != kPs30Version) {
        return kToneMapNone;
    }
    for (std::size_t i = 1; i < 4096 && tokens[i] != kEndToken;) {
        const std::uint32_t token = tokens[i];
        if ((token & 0xFFFFu) != 0xFFFEu) {
            return kToneMapNone;   // comments come right after the version token
        }
        const std::uint32_t length = (token >> 16) & 0x7FFFu;
        if (length >= 8 && tokens[i + 1] == 0x42415443u /* 'CTAB' */) {
            const auto* table = reinterpret_cast<const std::uint8_t*>(&tokens[i + 2]);
            const std::size_t size = (length - 1) * sizeof(std::uint32_t);
            const std::uint32_t count = ReadU32(table + 12);
            const std::uint32_t info_offset = ReadU32(table + 16);
            if (CtabMatches(table, size, count, info_offset, kToneMapVanillaTable)) {
                return kToneMapVanilla;
            }
            if (CtabMatches(table, size, count, info_offset, kToneMapGradedTable)) {
                return kToneMapGraded;
            }
            return kToneMapNone;
        }
        i += 1 + length;
    }
    return kToneMapNone;
}

// The register of a float4 constant in a ps_3_0 shader's table, -1 without it.
inline int FindFloatRegister(const void* bytecode, const char* wanted)
{
    if (bytecode == nullptr) {
        return -1;
    }
    const auto* tokens = static_cast<const std::uint32_t*>(bytecode);
    if (tokens[0] != kPs30Version) {
        return -1;
    }
    for (std::size_t i = 1; i < kMaxShaderTokens && (tokens[i] & 0xFFFFu) == 0xFFFEu;) {
        const std::uint32_t length = (tokens[i] >> 16) & 0x7FFFu;
        if (length < 8 || tokens[i + 1] != 0x42415443u /* 'CTAB' */) {
            i += 1 + length;
            continue;
        }
        const auto* table = reinterpret_cast<const std::uint8_t*>(&tokens[i + 2]);
        const std::size_t size = (length - 1) * sizeof(std::uint32_t);
        const std::uint32_t count = ReadU32(table + 12);
        const std::uint32_t info_offset = ReadU32(table + 16);
        for (std::uint32_t c = 0; c < count && c < 256 && info_offset < size && info_offset + (c + 1) * 20u <= size; ++c) {
            const std::uint8_t* entry = table + info_offset + c * 20u;
            const std::uint32_t name_offset = ReadU32(entry);
            const int index = ReadU16(entry + 6);
            if (name_offset < size && ReadU16(entry + 4) == 2 /* D3DXRS_FLOAT4 */ && index < 224 &&
                std::strncmp(reinterpret_cast<const char*>(table + name_offset), wanted, size - name_offset) == 0) {
                return index;
            }
        }
        return -1;
    }
    return -1;
}

// ---------------------------------------------------------------------------------------
// The sun. Most of the game's lit pixel shaders have its light in two shared float4 constants, each
// shader in registers of its own: s_LightDirectionalDirection, the way the light travels (world space;
// the shaders light with dot(N, -direction)), and s_LightDirectionalColour, linear.

struct SunRegisters
{
    int direction = -1;   // pixel shader float register, -1 = the shader does not have it
    int colour = -1;
};

inline SunRegisters FindSunRegisters(const void* bytecode)
{
    SunRegisters found;
    if (bytecode == nullptr) {
        return found;
    }
    const auto* tokens = static_cast<const std::uint32_t*>(bytecode);
    if (tokens[0] != kPs30Version) {
        return found;
    }
    // The comments right after the version token: the game's shaders have a debug one before the table.
    for (std::size_t i = 1; i < kMaxShaderTokens && (tokens[i] & 0xFFFFu) == 0xFFFEu;) {
        const std::uint32_t length = (tokens[i] >> 16) & 0x7FFFu;
        if (length < 8 || tokens[i + 1] != 0x42415443u /* 'CTAB' */) {
            i += 1 + length;
            continue;
        }
        const auto* table = reinterpret_cast<const std::uint8_t*>(&tokens[i + 2]);
        const std::size_t size = (length - 1) * sizeof(std::uint32_t);
        const std::uint32_t count = ReadU32(table + 12);
        const std::uint32_t info_offset = ReadU32(table + 16);
        for (std::uint32_t c = 0; c < count && c < 256 && info_offset < size && info_offset + (c + 1) * 20u <= size; ++c) {
            const std::uint8_t* entry = table + info_offset + c * 20u;
            const std::uint32_t name_offset = ReadU32(entry);
            const int index = ReadU16(entry + 6);
            if (name_offset >= size || ReadU16(entry + 4) != 2 /* D3DXRS_FLOAT4 */ || index >= 224) {
                continue;
            }
            const char* name = reinterpret_cast<const char*>(table + name_offset);
            const std::size_t room = size - name_offset;
            if (std::strncmp(name, "s_LightDirectionalDirection", room) == 0) {
                found.direction = index;
            } else if (std::strncmp(name, "s_LightDirectionalColour", room) == 0) {
                found.colour = index;
            }
        }
        return found;
    }
    return found;
}

// What the draws of one frame say about the sun. The constants are shared, so nearly all agree; a shader
// drawn with registers nobody set yet, or a light of its own, is outvoted.
constexpr int kSunReads = 8;    // per frame
constexpr int kSunAgree = 3;    // at least this many must agree

struct SunVote
{
    struct Candidate
    {
        float towards[3];   // unit, towards the sun
        float colour[3];
        int votes;
    };
    Candidate candidates[4] = {};
    int count = 0;
    int reads = 0;

    bool Full() const { return reads >= kSunReads; }

    // The registers' values at one draw.
    void Add(const float* direction, const float* colour)
    {
        ++reads;
        const double x = direction[0], y = direction[1], z = direction[2];
        const double length = std::sqrt(x * x + y * y + z * z);
        const double brightest = std::max({colour[0], colour[1], colour[2]});
        if (!std::isfinite(length) || std::fabs(length - 1.0) > 0.05 || !std::isfinite(colour[0] + colour[1] + colour[2]) || !(brightest > 1e-3) ||
            std::min({colour[0], colour[1], colour[2]}) < 0.0f) {
            return;   // not a light's direction, or no light
        }
        const float towards[3] = {static_cast<float>(-x / length), static_cast<float>(-y / length), static_cast<float>(-z / length)};
        for (int i = 0; i < count; ++i) {
            Candidate& c = candidates[i];
            if (c.towards[0] * towards[0] + c.towards[1] * towards[1] + c.towards[2] * towards[2] > 0.9999f) {
                ++c.votes;
                return;
            }
        }
        if (count < 4) {
            Candidate& c = candidates[count++];
            for (int k = 0; k < 3; ++k) {
                c.towards[k] = towards[k];
                c.colour[k] = colour[k];
            }
            c.votes = 1;
        }
    }

    // The light most draws had, or null.
    const Candidate* Winner() const
    {
        const Candidate* best = nullptr;
        for (int i = 0; i < count; ++i) {
            if (candidates[i].votes >= kSunAgree && (best == nullptr || candidates[i].votes > best->votes)) {
                best = &candidates[i];
            }
        }
        return best;
    }
};

// Whether a shader encodes sRGB itself: a def holding the sRGB threshold 0.0031308. The
// PostProcess_Enable tone map has one (it writes display-encoded values); the game's own and the
// console's write linear values. [ToneMap] OutputEncode=auto does the same as the shader it
// replaces.
inline bool EncodesSrgb(const void* bytecode)
{
    if (bytecode == nullptr) {
        return false;
    }
    const auto* tokens = static_cast<const std::uint32_t*>(bytecode);
    if ((tokens[0] & 0xFFFF0000u) != 0xFFFF0000u || (tokens[0] & 0xFFFFu) < 0x0200u) {
        return false;   // instruction lengths are in the tokens from shader model 2 on
    }
    for (std::size_t i = 1; i < kMaxShaderTokens && tokens[i] != kEndToken;) {
        const std::uint32_t token = tokens[i];
        if ((token & 0xFFFFu) == 0xFFFEu) {
            i += 1 + ((token >> 16) & 0x7FFFu);
            continue;
        }
        const std::uint32_t length = (token >> 24) & 0xFu;
        if ((token & 0xFFFFu) == 0x51u && length == 5) {   // def dst, x, y, z, w
            for (int c = 0; c < 4; ++c) {
                float value = 0.0f;
                std::memcpy(&value, &tokens[i + 2 + c], sizeof(value));
                if (std::fabs(value - 0.0031308f) < 1e-6f) {
                    return true;
                }
            }
        }
        i += 1 + length;
    }
    return false;
}

// ---------------------------------------------------------------------------------------
// [ToneMap] Curve. tonemap is the shader's TONEMAP define. The calibration factor k scales the
// exposed scene before the curve so that a mid-tone (exposed luminance 0.12) comes out as bright
// as from the game's own curve (0.110); with WhiteNormalize the curve is also scaled to reach 1.0
// at the game's white W, which takes a different k. AgX's looks: power and saturation.
struct Curve
{
    const char* name;
    int tonemap;
    float k_white;   // WhiteNormalize=1
    float k_plain;   // WhiteNormalize=0
    float agx_power;
    float agx_saturation;
};

const Curve kCurves[] = {
    {"game", 0, 1.0f, 1.0f, 1.0f, 1.0f},
    {"aces", 1, 1.396f, 1.546f, 1.0f, 1.0f},
    {"agx", 2, 0.407f, 0.715f, 1.0f, 1.0f},
    {"agx-punchy", 2, 0.933f, 1.337f, 1.35f, 1.4f},
    {"hable", 3, 0.785f, 1.272f, 1.0f, 1.0f},
    {"lottes", 4, 0.672f, 0.750f, 1.0f, 1.0f},
    {"narkowicz", 5, 0.688f, 0.760f, 1.0f, 1.0f},
};

constexpr int kCurveCount = static_cast<int>(sizeof(kCurves) / sizeof(kCurves[0]));
constexpr int kTonemapDefines = 6;   // TONEMAP 0..5

// Case-insensitive; null for an unknown name.
inline const Curve* FindCurve(const char* name)
{
    for (const Curve& curve : kCurves) {
        std::size_t i = 0;
        for (; curve.name[i] != '\0' && name[i] != '\0'; ++i) {
            const char a = curve.name[i];
            const char b = name[i] >= 'A' && name[i] <= 'Z' ? static_cast<char>(name[i] - 'A' + 'a') : name[i];
            if (a != b) {
                break;
            }
        }
        if (curve.name[i] == '\0' && name[i] == '\0') {
            return &curve;
        }
    }
    return nullptr;
}

// Lottes 2016 curve constants (c207): a, a * d, b, c for contrast a = 1.6, shoulder d = 0.977,
// hdrMax 8, mid-grey 0.18 in and 0.267 out.
inline void LottesConstants(float* out)
{
    const double a = 1.6, d = 0.977, hdr_max = 8.0, mid_in = 0.18, mid_out = 0.267;
    const double ad = a * d;
    const double denominator = (std::pow(hdr_max, ad) - std::pow(mid_in, ad)) * mid_out;
    const double b = (-std::pow(mid_in, a) + std::pow(hdr_max, a) * mid_out) / denominator;
    const double c = (std::pow(hdr_max, ad) * std::pow(mid_in, a) - std::pow(hdr_max, a) * std::pow(mid_in, ad) * mid_out) / denominator;
    out[0] = static_cast<float>(a);
    out[1] = static_cast<float>(ad);
    out[2] = static_cast<float>(b);
    out[3] = static_cast<float>(c);
}

} // namespace pfx
