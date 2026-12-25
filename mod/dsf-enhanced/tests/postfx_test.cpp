// Post-FX, tone map and sharpening (src/postfx_math.h, src/postfx_shaders.h, src/postfx.inl).
// Built and run by build.ps1:
//  - the camera FRAME_PARAMS gets from a view-projection laid out as the game's (row-major, column
//    vectors, row 3 the unit view direction): position, near, far, field of view and basis, the
//    camera-relative matrices and their inverse, kilometres from the world origin, checked against
//    the scene they were built from and against dlss5_feed.inl's own camera solve (D5CameraOf,
//    copied below);
//  - world up from the camera's up vector;
//  - the tone map recognition by constant table, on shaders compiled here with the game's names
//    and registers (no game bytecode is committed), and the sRGB detection;
//  - every tone map variant (each curve on both layouts) compiling as ps_3_0, and RCAS as ps_2_b.
#define NOMINMAX
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <d3dcommon.h>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>
#include "../src/postfx_math.h"
#include "../src/postfx_shaders.h"

using D3DCompileFn = HRESULT (WINAPI*)(const void*, SIZE_T, const char*, const void*, void*, const char*, const char*, UINT, UINT,
    ID3DBlob**, ID3DBlob**);
using D3DDisassembleFn = HRESULT (WINAPI*)(const void*, SIZE_T, UINT, const char*, ID3DBlob**);
D3DCompileFn g_compile = nullptr;
D3DDisassembleFn g_disassemble = nullptr;
int g_failures = 0;
int g_checks = 0;

#define CHECK(cond) do { ++g_checks; if (!(cond)) { std::printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #cond); ++g_failures; } } while (0)
#define CHECK_NEAR(a, b, tol) do { ++g_checks; const double a_ = (a), b_ = (b); if (!(std::fabs(a_ - b_) <= (tol))) { \
    std::printf("FAIL %s:%d: %s = %.9g, expected %.9g (tolerance %.3g)\n", __FILE__, __LINE__, #a, a_, b_, static_cast<double>(tol)); ++g_failures; } } while (0)

// ---------------------------------------------------------------------------------------
// A scene camera as the game's view-projection holds it.

struct TestCamera
{
    double position[3];
    double right[3], up[3], forward[3];
    double near_m, far_m, tan_x, tan_y;
    double off_x;   // off-centre projection: clip x gets off_x * w
};

void Normalize(double* v)
{
    const double l = std::sqrt(pfx::Dot3(v, v));
    for (int i = 0; i < 3; ++i) {
        v[i] /= l;
    }
}

void Cross(const double* a, const double* b, double* out)
{
    out[0] = a[1] * b[2] - a[2] * b[1];
    out[1] = a[2] * b[0] - a[0] * b[2];
    out[2] = a[0] * b[1] - a[1] * b[0];
}

// yaw about world up, pitch up; world_up_axis 1 (Y up) or 2 (Z up).
TestCamera MakeCamera(const double* position, double yaw, double pitch, int world_up_axis, double fov_y_degrees, double aspect, double near_m,
    double far_m, double off_x = 0.0)
{
    TestCamera c = {};
    std::memcpy(c.position, position, sizeof(c.position));
    double world_up[3] = {0, 0, 0};
    world_up[world_up_axis] = 1.0;
    // Horizontal axes: Y up -> forward in XZ; Z up -> forward in XY.
    const int h0 = 0;
    const int h1 = world_up_axis == 1 ? 2 : 1;
    c.forward[h0] = std::sin(yaw) * std::cos(pitch);
    c.forward[h1] = std::cos(yaw) * std::cos(pitch);
    c.forward[world_up_axis] = std::sin(pitch);
    Normalize(c.forward);
    // Left-handed D3D view: right = up x forward, up = forward x right.
    Cross(world_up, c.forward, c.right);
    Normalize(c.right);
    Cross(c.forward, c.right, c.up);
    Normalize(c.up);
    c.tan_y = std::tan(fov_y_degrees * 3.14159265358979323846 / 360.0);
    c.tan_x = c.tan_y * aspect;
    c.near_m = near_m;
    c.far_m = far_m;
    c.off_x = off_x;
    return c;
}

// P * V, D3D (depth 0 at near, 1 at far), row-major for column vectors: what the game uploads.
void MakeViewProj(const TestCamera& c, double* vp)
{
    const double* rows[3] = {c.right, c.up, c.forward};
    double view[16] = {};
    for (int r = 0; r < 3; ++r) {
        for (int k = 0; k < 3; ++k) {
            view[r * 4 + k] = rows[r][k];
        }
        view[r * 4 + 3] = -pfx::Dot3(rows[r], c.position);
    }
    view[15] = 1.0;
    const double a = c.far_m / (c.far_m - c.near_m);
    const double proj[16] = {1.0 / c.tan_x, 0, c.off_x, 0, 0, 1.0 / c.tan_y, 0, 0, 0, 0, a, -a * c.near_m, 0, 0, 1, 0};
    pfx::Multiply4x4(proj, view, vp);
}

void ToFloat(const double* m, float* out)
{
    for (int i = 0; i < 16; ++i) {
        out[i] = static_cast<float>(m[i]);
    }
}

void Transform(const double* m, const double* v, double* out)
{
    for (int r = 0; r < 4; ++r) {
        out[r] = m[r * 4 + 0] * v[0] + m[r * 4 + 1] * v[1] + m[r * 4 + 2] * v[2] + m[r * 4 + 3] * v[3];
    }
}

void TransformF(const float* m, const float* v, float* out)
{
    for (int r = 0; r < 4; ++r) {
        out[r] = m[r * 4 + 0] * v[0] + m[r * 4 + 1] * v[1] + m[r * 4 + 2] * v[2] + m[r * 4 + 3] * v[3];
    }
}

// dlss5_feed.inl's D5CameraOf, as it is there (the camera cut test uses it): position, unit view
// direction and the horizontal projection scale. Kept in step by hand.
bool D5CameraOf(const float* vp, double* position, double* direction, double* scale_x)
{
    const double m[12] = {vp[0], vp[1], vp[2], vp[3], vp[4], vp[5], vp[6], vp[7], vp[12], vp[13], vp[14], vp[15]};
    const double a = m[0], b = m[1], c = m[2], d = m[4], e = m[5], f = m[6], g = m[8], h = m[9], k = m[10];
    const double det = a * (e * k - f * h) - b * (d * k - f * g) + c * (d * h - e * g);
    const double length = std::sqrt(m[8] * m[8] + m[9] * m[9] + m[10] * m[10]);
    if (!std::isfinite(det) || std::fabs(det) < 1e-12 || !(length > 1e-9)) {
        return false;
    }
    const double r[9] = {(e * k - f * h) / det, (c * h - b * k) / det, (b * f - c * e) / det, (f * g - d * k) / det, (a * k - c * g) / det,
        (c * d - a * f) / det, (d * h - e * g) / det, (b * g - a * h) / det, (a * e - b * d) / det};
    const double rhs[3] = {-m[3], -m[7], -m[11]};
    for (int i = 0; i < 3; ++i) {
        position[i] = r[i * 3 + 0] * rhs[0] + r[i * 3 + 1] * rhs[1] + r[i * 3 + 2] * rhs[2];
        direction[i] = m[8 + i] / length;
    }
    *scale_x = std::sqrt(m[0] * m[0] + m[1] * m[1] + m[2] * m[2]) / length;
    return true;
}

double Distance(const double* a, const double* b)
{
    const double d[3] = {a[0] - b[0], a[1] - b[1], a[2] - b[2]};
    return std::sqrt(pfx::Dot3(d, d));
}

void TestCamera1(const char* label, const TestCamera& truth, double position_tolerance)
{
    double vp_d[16] = {};
    MakeViewProj(truth, vp_d);
    float vp[16] = {};
    ToFloat(vp_d, vp);   // the game's constants are float
    pfx::Camera cam;
    const bool ok = pfx::CameraOf(vp, &cam);
    CHECK(ok);
    if (!ok) {
        return;
    }
    const double off = Distance(cam.position, truth.position);
    std::printf("  %s: camera %.3f m off, near %.5f (%.5f), far %.1f (%.1f), tan %.6f %.6f (%.6f %.6f)\n", label, off, cam.near_m, truth.near_m,
        cam.far_m, truth.far_m, cam.tan_half_x, cam.tan_half_y, truth.tan_x, truth.tan_y);
    CHECK(off < position_tolerance);
    CHECK_NEAR(cam.near_m / truth.near_m, 1.0, 2e-3);
    CHECK_NEAR(cam.far_m / truth.far_m, 1.0, truth.far_m > 5000.0 ? 0.05 : 1e-3);   // A - 1 is near float's resolution
    CHECK_NEAR(cam.tan_half_x / truth.tan_x, 1.0, 1e-5);
    CHECK_NEAR(cam.tan_half_y / truth.tan_y, 1.0, 1e-5);
    CHECK_NEAR(pfx::Dot3(cam.right, truth.right), 1.0, 1e-6);
    CHECK_NEAR(pfx::Dot3(cam.up, truth.up), 1.0, 1e-6);
    CHECK_NEAR(pfx::Dot3(cam.forward, truth.forward), 1.0, 1e-6);
    // The same position as dlss5_feed.inl's solve, which the camera cut test and the logs use.
    double feed_position[3] = {}, feed_direction[3] = {}, feed_scale = 0.0;
    CHECK(D5CameraOf(vp, feed_position, feed_direction, &feed_scale));
    CHECK(Distance(feed_position, cam.position) < 1e-6);
    CHECK_NEAR(pfx::Dot3(feed_direction, cam.forward), 1.0, 1e-12);
    if (truth.off_x == 0.0) {
        CHECK_NEAR(feed_scale * cam.tan_half_x, 1.0, 1e-6);
    }
}

void TestCameraDerivation()
{
    std::printf("camera derivation\n");
    const double near_origin[3] = {12.0, 3.0, -7.5};
    const double far_away[3] = {4123.25, 37.5, -2560.75};   // kilometres out, like San Francisco's far side
    const double z_up[3] = {-3512.5, 2870.0, 61.25};
    TestCamera1("origin, Y up", MakeCamera(near_origin, 0.3, -0.05, 1, 40.0, 16.0 / 9.0, 0.15, 18750.0), 1e-3);
    TestCamera1("4.8 km out, Y up, 21:9", MakeCamera(far_away, 2.1, 0.12, 1, 38.0, 43.0 / 18.0, 0.15, 18750.0), 0.02);
    TestCamera1("4.5 km out, Z up", MakeCamera(z_up, -1.2, -0.3, 2, 55.0, 16.0 / 10.0, 0.5, 4000.0), 0.02);
    TestCamera1("off-centre projection", MakeCamera(far_away, 0.7, 0.0, 1, 40.0, 16.0 / 9.0, 0.15, 2000.0, 0.03), 0.02);

    // The research's cockpit matrix (research/dlss5-renderer.md): x scale 1.333, y scale 2.370,
    // row 2 = 1.000008 * row 3 - 0.15: near 0.15 m, far about 19 km.
    {
        const float vp[16] = {1.333f, 0, 0, 0, 0, 2.370f, 0, 0, 0, 0, 1.000008f, -0.15f, 0, 0, 1.0f, 0};
        pfx::Camera cam;
        CHECK(pfx::CameraOf(vp, &cam));
        std::printf("  research cockpit matrix: near %.4f m far %.0f m fov %.1f x %.1f degrees\n", cam.near_m, cam.far_m,
            2.0 * std::atan(cam.tan_half_x) * 57.29577951308232, 2.0 * std::atan(cam.tan_half_y) * 57.29577951308232);
        CHECK_NEAR(cam.near_m, 0.15, 1e-4);
        CHECK(cam.far_m > 15000.0 && cam.far_m < 23000.0);
        CHECK_NEAR(2.0 * std::atan(cam.tan_half_x) * 57.29577951308232, 73.75, 0.1);
    }
    // Not a camera: rejected.
    {
        const float flat[16] = {1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};   // orthographic: row 3 has no direction
        pfx::Camera cam;
        CHECK(!pfx::CameraOf(flat, &cam));
        const float reversed[16] = {1, 0, 0, 0, 0, 1, 0, 0, 0, 0, -0.0001f, 0.15f, 0, 0, 1, 0};   // reversed depth
        CHECK(!pfx::CameraOf(reversed, &cam));
    }
}

void TestFrameParams()
{
    std::printf("FRAME_PARAMS matrices\n");
    const double position[3] = {4123.25, 37.5, -2560.75};
    const TestCamera now = MakeCamera(position, 2.1, 0.05, 1, 40.0, 43.0 / 18.0, 0.15, 18750.0);
    const double moved[3] = {position[0] - 0.9, position[1] + 0.02, position[2] + 0.4};   // last frame: 1 m back, a little turned
    const TestCamera before = MakeCamera(moved, 2.08, 0.05, 1, 40.0, 43.0 / 18.0, 0.15, 18750.0);
    double vp_d[16] = {}, prev_d[16] = {};
    MakeViewProj(now, vp_d);
    MakeViewProj(before, prev_d);
    float vp[16] = {}, prev[16] = {};
    ToFloat(vp_d, vp);
    ToFloat(prev_d, prev);
    DsfDlss5FrameParams p = {};
    pfx::Camera cam;
    CHECK(pfx::FillCamera(vp, prev, &p, &cam));

    // In double: the camera-relative matrix and its inverse multiply to the identity.
    double rel[16] = {}, inv[16] = {}, product[16] = {};
    pfx::CameraRelative(vp, cam.position, rel);
    CHECK(pfx::Invert4x4(rel, inv));
    pfx::Multiply4x4(rel, inv, product);
    double worst = 0.0;
    for (int i = 0; i < 16; ++i) {
        worst = std::max(worst, std::fabs(product[i] - (i % 5 == 0 ? 1.0 : 0.0)));
    }
    std::printf("  rel * inverse(rel) off the identity by %.3g (double)\n", worst);
    CHECK(worst < 1e-9);
    // Its translation column: rows 0, 1 and 3 vanish at the camera, row 2 is the depth's B.
    CHECK(std::fabs(rel[3]) < 1e-6 && std::fabs(rel[7]) < 1e-6 && std::fabs(rel[15]) < 1e-6);
    CHECK_NEAR(rel[11], -0.15 * 18750.0 / (18750.0 - 0.15), 2e-3);
    // The float matrices FRAME_PARAMS carries: still the identity to float precision.
    double rel_f[16] = {}, inv_f[16] = {};
    for (int i = 0; i < 16; ++i) {
        rel_f[i] = p.view_proj[i];
        inv_f[i] = p.inv_view_proj[i];
    }
    pfx::Multiply4x4(rel_f, inv_f, product);
    worst = 0.0;
    for (int i = 0; i < 16; ++i) {
        worst = std::max(worst, std::fabs(product[i] - (i % 5 == 0 ? 1.0 : 0.0)));
    }
    std::printf("  view_proj * inv_view_proj off the identity by %.3g (float)\n", worst);
    CHECK(worst < 1e-4);

    // The game's matrix is the float one; its camera is the one that matrix holds (a few
    // millimetres from the double scene's, 4.8 km out). Points of the scene, 0.5 to 60 m out: the
    // same clip position from that matrix on the world position (in double) as from the
    // camera-relative one on world - camera; unprojected from their pixel and depth in float
    // through inv_view_proj, they come back within millimetres.
    double vp_game[16] = {}, prev_game[16] = {};
    for (int i = 0; i < 16; ++i) {
        vp_game[i] = vp[i];
        prev_game[i] = prev[i];
    }
    double prev_rel_d[16] = {};
    pfx::CameraRelative(prev, cam.position, prev_rel_d);
    const double offsets[6][3] = {{0.3, -0.2, 0.5}, {2.0, 0.5, 3.0}, {-5.0, -1.4, 12.0}, {9.0, 4.0, 30.0}, {-20.0, -1.5, 55.0}, {1.0, 0.0, 1.0}};
    double worst_clip = 0.0, worst_back = 0.0, worst_world_f = 0.0, worst_prev = 0.0;
    for (const auto& o : offsets) {
        double world[4] = {position[0], position[1], position[2], 1.0};
        for (int i = 0; i < 3; ++i) {
            world[i] += o[0] * now.right[i] + o[1] * now.up[i] + o[2] * now.forward[i];
        }
        double clip[4] = {}, clip_rel[4] = {};
        Transform(vp_game, world, clip);
        const double relative[4] = {world[0] - cam.position[0], world[1] - cam.position[1], world[2] - cam.position[2], 1.0};
        Transform(rel, relative, clip_rel);
        for (int i = 0; i < 4; ++i) {
            worst_clip = std::max(worst_clip, std::fabs(clip[i] - clip_rel[i]) / std::max(1.0, std::fabs(clip[3])));
        }
        // The previous frame's matrix on this frame's camera-relative position: in double, and as
        // the float prev_view_proj FRAME_PARAMS carries.
        double prev_clip[4] = {}, prev_clip_rel[4] = {}, prev_clip_f[4] = {};
        double prev_rel_f[16] = {};
        for (int i = 0; i < 16; ++i) {
            prev_rel_f[i] = p.prev_view_proj[i];
        }
        Transform(prev_game, world, prev_clip);
        Transform(prev_rel_d, relative, prev_clip_rel);
        Transform(prev_rel_f, relative, prev_clip_f);
        for (int i = 0; i < 4; ++i) {
            worst_clip = std::max(worst_clip, std::fabs(prev_clip[i] - prev_clip_rel[i]) / std::max(1.0, std::fabs(prev_clip[3])));
        }
        for (int i = 0; i < 2; ++i) {
            worst_prev = std::max(worst_prev, std::fabs(prev_clip[i] / prev_clip[3] - prev_clip_f[i] / prev_clip_f[3]));
        }
        // The pixel and depth the GPU would have, in float, back to a position.
        const float ndc[4] = {static_cast<float>(clip[0] / clip[3]), static_cast<float>(clip[1] / clip[3]), static_cast<float>(clip[2] / clip[3]), 1.0f};
        float back[4] = {};
        TransformF(p.inv_view_proj, ndc, back);
        const double back_d[3] = {back[0] / back[3], back[1] / back[3], back[2] / back[3]};
        worst_back = std::max(worst_back, Distance(back_d, relative));
        // The same without camera-relative positions: the world matrix inverted in float.
        double inv_world[16] = {};
        double vp_back[16] = {};
        for (int i = 0; i < 16; ++i) {
            vp_back[i] = vp[i];
        }
        if (pfx::Invert4x4(vp_back, inv_world)) {
            float inv_world_f[16] = {};
            ToFloat(inv_world, inv_world_f);
            float wb[4] = {};
            TransformF(inv_world_f, ndc, wb);
            const double wb_d[3] = {wb[0] / wb[3], wb[1] / wb[3], wb[2] / wb[3]};
            worst_world_f = std::max(worst_world_f, Distance(wb_d, world));
        }
    }
    std::printf("  clip from world vs camera-relative (double): %.3g; previous frame in float %.3g (NDC); unprojected through inv_view_proj (float): %.4f m "
                "off, through the world matrix in float: %.2f m off\n",
        worst_clip, worst_prev, worst_back, worst_world_f);
    CHECK(worst_clip < 1e-9);
    CHECK(worst_prev < 1e-5);
    CHECK(worst_back < 0.01);
    // view: rows right, up, forward; no translation.
    CHECK_NEAR(p.view[0] * now.right[0] + p.view[1] * now.right[1] + p.view[2] * now.right[2], 1.0, 1e-6);
    CHECK_NEAR(p.view[4] * now.up[0] + p.view[5] * now.up[1] + p.view[6] * now.up[2], 1.0, 1e-6);
    CHECK_NEAR(p.view[8] * now.forward[0] + p.view[9] * now.forward[1] + p.view[10] * now.forward[2], 1.0, 1e-6);
    CHECK(p.view[3] == 0.0f && p.view[7] == 0.0f && p.view[11] == 0.0f && p.view[15] == 1.0f);
    CHECK_NEAR(p.proj[0], 0.15, 1.5e-3);   // a float VP 4.8 km out holds near to about 0.3 %
    CHECK_NEAR(p.proj[2], now.tan_x, 1e-5);
    CHECK_NEAR(p.proj[3], now.tan_y, 1e-5);
    // No previous frame: no camera motion.
    DsfDlss5FrameParams still = {};
    CHECK(pfx::FillCamera(vp, nullptr, &still, nullptr));
    CHECK(std::memcmp(still.prev_view_proj, still.view_proj, sizeof(still.view_proj)) == 0);
}

void TestWorldUp()
{
    std::printf("world up\n");
    pfx::UpTracker t;
    float out[4] = {};
    // A chase camera pitched 8 degrees down, swaying: +Y.
    for (int i = 0; i < 40; ++i) {
        const double sway = 0.05 * std::sin(i * 0.7);
        double up[3] = {sway, std::cos(0.14), std::sin(0.14)};
        Normalize(up);
        pfx::TrackUp(&t, up, out);
        if (i == 3) {
            CHECK(out[3] == 0.0f);   // not yet confident
        }
    }
    CHECK(out[0] == 0.0f && out[1] == 1.0f && out[2] == 0.0f && out[3] == 1.0f);
    // A few frames of a rolled camera (a crash) do not move it, only make it uncertain.
    for (int i = 0; i < 5; ++i) {
        const double rolled[3] = {0.95, 0.31, 0.0};
        pfx::TrackUp(&t, rolled, out);
    }
    CHECK(t.axis == 1 && t.sign == 1);
    // A world with -Z up takes over after it has held for a while.
    for (int i = 0; i < 80; ++i) {
        const double down_z[3] = {0.02, 0.1, -0.99};
        pfx::TrackUp(&t, down_z, out);
    }
    CHECK(out[0] == 0.0f && out[1] == 0.0f && out[2] == -1.0f && out[3] == 1.0f);
}

// ---------------------------------------------------------------------------------------
// Tone map recognition. The shaders below declare what the game's do (names, registers) and use
// all of it; their math only has to keep every input alive.

std::vector<std::uint32_t> Compile(const char* source, const char* target, const char* layout = nullptr, const char* tonemap = nullptr)
{
    ID3DBlob* code = nullptr;
    ID3DBlob* errors = nullptr;
    std::vector<std::uint32_t> out;
    const D3D_SHADER_MACRO defines[] = {{"DSF_LAYOUT", layout}, {"TONEMAP", tonemap}, {nullptr, nullptr}};
    if (SUCCEEDED(g_compile(source, std::strlen(source), "test", layout != nullptr ? defines : nullptr, nullptr, "main", target, 0, 0, &code,
            &errors)) && code != nullptr) {
        const auto* words = static_cast<const std::uint32_t*>(code->GetBufferPointer());
        out.assign(words, words + code->GetBufferSize() / 4);
    } else if (errors != nullptr) {
        std::printf("compile %s: %s\n", target, static_cast<const char*>(errors->GetBufferPointer()));
    }
    if (code != nullptr) {
        code->Release();
    }
    if (errors != nullptr) {
        errors->Release();
    }
    return out;
}

const char kGameLayout0[] = R"(
sampler2D g_samDiffuseMap : register(s0);
sampler2D g_samBloomSource : register(s1);
sampler2D g_samParticles : register(s2);
float4 g_BloomTintColour : register(c0);
float4 LUM : register(LUM_REGISTER);
#ifdef EXTRA
float4 g_Extra : register(c3);
#endif
float4 main(float4 uv : TEXCOORD0, float4 lum : TEXCOORD1) : COLOR0
{
    float3 c = tex2D(g_samDiffuseMap, uv.xy).rgb;
    float4 p = tex2D(g_samParticles, uv.xy);
    float4 b = tex2D(g_samBloomSource, uv.xy);
    c = c * p.a + p.rgb + b.rgb * b.a * g_BloomTintColour.rgb;
    float s = dot(c, float3(0.2125, 0.7154, 0.0721)) * lum.w + LUM.z;
#ifdef EXTRA
    s += g_Extra.x;
#endif
    return float4(c * ((s * LUM.y + LUM.w) * lum.w / s), 1);
}
)";

const char kGameLayout1[] = R"(
sampler2D g_samDiffuseMap : register(s0);
sampler2D g_samBloomSource : register(s1);
sampler2D g_samParticles : register(s2);
sampler3D g_samColourGradingFrom : register(s3);
sampler3D g_samColourGradingTo : register(s4);
sampler2D g_samNoise : register(s5);
float4 g_BloomTintColour : register(c0);
float4 g_SaturationParams : register(c1);
float4 g_NoiseParams2 : register(c2);
float4 g_NoiseParams3 : register(c3);
float4 g_ppeEdgeVignetteParams2 : register(c4);
float4 g_v4LuminanceParams : register(c5);
float4 main(float4 uv : TEXCOORD0, float4 lum : TEXCOORD1, float4 v0 : TEXCOORD2, float4 v1 : TEXCOORD3) : COLOR0
{
    float3 c = tex2D(g_samDiffuseMap, uv.xy).rgb;
    float4 p = tex2D(g_samParticles, uv.xy);
    float4 b = tex2D(g_samBloomSource, uv.xy);
    c = c * p.a + p.rgb + b.rgb * b.a * g_BloomTintColour.rgb;
    float s = dot(c, float3(0.2125, 0.7154, 0.0721)) * lum.w + g_v4LuminanceParams.z;
    c *= (s * g_v4LuminanceParams.y + g_v4LuminanceParams.w) * lum.w / s;
    float3 uvw = c * 0.9375 + 0.03125;
    float3 g = lerp(tex3D(g_samColourGradingFrom, uvw).rgb, tex3D(g_samColourGradingTo, uvw).rgb, g_SaturationParams.x);
    float2 n = tex2D(g_samNoise, uv.zw).xy * 2 - 1;
    g *= (n.xxy / dot(float4(g, 1), g_NoiseParams3)) * g_NoiseParams2.x + g_NoiseParams2.z;
    float2 q = saturate(v0.zw) * v1.xy + v1.zw;
    g *= saturate(g_ppeEdgeVignetteParams2.y - dot(q, q) * g_ppeEdgeVignetteParams2.x);
#ifdef ENCODE
    float3 hi = pow(g, 1.0 / 2.4) * 1.055 - 0.055;
    g = (g <= 0.0031308) ? g * 12.92 : hi;
#endif
    return float4(g, 1);
}
)";

std::string WithDefines(const char* source, const std::string& defines)
{
    return defines + source;
}

void TestToneMapRecognition()
{
    std::printf("tone map recognition\n");
    const std::vector<std::uint32_t> vanilla = Compile(WithDefines(kGameLayout0, "#define LUM_REGISTER c1\n#define LUM g_v4LuminanceParams\n").c_str(), "ps_3_0");
    CHECK(!vanilla.empty());
    CHECK(pfx::ToneMapLayout(vanilla.data()) == pfx::kToneMapVanilla);
    CHECK(!pfx::EncodesSrgb(vanilla.data()));
    const std::vector<std::uint32_t> graded = Compile(kGameLayout1, "ps_3_0");
    CHECK(pfx::ToneMapLayout(graded.data()) == pfx::kToneMapGraded);
    CHECK(pfx::FindFloatRegister(graded.data(), "g_NoiseParams2") == 2);
    CHECK(pfx::FindFloatRegister(graded.data(), "g_NoiseParams") == -1);
    CHECK(pfx::FindFloatRegister(graded.data(), "g_samNoise") == -1);   // a sampler
    CHECK(pfx::FindFloatRegister(vanilla.data(), "g_NoiseParams2") == -1);
    CHECK(pfx::FindFloatRegister(nullptr, "g_NoiseParams2") == -1);
    CHECK(!pfx::EncodesSrgb(graded.data()));
    const std::vector<std::uint32_t> encoded = Compile(WithDefines(kGameLayout1, "#define ENCODE\n").c_str(), "ps_3_0");
    CHECK(pfx::ToneMapLayout(encoded.data()) == pfx::kToneMapGraded);
    CHECK(pfx::EncodesSrgb(encoded.data()));
    // The near misses the game also has (6D7CDEC9: luminance on c4) and edits: left alone.
    const std::vector<std::uint32_t> moved = Compile(WithDefines(kGameLayout0, "#define LUM_REGISTER c4\n#define LUM g_v4LuminanceParams\n").c_str(), "ps_3_0");
    CHECK(!moved.empty() && pfx::ToneMapLayout(moved.data()) == pfx::kToneMapNone);
    const std::vector<std::uint32_t> extra =
        Compile(WithDefines(kGameLayout0, "#define LUM_REGISTER c1\n#define LUM g_v4LuminanceParams\n#define EXTRA\n").c_str(), "ps_3_0");
    CHECK(!extra.empty() && pfx::ToneMapLayout(extra.data()) == pfx::kToneMapNone);
    const std::vector<std::uint32_t> renamed = Compile(WithDefines(kGameLayout0, "#define LUM_REGISTER c1\n#define LUM g_v4LuminanceParamsX\n").c_str(), "ps_3_0");
    CHECK(!renamed.empty() && pfx::ToneMapLayout(renamed.data()) == pfx::kToneMapNone);
    // Not ps_3_0: left alone.
    std::vector<std::uint32_t> other_version = vanilla;
    other_version[0] = 0xFFFF0200u;
    CHECK(pfx::ToneMapLayout(other_version.data()) == pfx::kToneMapNone);
    CHECK(pfx::ToneMapLayout(nullptr) == pfx::kToneMapNone);
    // Our own replacements are never taken for the game's (they have c200-c208 as well).
    for (int layout = 0; layout < 2; ++layout) {
        const std::string l = std::to_string(layout);
        const std::vector<std::uint32_t> ours = Compile(pfx::kToneMapShaderSource, "ps_3_0", l.c_str(), "1");
        CHECK(!ours.empty() && pfx::ToneMapLayout(ours.data()) == pfx::kToneMapNone);
    }
}

// Instruction slots from the disassembly ("// approximately N instruction slots used").
int SlotsUsed(const std::vector<std::uint32_t>& code)
{
    ID3DBlob* blob = nullptr;
    if (g_disassemble == nullptr || FAILED(g_disassemble(code.data(), code.size() * 4, 0, nullptr, &blob)) || blob == nullptr) {
        return -1;
    }
    const std::string text(static_cast<const char*>(blob->GetBufferPointer()), blob->GetBufferSize());
    blob->Release();
    const size_t at = text.find("approximately ");
    return at == std::string::npos ? -1 : std::atoi(text.c_str() + at + 14);
}

void TestShadersCompile()
{
    std::printf("shaders\n");
    // Every curve, both layouts, as the plugin compiles them (DSF_LAYOUT, TONEMAP from kCurves).
    for (const pfx::Curve& curve : pfx::kCurves) {
        for (int layout = 0; layout < 2; ++layout) {
            const std::string l = std::to_string(layout);
            const std::string t = std::to_string(curve.tonemap);
            const std::vector<std::uint32_t> code = Compile(pfx::kToneMapShaderSource, "ps_3_0", l.c_str(), t.c_str());
            const int slots = code.empty() ? -1 : SlotsUsed(code);
            std::printf("  tone map %-10s layout %d: %s, %d instruction slots\n", curve.name, layout, code.empty() ? "FAILED" : "ps_3_0", slots);
            CHECK(!code.empty());
            CHECK(code.empty() || code[0] == pfx::kPs30Version);
        }
    }
    CHECK(pfx::FindCurve("ACES") == pfx::FindCurve("aces") && pfx::FindCurve("aces") != nullptr);
    CHECK(pfx::FindCurve("agx-punchy") != nullptr && pfx::FindCurve("agx-punchy")->agx_power > 1.0f);
    CHECK(pfx::FindCurve("filmic") == nullptr && pfx::FindCurve("") == nullptr && pfx::FindCurve("ace") == nullptr);
    CHECK(pfx::FindCurve("game")->tonemap == 0 && pfx::FindCurve("game")->k_white == 1.0f);
    float lottes[4] = {};
    pfx::LottesConstants(lottes);
    CHECK_NEAR(lottes[1], 1.5632, 1e-4);
    CHECK_NEAR(lottes[2], 1.07304, 2e-4);
    CHECK_NEAR(lottes[3], 0.16742, 2e-4);
    // RCAS: ps_2_b, drawn by a quad without a vertex shader.
    const std::vector<std::uint32_t> rcas = Compile(pfx::kRcasShaderSource, "ps_2_b");
    std::printf("  RCAS: %s, %d instruction slots\n", rcas.empty() ? "FAILED" : "ps_2_b", rcas.empty() ? -1 : SlotsUsed(rcas));
    CHECK(!rcas.empty());
}

// The sun from the game's lit pixel shaders.
const char kLitShader[] = R"(
float4 s_LightDirectionalColour : register(c4);
float4 s_LightDirectionalDirection : register(c6);
float4 g_Other : register(c1);
float4 main(float3 n : TEXCOORD0) : COLOR0
{
    return max(dot(normalize(n), -s_LightDirectionalDirection.xyz), 0) * s_LightDirectionalColour + g_Other;
}
)";

void TestSun()
{
    std::printf("the sun\n");
    std::vector<std::uint32_t> lit = Compile(kLitShader, "ps_3_0");
    CHECK(!lit.empty());
    if (!lit.empty()) {
        const pfx::SunRegisters r = pfx::FindSunRegisters(lit.data());
        CHECK(r.direction == 6 && r.colour == 4);
        // The game's shaders have a long debug comment before the constant table.
        std::vector<std::uint32_t> debug = {lit[0], (6000u << 16) | 0xFFFEu};
        debug.resize(2 + 6000, 0x47554244u);
        debug.insert(debug.end(), lit.begin() + 1, lit.end());
        const pfx::SunRegisters after = pfx::FindSunRegisters(debug.data());
        CHECK(after.direction == 6 && after.colour == 4);
    }
    const std::vector<std::uint32_t> other = Compile(kGameLayout1, "ps_3_0");
    CHECK(!other.empty() && pfx::FindSunRegisters(other.data()).direction < 0);
    CHECK(pfx::FindSunRegisters(nullptr).direction < 0);

    const float down[4] = {0.6f, -0.8f, 0.0f, 0.0f};
    const float other_way[4] = {0.0f, -1.0f, 0.0f, 0.0f};
    const float warm[4] = {3.0f, 2.5f, 1.8f, 1.0f};
    const float zero[4] = {};
    const float nan[4] = {std::nanf(""), 0.0f, 1.0f, 0.0f};
    pfx::SunVote vote;
    CHECK(vote.Winner() == nullptr);
    vote.Add(other_way, warm);
    vote.Add(down, warm);
    vote.Add(down, warm);
    CHECK(vote.Winner() == nullptr);   // two are not enough
    vote.Add(zero, warm);              // registers nobody set
    vote.Add(nan, warm);
    vote.Add(down, zero);              // no light
    vote.Add(down, warm);
    CHECK(!vote.Full());
    vote.Add(other_way, warm);
    CHECK(vote.Full());
    const pfx::SunVote::Candidate* sun = vote.Winner();
    CHECK(sun != nullptr);
    if (sun != nullptr) {
        // Towards the sun: against the light's way.
        CHECK_NEAR(sun->towards[0], -0.6, 1e-6);
        CHECK_NEAR(sun->towards[1], 0.8, 1e-6);
        CHECK_NEAR(sun->colour[0], 3.0, 1e-6);
        CHECK(sun->votes == 3);
    }
}

// postfx_test --sun-shaders <file>...: pixel shaders taken from the game, each must have the sun.
int SunShaders(int count, char** files)
{
    int found = 0;
    for (int i = 0; i < count; ++i) {
        std::FILE* file = std::fopen(files[i], "rb");
        std::vector<std::uint32_t> code(1 << 17, 0xFFFFu);
        if (file != nullptr) {
            const std::size_t read = std::fread(code.data(), 4, code.size() - 1, file);
            std::fclose(file);
            const pfx::SunRegisters r = pfx::FindSunRegisters(code.data());
            found += read != 0 && r.direction >= 0 && r.colour >= 0;
        }
    }
    std::printf("the sun's registers found in %d of %d shaders\n", found, count);
    return found == count ? 0 : 1;
}

int main(int argc, char** argv)
{
    if (argc > 2 && std::strcmp(argv[1], "--sun-shaders") == 0) {
        return SunShaders(argc - 2, argv + 2);
    }
    HMODULE compiler = LoadLibraryA("d3dcompiler_47.dll");
    g_compile = compiler != nullptr ? reinterpret_cast<D3DCompileFn>(GetProcAddress(compiler, "D3DCompile")) : nullptr;
    g_disassemble = compiler != nullptr ? reinterpret_cast<D3DDisassembleFn>(GetProcAddress(compiler, "D3DDisassemble")) : nullptr;
    TestCameraDerivation();
    TestFrameParams();
    TestWorldUp();
    if (g_compile == nullptr) {
        std::printf("FAIL: d3dcompiler_47.dll not found\n");
        ++g_failures;
    } else {
        TestToneMapRecognition();
        TestSun();
        TestShadersCompile();
    }
    if (g_failures != 0) {
        std::printf("postfx_test: %d of %d checks failed\n", g_failures, g_checks);
        return 1;
    }
    std::printf("postfx_test: ok (%d checks)\n", g_checks);
    return 0;
}
