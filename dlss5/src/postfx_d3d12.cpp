// SPDX-License-Identifier: MIT

#include "postfx_d3d12.h"

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdio>
#include <cstring>

#include "d3d12_util.h"
#include "log.h"

// Compute shader bytecode, compiled by build.ps1 (dxc, cs_6_6) into build/x64/shaders.
#include "AoFilterCS.h"
#include "AoTemporalCS.h"
#include "CompositeCS.h"
#include "ContactFilterCS.h"
#include "ContactTraceCS.h"
#include "DownsampleCS.h"
#include "GiBlurCS.h"
#include "GiFilterCS.h"
#include "GiTemporalCS.h"
#include "GiTraceCS.h"
#include "GtaoCS.h"
#include "PrepassCS.h"
#include "ShaftsBlurCS.h"
#include "ShaftsMaskCS.h"
#include "SsrFilterCS.h"
#include "SsrTemporalCS.h"
#include "SsrTraceCS.h"

using Microsoft::WRL::ComPtr;

namespace dsf_dlss5 {

namespace {

// The effects this build runs.
constexpr uint32_t kSunEffects = DSF_DLSS5_FX_SHAFTS | DSF_DLSS5_FX_CONTACT;
constexpr uint32_t kImplementedEffects = DSF_DLSS5_FX_AO | DSF_DLSS5_FX_GI | DSF_DLSS5_FX_SSR | kSunEffects;

static_assert(PFX_FX_AO == DSF_DLSS5_FX_AO && PFX_FX_GI == DSF_DLSS5_FX_GI && PFX_FX_SSR == DSF_DLSS5_FX_SSR &&
                  PFX_FX_SHAFTS == DSF_DLSS5_FX_SHAFTS && PFX_FX_CONTACT == DSF_DLSS5_FX_CONTACT,
              "postfx_shared.h mirrors the protocol's effect bits");
static_assert(PFX_DEBUG_AO == DSF_DLSS5_DEBUG_AO && PFX_DEBUG_GI == DSF_DLSS5_DEBUG_GI && PFX_DEBUG_SSR == DSF_DLSS5_DEBUG_SSR &&
                  PFX_DEBUG_NORMALS == DSF_DLSS5_DEBUG_NORMALS && PFX_DEBUG_DEPTH == DSF_DLSS5_DEBUG_DEPTH &&
                  PFX_DEBUG_SHAFTS == DSF_DLSS5_DEBUG_SHAFTS && PFX_DEBUG_CONTACT == DSF_DLSS5_DEBUG_CONTACT,
              "postfx_shared.h mirrors the protocol's debug views");

// AO tuning that FRAME_PARAMS does not carry. Checked against ray-traced AO by
// "dsf-dlss5-offscreen --postfx".
// ao.x is taken as it is (0 = AO computed but not applied, for the debug view); the radius and the
// history weight have no useful 0, so 0 means the default.
constexpr float kDefaultAoRadius = 1.5f;      // metres
constexpr float kDefaultReliefSize = 0.04f;  // m: grout, brick courses, window frames
constexpr float kDefaultHistoryWeight = 0.9f;
constexpr float kMaxHistoryWeight = 0.98f;
constexpr float kFalloffWidth = 0.4f;         // of the radius, centred on it
constexpr float kThicknessBlend = 0.15f;      // see postfx_gtao.hlsl
constexpr float kMaxRadiusFraction = 0.25f;   // of the height, in pixels
constexpr float kMinRadiusPx = 2.0f;          // AO fades out below this screen radius
constexpr float kMaxHistoryFrames = 32.0f;
constexpr float kHistoryDepthTolerance = 0.05f;  // relative
constexpr float kFilterPlaneTolerance = 0.02f;   // relative to the view depth

// SSR tuning. FRAME_PARAMS carry one number for the material, the wetness; F0, the Fresnel term at
// grazing angles and the width of the reflection follow from it (dry asphalt .. standing water).
constexpr float kDefaultSsrDistance = 60.0f;  // metres
constexpr float kDefaultSsrMinUp = 0.9f;
constexpr float kSsrF0[2] = {0.02f, 0.2f};
constexpr float kSsrF90[2] = {0.12f, 0.9f};
constexpr float kSsrLobe[2] = {0.16f, 0.015f};  // slope of the normal's tilt
constexpr float kSsrFadeStart = 60.0f;          // view depth in metres: the reflecting surface fades out ...
constexpr float kSsrFadeEnd = 160.0f;           // ... and is left to the haze from here

// GI tuning. The fade is as for SSR: far surfaces are mostly haze, and light added there would cut through it.
constexpr float kDefaultGiRayLength = 6.0f;  // metres
constexpr float kGiFadeStart = 50.0f;        // view depth in metres
constexpr float kGiFadeEnd = 120.0f;
constexpr float kGiMaxRelativeLuma = 6.0f;   // of the local average
constexpr float kGiBlurRadius = 0.35f;       // metres

// Sun shafts. They fade out as the sun leaves the screen (no sky around it, no source) and with a sun at
// the horizon or below it.
constexpr float kDefaultShaftsHaze = 150.0f;     // metres
constexpr float kShaftsLobe = 29.3f;             // 1 / (1 - cos 15 degrees)
constexpr float kShaftsMaxRelativeLuma = 1.0f;   // of the local average
constexpr float kShaftsReach = 1.0f;             // of the height: this far from the sun the shafts are gone
constexpr float kShaftsOffScreen = 0.35f;        // of the screen: this far outside it the shafts are gone

// Contact shadows.
constexpr float kDefaultContactLength = 0.8f;     // metres
constexpr float kDefaultContactThickness = 0.4f;  // metres
constexpr float kContactFadeStart = 40.0f;        // view depth in metres
constexpr float kContactFadeEnd = 90.0f;
constexpr float kContactMaxFraction = 0.1f;       // of the height: the longest ray in pixels

struct ShaderBytes {
  const unsigned char* data;
  size_t size;
  const char* name;
};
// In Pass order.
const ShaderBytes kShaders[] = {
    {g_PrepassCS, sizeof(g_PrepassCS), "PrepassCS"},          {g_DownsampleCS, sizeof(g_DownsampleCS), "DownsampleCS"},
    {g_GtaoCS, sizeof(g_GtaoCS), "GtaoCS"},                   {g_AoTemporalCS, sizeof(g_AoTemporalCS), "AoTemporalCS"},
    {g_AoFilterCS, sizeof(g_AoFilterCS), "AoFilterCS"},       {g_GiTraceCS, sizeof(g_GiTraceCS), "GiTraceCS"},
    {g_GiTemporalCS, sizeof(g_GiTemporalCS), "GiTemporalCS"}, {g_GiBlurCS, sizeof(g_GiBlurCS), "GiBlurCS"},
    {g_GiFilterCS, sizeof(g_GiFilterCS), "GiFilterCS"},       {g_SsrTraceCS, sizeof(g_SsrTraceCS), "SsrTraceCS"},
    {g_SsrTemporalCS, sizeof(g_SsrTemporalCS), "SsrTemporalCS"}, {g_SsrFilterCS, sizeof(g_SsrFilterCS), "SsrFilterCS"},
    {g_ShaftsMaskCS, sizeof(g_ShaftsMaskCS), "ShaftsMaskCS"}, {g_ShaftsBlurCS, sizeof(g_ShaftsBlurCS), "ShaftsBlurCS"},
    {g_ContactTraceCS, sizeof(g_ContactTraceCS), "ContactTraceCS"}, {g_ContactFilterCS, sizeof(g_ContactFilterCS), "ContactFilterCS"},
    {g_CompositeCS, sizeof(g_CompositeCS), "CompositeCS"},
};

struct TextureSpec {
  DXGI_FORMAT format;
  uint32_t divisor;  // of the full size, rounded up
  const char* name;
};
// In PostFxTexture order.
const TextureSpec kTextureSpecs[] = {
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "normalDepth"}, {DXGI_FORMAT_R16G16_FLOAT, 1, "aoRaw"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "aoHistory0"},  {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "aoHistory1"},
    {DXGI_FORMAT_R16_UNORM, 1, "aoFull"},               {DXGI_FORMAT_R16G16B16A16_FLOAT, 2, "colorHalf"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 16, "colorLow"},   {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "litColor"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "giFull"},      {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "ssrFull"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 2, "ssrRaw"},      {DXGI_FORMAT_R16G16_FLOAT, 2, "ssrHit"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 2, "ssrHistory0"}, {DXGI_FORMAT_R16G16B16A16_FLOAT, 2, "ssrHistory1"},
    {DXGI_FORMAT_R16G16_FLOAT, 2, "ssrInfo0"},          {DXGI_FORMAT_R16G16_FLOAT, 2, "ssrInfo1"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "giRaw"},       {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "giHistory0"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "giHistory1"},  {DXGI_FORMAT_R8_UNORM, 1, "giFrames0"},
    {DXGI_FORMAT_R8_UNORM, 1, "giFrames1"},             {DXGI_FORMAT_R16G16B16A16_FLOAT, 1, "giBlur"},
    {DXGI_FORMAT_R16G16B16A16_FLOAT, 4, "shafts0"},     {DXGI_FORMAT_R16G16B16A16_FLOAT, 4, "shafts1"},
    {DXGI_FORMAT_R8_UNORM, 1, "contactRaw"},            {DXGI_FORMAT_R8_UNORM, 1, "contactFull"},
};
constexpr uint32_t kTextureCount = static_cast<uint32_t>(PostFxTexture::kCount);
static_assert(sizeof(kTextureSpecs) / sizeof(kTextureSpecs[0]) == kTextureCount, "one spec per PostFxTexture");

// The CPU heap: SRV and UAV of every intermediate, then the slots' views and the null views that
// fill unused table entries.
constexpr uint32_t Srv(PostFxTexture t) { return 2 * static_cast<uint32_t>(t); }
constexpr uint32_t Uav(PostFxTexture t) { return 2 * static_cast<uint32_t>(t) + 1; }
constexpr uint32_t kColorSrv = 2 * kTextureCount;
constexpr uint32_t kDepthSrv = kColorSrv + 1;
constexpr uint32_t kMotionSrv = kColorSrv + 2;
constexpr uint32_t kOutputUav = kColorSrv + 3;
constexpr uint32_t kNullSrv = kColorSrv + 4;
constexpr uint32_t kNullUav = kColorSrv + 5;
constexpr uint32_t kStagingCount = kColorSrv + 6;

// Per dispatch: t0..t11, then u0..u3, copied into the shader-visible ring.
constexpr uint32_t kTableSrvs = 12;
constexpr uint32_t kTableUavs = 4;
constexpr uint32_t kTableSize = kTableSrvs + kTableUavs;
constexpr uint32_t kTableRing = 128;  // tables: 2048 descriptors, several frames' worth
constexpr uint32_t kConstantSlot = 2 * D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT;  // 512
constexpr uint32_t kConstantRing = 16;
static_assert(sizeof(PostFxConstants) <= kConstantSlot, "one constant slot per Record");

constexpr D3D12_RESOURCE_STATES kRead = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
constexpr D3D12_RESOURCE_STATES kWrite = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;

// OpenNR's exposure scan adopts small UAV textures in these formats as the scene's exposure.
bool ExposureLike(DXGI_FORMAT format) {
  return format == DXGI_FORMAT_R32_FLOAT || format == DXGI_FORMAT_R16_FLOAT || format == DXGI_FORMAT_R32G32_FLOAT;
}

// A view needs a typed format; slots created typeless are read as the float format of their layout.
DXGI_FORMAT ViewFormat(DXGI_FORMAT format) {
  switch (format) {
    case DXGI_FORMAT_R32_TYPELESS: return DXGI_FORMAT_R32_FLOAT;
    case DXGI_FORMAT_R16G16_TYPELESS: return DXGI_FORMAT_R16G16_FLOAT;
    case DXGI_FORMAT_R16G16B16A16_TYPELESS: return DXGI_FORMAT_R16G16B16A16_FLOAT;
    case DXGI_FORMAT_R32G32_TYPELESS: return DXGI_FORMAT_R32G32_FLOAT;
    case DXGI_FORMAT_R8G8B8A8_TYPELESS: return DXGI_FORMAT_R8G8B8A8_UNORM;
    case DXGI_FORMAT_R10G10B10A2_TYPELESS: return DXGI_FORMAT_R10G10B10A2_UNORM;
    case DXGI_FORMAT_R24G8_TYPELESS: return DXGI_FORMAT_R24_UNORM_X8_TYPELESS;
    case DXGI_FORMAT_R32G8X24_TYPELESS: return DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS;
    default: return format;
  }
}

uint32_t Groups(uint32_t threads) { return (threads + 7) / 8; }

bool Finite(const float* values, size_t count) {
  for (size_t i = 0; i < count; ++i) {
    if (!std::isfinite(values[i])) return false;
  }
  return true;
}

// Inverse of a row-major 4x4 matrix, in double; false when it is singular.
bool Invert(const float* m, double* out) {
  double a[16];
  for (int i = 0; i < 16; ++i) a[i] = m[i];
  double inv[16];
  inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
  inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
  inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
  inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
  inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
  inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
  inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
  inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
  inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
  inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
  inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
  inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
  inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
  inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
  inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
  inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
  const double det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
  if (!(std::fabs(det) > 1e-12)) return false;
  for (int i = 0; i < 16; ++i) out[i] = inv[i] / det;
  return true;
}

// A world direction in view space (the view matrix's rotation rows), unit length; w 1 when known.
PfxFloat4 ToView(const float* view, const float* direction) {
  const bool known = direction[3] > 0.5f;
  double v[3];
  for (int r = 0; r < 3; ++r) {
    v[r] = static_cast<double>(view[r * 4 + 0]) * direction[0] + static_cast<double>(view[r * 4 + 1]) * direction[1] +
           static_cast<double>(view[r * 4 + 2]) * direction[2];
  }
  const double length = std::sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
  if (!known || !(length > 1e-6)) return {0.0f, 0.0f, 0.0f, 0.0f};
  return {static_cast<float>(v[0] / length), static_cast<float>(v[1] / length), static_cast<float>(v[2] / length), 1.0f};
}

float AoStrength(const DsfDlss5FrameParams& p) { return std::clamp(p.ao[0], 0.0f, 2.0f); }
float AoRadius(const DsfDlss5FrameParams& p) { return p.ao[1] > 0.0f ? std::clamp(p.ao[1], 0.05f, 20.0f) : kDefaultAoRadius; }
float HistoryWeight(const DsfDlss5FrameParams& p) {
  return p.post[0] > 0.0f ? std::min(p.post[0], kMaxHistoryWeight) : kDefaultHistoryWeight;
}
float ReliefStrength(const DsfDlss5FrameParams& p) { return p.post[1] > 0.0f ? std::min(p.post[1], 2.0f) : 0.0f; }
float ReliefSize(const DsfDlss5FrameParams& p) { return p.post[2] > 0.0f ? std::clamp(p.post[2], 0.005f, 0.5f) : kDefaultReliefSize; }
float GiStrength(const DsfDlss5FrameParams& p) { return std::clamp(p.gi[0], 0.0f, 4.0f); }
float GiRayLength(const DsfDlss5FrameParams& p) { return p.gi[1] > 0.0f ? std::clamp(p.gi[1], 0.5f, 50.0f) : kDefaultGiRayLength; }
float GiSaturation(const DsfDlss5FrameParams& p) { return std::clamp(p.gi[2], 0.0f, 2.0f); }
bool GiFullRes(const DsfDlss5FrameParams& p) { return p.gi[3] >= 0.5f; }
float SsrStrength(const DsfDlss5FrameParams& p) { return std::clamp(p.ssr[0], 0.0f, 1.0f); }
float SsrDistance(const DsfDlss5FrameParams& p) { return p.ssr[1] > 0.0f ? std::clamp(p.ssr[1], 1.0f, 500.0f) : kDefaultSsrDistance; }
float SsrWetness(const DsfDlss5FrameParams& p) { return std::clamp(p.ssr[2], 0.0f, 1.0f); }
float SsrMinUp(const DsfDlss5FrameParams& p) { return p.ssr[3] > 0.0f ? std::min(p.ssr[3], 0.999f) : kDefaultSsrMinUp; }
bool AoFullRes(const DsfDlss5FrameParams& p) { return p.ao[3] >= 0.5f; }
bool SunKnown(const DsfDlss5FrameParams& p) { return p.sun_dir[3] > 0.5f; }
float ShaftsStrength(const DsfDlss5FrameParams& p) { return std::clamp(p.shafts[0], 0.0f, 2.0f); }
float ShaftsHaze(const DsfDlss5FrameParams& p) { return p.shafts[1] > 0.0f ? std::clamp(p.shafts[1], 5.0f, 5000.0f) : kDefaultShaftsHaze; }
float ShaftsTint(const DsfDlss5FrameParams& p) { return std::clamp(p.shafts[2], 0.0f, 1.0f); }
float ContactStrength(const DsfDlss5FrameParams& p) { return std::clamp(p.contact[0], 0.0f, 1.0f); }
float ContactLength(const DsfDlss5FrameParams& p) { return p.contact[1] > 0.0f ? std::clamp(p.contact[1], 0.05f, 5.0f) : kDefaultContactLength; }
float ContactThickness(const DsfDlss5FrameParams& p) {
  return p.contact[2] > 0.0f ? std::clamp(p.contact[2], 0.02f, 5.0f) : kDefaultContactThickness;
}
float SmoothStep(float a, float b, float x) {
  const float t = std::clamp((x - a) / (b - a), 0.0f, 1.0f);
  return t * t * (3.0f - 2.0f * t);
}
uint32_t DebugViewOf(const DsfDlss5FrameParams& p) { return p.debug_view <= DSF_DLSS5_DEBUG_CONTACT ? p.debug_view : 0u; }

}  // namespace

PostFx::~PostFx() { Shutdown(); }

bool PostFx::Fail(const std::string& what) {
  error_ = what;
  Log("post-FX: %s", error_.c_str());
  return false;
}

bool PostFx::Initialize(ID3D12Device* device) {
  Shutdown();
  device_ = device;
  D3D12_FEATURE_DATA_SHADER_MODEL model = {D3D_SHADER_MODEL_6_6};
  if (FAILED(device->CheckFeatureSupport(D3D12_FEATURE_SHADER_MODEL, &model, sizeof(model))) ||
      model.HighestShaderModel < D3D_SHADER_MODEL_6_6) {
    return Fail("off: the device does not offer shader model 6.6 (the passes are compiled for it); FSR is not affected");
  }

  D3D12_DESCRIPTOR_RANGE ranges[2] = {};
  ranges[0].RangeType = D3D12_DESCRIPTOR_RANGE_TYPE_SRV;
  ranges[0].NumDescriptors = kTableSrvs;
  ranges[1].RangeType = D3D12_DESCRIPTOR_RANGE_TYPE_UAV;
  ranges[1].NumDescriptors = kTableUavs;
  D3D12_ROOT_PARAMETER parameters[4] = {};
  parameters[0].ParameterType = D3D12_ROOT_PARAMETER_TYPE_CBV;
  parameters[0].Descriptor.ShaderRegister = 0;
  parameters[1].ParameterType = D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS;
  parameters[1].Constants.ShaderRegister = 1;
  parameters[1].Constants.Num32BitValues = sizeof(PostFxPassConstants) / 4;
  for (int i = 0; i < 2; ++i) {
    parameters[2 + i].ParameterType = D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
    parameters[2 + i].DescriptorTable.NumDescriptorRanges = 1;
    parameters[2 + i].DescriptorTable.pDescriptorRanges = &ranges[i];
  }
  D3D12_STATIC_SAMPLER_DESC samplers[2] = {};
  for (int i = 0; i < 2; ++i) {
    samplers[i].Filter = i == 0 ? D3D12_FILTER_MIN_MAG_MIP_POINT : D3D12_FILTER_MIN_MAG_MIP_LINEAR;
    samplers[i].AddressU = samplers[i].AddressV = samplers[i].AddressW = D3D12_TEXTURE_ADDRESS_MODE_CLAMP;
    samplers[i].MaxLOD = D3D12_FLOAT32_MAX;
    samplers[i].ShaderRegister = i;
  }
  D3D12_ROOT_SIGNATURE_DESC rootDesc = {};
  rootDesc.NumParameters = 4;
  rootDesc.pParameters = parameters;
  rootDesc.NumStaticSamplers = 2;
  rootDesc.pStaticSamplers = samplers;
  // Version 1.0: descriptors and data are volatile, so tables may hold views of textures that other
  // passes of the same list write.
  ComPtr<ID3DBlob> blob, errors;
  if (FAILED(D3D12SerializeRootSignature(&rootDesc, D3D_ROOT_SIGNATURE_VERSION_1, &blob, &errors)) ||
      FAILED(device->CreateRootSignature(0, blob->GetBufferPointer(), blob->GetBufferSize(), IID_PPV_ARGS(&rootSignature_)))) {
    return Fail(std::string("off: the root signature could not be created") +
                (errors ? std::string(": ") + static_cast<const char*>(errors->GetBufferPointer()) : std::string()));
  }
  static_assert(sizeof(kShaders) / sizeof(kShaders[0]) == kPassCount, "one shader per pass");
  for (uint32_t pass = 0; pass < kPassCount; ++pass) {
    D3D12_COMPUTE_PIPELINE_STATE_DESC desc = {};
    desc.pRootSignature = rootSignature_.Get();
    desc.CS = {kShaders[pass].data, kShaders[pass].size};
    const HRESULT hr = device->CreateComputePipelineState(&desc, IID_PPV_ARGS(&pipelines_[pass]));
    if (FAILED(hr)) {
      char text[128];
      std::snprintf(text, sizeof(text), "off: the %s pipeline could not be created (0x%08lX)", kShaders[pass].name,
                    static_cast<unsigned long>(hr));
      return Fail(text);
    }
  }

  D3D12_DESCRIPTOR_HEAP_DESC heapDesc = {};
  heapDesc.Type = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
  heapDesc.NumDescriptors = kStagingCount;
  if (FAILED(device->CreateDescriptorHeap(&heapDesc, IID_PPV_ARGS(&staging_)))) return Fail("off: no CPU descriptor heap");
  heapDesc.NumDescriptors = kTableRing * kTableSize;
  heapDesc.Flags = D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE;
  if (FAILED(device->CreateDescriptorHeap(&heapDesc, IID_PPV_ARGS(&tables_)))) return Fail("off: no shader-visible descriptor heap");
  descriptorSize_ = device->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);

  D3D12_SHADER_RESOURCE_VIEW_DESC nullSrv = {};
  nullSrv.Format = DXGI_FORMAT_R16G16B16A16_FLOAT;
  nullSrv.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D;
  nullSrv.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
  nullSrv.Texture2D.MipLevels = 1;
  device->CreateShaderResourceView(nullptr, &nullSrv, Staging(kNullSrv));
  D3D12_UNORDERED_ACCESS_VIEW_DESC nullUav = {};
  nullUav.Format = DXGI_FORMAT_R16G16B16A16_FLOAT;
  nullUav.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE2D;
  device->CreateUnorderedAccessView(nullptr, nullptr, &nullUav, Staging(kNullUav));

  D3D12_HEAP_PROPERTIES upload = {};
  upload.Type = D3D12_HEAP_TYPE_UPLOAD;
  D3D12_RESOURCE_DESC buffer = {};
  buffer.Dimension = D3D12_RESOURCE_DIMENSION_BUFFER;
  buffer.Width = kConstantRing * kConstantSlot;
  buffer.Height = 1;
  buffer.DepthOrArraySize = 1;
  buffer.MipLevels = 1;
  buffer.SampleDesc.Count = 1;
  buffer.Layout = D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
  D3D12_RANGE none = {0, 0};
  if (FAILED(device->CreateCommittedResource(&upload, D3D12_HEAP_FLAG_NONE, &buffer, D3D12_RESOURCE_STATE_GENERIC_READ, nullptr,
                                             IID_PPV_ARGS(&constants_))) ||
      FAILED(constants_->Map(0, &none, reinterpret_cast<void**>(&constantsMapped_)))) {
    return Fail("off: no constant buffer");
  }
  ready_ = true;
  Log("post-FX ready (shader model 6.6, %u passes): ambient occlusion, GI, reflections, sun shafts and contact shadows", kPassCount);
  return true;
}

D3D12_CPU_DESCRIPTOR_HANDLE PostFx::Staging(uint32_t index) const {
  D3D12_CPU_DESCRIPTOR_HANDLE handle = staging_->GetCPUDescriptorHandleForHeapStart();
  handle.ptr += static_cast<SIZE_T>(index) * descriptorSize_;
  return handle;
}

bool PostFx::CreateSrv(ID3D12Resource* resource, uint32_t index) {
  const D3D12_RESOURCE_DESC desc = resource->GetDesc();
  D3D12_SHADER_RESOURCE_VIEW_DESC view = {};
  view.Format = ViewFormat(desc.Format);
  view.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D;
  view.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
  view.Texture2D.MipLevels = desc.MipLevels;
  if (view.Format == DXGI_FORMAT_UNKNOWN || desc.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D) return false;
  device_->CreateShaderResourceView(resource, &view, Staging(index));
  return true;
}

bool PostFx::CreateUav(ID3D12Resource* resource, uint32_t index) {
  const D3D12_RESOURCE_DESC desc = resource->GetDesc();
  D3D12_UNORDERED_ACCESS_VIEW_DESC view = {};
  view.Format = ViewFormat(desc.Format);
  view.ViewDimension = D3D12_UAV_DIMENSION_TEXTURE2D;
  if (view.Format == DXGI_FORMAT_UNKNOWN || (desc.Flags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) == 0) return false;
  device_->CreateUnorderedAccessView(resource, nullptr, &view, Staging(index));
  return true;
}

bool PostFx::Configure(Gpu& gpu, uint32_t width, uint32_t height, const PostFxSlots& slots, bool depthInverted) {
  Release();
  if (!ready_) return Fail("not initialized");
  if (depthInverted) return Fail("off for this configuration: it has reversed depth (DEPTH_INVERTED), the passes take 0 = near");
  if (slots.color == nullptr || slots.depth == nullptr || slots.motion == nullptr || slots.output == nullptr) {
    return Fail("off for this configuration: a slot is missing");
  }
  width_ = width;
  height_ = height;
  for (uint32_t i = 0; i < kTextureCount; ++i) {
    const TextureSpec& spec = kTextureSpecs[i];
    if (ExposureLike(spec.format)) return Fail(std::string(spec.name) + ": OpenNR would take a UAV texture in this format for the exposure");
    const uint32_t d = spec.divisor;
    Tex& t = textures_[i];
    t.resource = gpu.CreateTexture((width + d - 1) / d, (height + d - 1) / d, spec.format, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, kRead);
    t.state = kRead;
    if (!t.resource || !CreateSrv(t.resource.Get(), Srv(static_cast<PostFxTexture>(i))) ||
        !CreateUav(t.resource.Get(), Uav(static_cast<PostFxTexture>(i)))) {
      const std::string what = std::string("off for this configuration: could not create ") + spec.name;
      Release();
      return Fail(what);
    }
  }
  if (!CreateSrv(slots.color, kColorSrv) || !CreateSrv(slots.depth, kDepthSrv) || !CreateSrv(slots.motion, kMotionSrv) ||
      !CreateUav(slots.output, kOutputUav)) {
    Release();
    return Fail("off for this configuration: a slot has no usable view (typeless format or no UAV access on Output)");
  }
  historyParity_ = 0;
  historyValid_ = false;
  ssrParity_ = 0;
  ssrHistoryValid_ = false;
  giParity_ = 0;
  giHistoryValid_ = false;
  configured_ = true;
  return true;
}

void PostFx::Release() {
  for (Tex& t : textures_) {
    t.resource.Reset();
    t.state = kRead;
  }
  barriers_.clear();
  historyValid_ = false;
  ssrHistoryValid_ = false;
  giHistoryValid_ = false;
  configured_ = false;
}

void PostFx::Shutdown() {
  Release();
  if (constants_ && constantsMapped_ != nullptr) constants_->Unmap(0, nullptr);
  constantsMapped_ = nullptr;
  constants_.Reset();
  tables_.Reset();
  staging_.Reset();
  for (auto& p : pipelines_) p.Reset();
  std::memset(worldUp_, 0, sizeof(worldUp_));
  rootSignature_.Reset();
  ready_ = false;
  device_ = nullptr;
}

ID3D12Resource* PostFx::Texture(PostFxTexture which) const {
  return which < PostFxTexture::kCount ? textures_[static_cast<uint32_t>(which)].resource.Get() : nullptr;
}

bool PostFx::Wants(const DsfDlss5FrameParams& p) { return (p.effects & kImplementedEffects) != 0 || DebugViewOf(p) != 0; }

bool PostFx::ParamsUsable(const DsfDlss5FrameParams& p, std::string* why) {
  // Everything from view_proj to post[] is float.
  static_assert(sizeof(DsfDlss5FrameParams) - offsetof(DsfDlss5FrameParams, sun_color) == 12 * sizeof(float), "the sun's float block");
  static_assert(offsetof(DsfDlss5FrameParams, debug_view) - offsetof(DsfDlss5FrameParams, view_proj) == (16 * 4 + 4 * 7) * sizeof(float),
                "the float block of FRAME_PARAMS");
  const float* first = p.view_proj;
  if (!Finite(first, (offsetof(DsfDlss5FrameParams, debug_view) - offsetof(DsfDlss5FrameParams, view_proj)) / sizeof(float)) ||
      !Finite(p.sun_color, 12)) {
    *why = "a value is not finite";
    return false;
  }
  if (!(p.proj[0] > 0.0f) || !(p.proj[1] > p.proj[0]) || !(p.proj[2] > 0.0f) || !(p.proj[3] > 0.0f)) {
    *why = "proj[] needs 0 < near < far and positive tangents";
    return false;
  }
  double inverse[16];
  if (!Invert(p.view, inverse)) {
    *why = "the view matrix is singular";
    return false;
  }
  return true;
}

std::string PostFx::Describe(const DsfDlss5FrameParams& p) {
  char text[512];
  int used = 0;
  if ((p.effects & kImplementedEffects & DSF_DLSS5_FX_AO) != 0) {
    used = std::snprintf(text, sizeof(text), "AO %s, radius %.2f m, strength %.2f, sunlit protection %.2f",
                         AoFullRes(p) ? "full res" : "half res", AoRadius(p), AoStrength(p), std::clamp(p.ao[2], 0.0f, 1.0f));
  } else {
    used = std::snprintf(text, sizeof(text), "no effect");
  }
  if (used > 0 && static_cast<size_t>(used) < sizeof(text)) {
    std::snprintf(text + used, sizeof(text) - used, "; relief %.2f, size %.3f m; history %.2f, debug view %u; camera near %.3f m, far %.0f m, fovY %.1f deg",
                  ReliefStrength(p), ReliefSize(p), HistoryWeight(p), DebugViewOf(p), p.proj[0], p.proj[1], 2.0 * std::atan(p.proj[3]) * 57.29577951);
  }
  std::string described = text;
  if ((p.effects & DSF_DLSS5_FX_GI) != 0) {
    std::snprintf(text, sizeof(text), "; GI %s, strength %.2f, rays up to %.1f m, saturation %.2f", GiFullRes(p) ? "full res" : "half res",
                  GiStrength(p), GiRayLength(p), GiSaturation(p));
    described += text;
  }
  if ((p.effects & DSF_DLSS5_FX_SSR) != 0) {
    std::snprintf(text, sizeof(text), "; SSR strength %.2f, up to %.0f m, wetness %.2f, surfaces with up >= %.2f%s", SsrStrength(p), SsrDistance(p),
                  SsrWetness(p), SsrMinUp(p), p.world_up[3] > 0.5f ? "" : " (world up not known yet)");
    described += text;
  }
  const char* sun = SunKnown(p) ? "" : " (the sun is not known: off)";
  if ((p.effects & DSF_DLSS5_FX_SHAFTS) != 0) {
    std::snprintf(text, sizeof(text), "; sun shafts strength %.2f, haze %.0f m, sun's hue %.2f%s", ShaftsStrength(p), ShaftsHaze(p), ShaftsTint(p), sun);
    described += text;
  }
  if ((p.effects & DSF_DLSS5_FX_CONTACT) != 0) {
    std::snprintf(text, sizeof(text), "; contact shadows strength %.2f, up to %.2f m, thickness %.2f m%s", ContactStrength(p), ContactLength(p),
                  ContactThickness(p), sun);
    described += text;
  }
  return described;
}

// The game derives world_up from the camera's own up vector, and that names a horizontal axis while the
// camera looks straight down (a few seconds after every load: +Y, then -X, then +Y again). Reflections
// would move to the walls. The game's world has Y up, so once +Y was reported it stays; until then the
// reported axis counts, and SSR waits for one.
void PostFx::TrackUp(const DsfDlss5FrameParams& p) {
  if (worldUp_[3] > 0.5f && worldUp_[1] > 0.99f) return;
  std::memcpy(worldUp_, p.world_up, sizeof(worldUp_));
}

PostFxConstants PostFx::MakeConstants(const PostFxFrame& f, uint32_t effects, uint32_t debugView, bool fullRes, uint32_t flags) const {
  PostFxConstants c = {};
  const float w = static_cast<float>(width_);
  const float h = static_cast<float>(height_);
  c.size = {w, h, 1.0f / w, 1.0f / h};
  const uint32_t scale = fullRes ? 1 : 2;
  c.aoSize = {static_cast<float>((width_ + scale - 1) / scale), static_cast<float>((height_ + scale - 1) / scale),
              static_cast<float>(scale), 0.0f};
  c.jitter = {f.jitter[0], f.jitter[1], f.mvScale[0], f.mvScale[1]};
  c.frame = {static_cast<uint32_t>(f.frame), effects, debugView, flags};
  if (f.params == nullptr) return c;
  const DsfDlss5FrameParams& p = *f.params;
  const float n = p.proj[0];
  const float fa = p.proj[1];
  c.proj = {n, fa, p.proj[2], p.proj[3]};
  c.depth = {n * fa, fa - n, fa, 0.5f * h / p.proj[3]};
  // prev_view_proj takes this frame's camera-relative positions, the passes have view positions:
  // prev_view_proj * inverse(view). Its w row is the previous view depth, x and y the previous place.
  double inverseView[16];
  if (Invert(p.view, inverseView)) {
    auto row = [&](int r) {
      double v[4] = {};
      for (int col = 0; col < 4; ++col) {
        for (int k = 0; k < 4; ++k) v[col] += static_cast<double>(p.prev_view_proj[r * 4 + k]) * inverseView[k * 4 + col];
      }
      return PfxFloat4{static_cast<float>(v[0]), static_cast<float>(v[1]), static_cast<float>(v[2]), static_cast<float>(v[3])};
    };
    c.prevX = row(0);
    c.prevY = row(1);
    c.prevW = row(3);
  }
  c.sunRay = ToView(p.view, p.sun_dir);
  if (p.sun_color[3] < 0.5f) c.sunView = c.sunRay;
  c.upView = ToView(p.view, worldUp_);
  if (c.sunRay.w > 0.5f && c.sunRay.z > 0.05f) {
    const float x = 0.5f + 0.5f * c.sunRay.x / (c.sunRay.z * p.proj[2]);
    const float y = 0.5f - 0.5f * c.sunRay.y / (c.sunRay.z * p.proj[3]);
    const float outside = std::max({-x, x - 1.0f, -y, y - 1.0f, 0.0f});
    float fade = 1.0f - SmoothStep(0.0f, kShaftsOffScreen, outside);
    if (c.upView.w > 0.5f) {
      fade *= SmoothStep(0.0f, 0.05f, c.sunRay.x * c.upView.x + c.sunRay.y * c.upView.y + c.sunRay.z * c.upView.z);
    }
    c.sunScreen = {x * w + f.jitter[0], y * h + f.jitter[1], fade, kShaftsReach * h};
  }
  c.shafts = {ShaftsStrength(p) * c.sunScreen.z, ShaftsHaze(p), 0.0f, 0.0f};
  c.shaftsTune = {kShaftsLobe, kShaftsMaxRelativeLuma, 0.0f, 0.0f};
  const float sunRgb[3] = {std::max(p.sun_color[0], 0.0f), std::max(p.sun_color[1], 0.0f), std::max(p.sun_color[2], 0.0f)};
  const float sunLuma = 0.2126f * sunRgb[0] + 0.7152f * sunRgb[1] + 0.0722f * sunRgb[2];
  const float tint = sunLuma > 1e-6f ? ShaftsTint(p) : 0.0f;
  auto hue = [&](int k) { return 1.0f + tint * (sunRgb[k] / std::max(sunLuma, 1e-6f) - 1.0f); };
  c.shaftsTint = {hue(0), hue(1), hue(2), 0.0f};
  c.contact = {ContactStrength(p), ContactLength(p), ContactThickness(p), 0.0f};
  c.contactTune = {kContactFadeStart, kContactFadeEnd, kContactMaxFraction * h, 0.0f};
  c.ao = {AoStrength(p), AoRadius(p), std::clamp(p.ao[2], 0.0f, 1.0f), fullRes ? 1.0f : 0.0f};
  c.aoTune = {kFalloffWidth, kThicknessBlend, std::max(64.0f, kMaxRadiusFraction * h), kMinRadiusPx};
  c.temporal = {HistoryWeight(p), kMaxHistoryFrames, kHistoryDepthTolerance, kFilterPlaneTolerance};
  c.relief = {ReliefStrength(p), ReliefSize(p), 0.0f, 0.0f};
  c.gi = {GiStrength(p), GiRayLength(p), GiSaturation(p), GiFullRes(p) ? 1.0f : 2.0f};
  c.giTune = {kGiFadeStart, kGiFadeEnd, kGiMaxRelativeLuma, kGiBlurRadius};
  const float wetness = SsrWetness(p);
  auto wet = [&](const float (&range)[2]) { return range[0] + (range[1] - range[0]) * wetness; };
  c.ssr = {SsrStrength(p), SsrDistance(p), wet(kSsrF0), SsrMinUp(p)};
  c.ssrTune = {wet(kSsrF90), wet(kSsrLobe), kSsrFadeStart, kSsrFadeEnd};
  return c;
}

D3D12_GPU_VIRTUAL_ADDRESS PostFx::PushConstants(const PostFxConstants& constants) {
  const uint32_t slot = nextConstants_++ % kConstantRing;
  std::memcpy(constantsMapped_ + static_cast<size_t>(slot) * kConstantSlot, &constants, sizeof(constants));
  return constants_->GetGPUVirtualAddress() + static_cast<UINT64>(slot) * kConstantSlot;
}

void PostFx::Use(PostFxTexture which, D3D12_RESOURCE_STATES state) {
  Tex& t = textures_[static_cast<uint32_t>(which)];
  if (t.state == state) return;
  D3D12_RESOURCE_BARRIER barrier = {};
  barrier.Type = D3D12_RESOURCE_BARRIER_TYPE_TRANSITION;
  barrier.Transition.pResource = t.resource.Get();
  barrier.Transition.Subresource = D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES;
  barrier.Transition.StateBefore = t.state;
  barrier.Transition.StateAfter = state;
  barriers_.push_back(barrier);
  t.state = state;
}

void PostFx::FlushBarriers(ID3D12GraphicsCommandList* list) {
  if (barriers_.empty()) return;
  list->ResourceBarrier(static_cast<UINT>(barriers_.size()), barriers_.data());
  barriers_.clear();
}

void PostFx::Dispatch(ID3D12GraphicsCommandList* list, Pass pass, D3D12_GPU_VIRTUAL_ADDRESS constants, std::initializer_list<uint32_t> srvs,
                      std::initializer_list<uint32_t> uavs, uint32_t threadsX, uint32_t threadsY, uint32_t passValue) {
  FlushBarriers(list);
  const uint32_t base = (nextTable_++ % kTableRing) * kTableSize;
  D3D12_CPU_DESCRIPTOR_HANDLE table = tables_->GetCPUDescriptorHandleForHeapStart();
  table.ptr += static_cast<SIZE_T>(base) * descriptorSize_;
  auto fill = [&](std::initializer_list<uint32_t> views, uint32_t count, uint32_t nullView) {
    auto it = views.begin();
    for (uint32_t i = 0; i < count; ++i) {
      const uint32_t source = it != views.end() ? *it++ : nullView;
      device_->CopyDescriptorsSimple(1, table, Staging(source), D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
      table.ptr += descriptorSize_;
    }
  };
  fill(srvs, kTableSrvs, kNullSrv);
  fill(uavs, kTableUavs, kNullUav);
  D3D12_GPU_DESCRIPTOR_HANDLE gpuTable = tables_->GetGPUDescriptorHandleForHeapStart();
  gpuTable.ptr += static_cast<UINT64>(base) * descriptorSize_;
  // Everything every time: FSR (and OpenNR's continuation after it) leave their own heap, root
  // signature and pipeline bound, and a pass must not depend on what ran before it.
  ID3D12DescriptorHeap* heaps[] = {tables_.Get()};
  list->SetDescriptorHeaps(1, heaps);
  list->SetComputeRootSignature(rootSignature_.Get());
  list->SetPipelineState(pipelines_[pass].Get());
  list->SetComputeRootConstantBufferView(0, constants);
  const PostFxPassConstants passConstants = {{passValue, 0, 0, 0}};
  list->SetComputeRoot32BitConstants(1, sizeof(passConstants) / 4, &passConstants, 0);
  list->SetComputeRootDescriptorTable(2, gpuTable);
  gpuTable.ptr += static_cast<UINT64>(kTableSrvs) * descriptorSize_;
  list->SetComputeRootDescriptorTable(3, gpuTable);
  list->Dispatch(Groups(threadsX), Groups(threadsY), 1);
}

void PostFx::Record(ID3D12GraphicsCommandList* list, Gpu& gpu, const PostFxFrame& frame, PostFxTarget target) {
  if (!configured_ || frame.params == nullptr) return;
  const DsfDlss5FrameParams& p = *frame.params;
  const uint32_t debugView = DebugViewOf(p);
  // The AO debug view shows AO even when the effect itself is off.
  const bool runAo = (p.effects & DSF_DLSS5_FX_AO) != 0 || debugView == DSF_DLSS5_DEBUG_AO;
  const bool runGi = ((p.effects & DSF_DLSS5_FX_GI) != 0 && GiStrength(p) > 0.0f) || debugView == DSF_DLSS5_DEBUG_GI;
  // SSR likewise; without a world up there is nothing it could run on.
  TrackUp(p);
  const bool runSsr = worldUp_[3] > 0.5f && (((p.effects & DSF_DLSS5_FX_SSR) != 0 && SsrStrength(p) > 0.0f) || debugView == DSF_DLSS5_DEBUG_SSR);
  // The sun effects have no history: they run on the frames that name them and know the sun.
  const bool wantShafts = ((p.effects & DSF_DLSS5_FX_SHAFTS) != 0 && ShaftsStrength(p) > 0.0f) || debugView == DSF_DLSS5_DEBUG_SHAFTS;
  const bool runContact =
      SunKnown(p) && (((p.effects & DSF_DLSS5_FX_CONTACT) != 0 && ContactStrength(p) > 0.0f) || debugView == DSF_DLSS5_DEBUG_CONTACT);
  uint32_t effects = (runAo ? DSF_DLSS5_FX_AO : 0u) | (runGi ? DSF_DLSS5_FX_GI : 0u) | (runSsr ? DSF_DLSS5_FX_SSR : 0u) |
                     (runContact ? DSF_DLSS5_FX_CONTACT : 0u);
  const bool fullRes = AoFullRes(p);
  const bool reset = frame.reset || !historyValid_ || fullRes != historyFullRes_;
  const bool giFullRes = GiFullRes(p);
  const uint32_t flags = (reset ? PFX_FLAG_RESET_HISTORY : 0u) | (frame.reset || !ssrHistoryValid_ ? PFX_FLAG_RESET_SSR : 0u) |
                         (frame.reset || !giHistoryValid_ || giFullRes != giHistoryFullRes_ ? PFX_FLAG_RESET_GI : 0u);
  PostFxConstants values = MakeConstants(frame, effects, debugView, fullRes, flags);
  const bool runShafts = wantShafts && values.shafts.x > 0.0f;  // 0 with the sun unknown, behind the camera or far off screen
  if (runShafts) {
    effects |= DSF_DLSS5_FX_SHAFTS;
    values.frame.y = effects;
  }
  const D3D12_GPU_VIRTUAL_ADDRESS constants = PushConstants(values);
  const uint32_t aoWidth = fullRes ? width_ : (width_ + 1) / 2;
  const uint32_t aoHeight = fullRes ? height_ : (height_ + 1) / 2;

  Use(PostFxTexture::kNormalDepth, kWrite);
  Dispatch(list, kPrepass, constants, {kDepthSrv}, {Uav(PostFxTexture::kNormalDepth)}, width_, height_);
  Use(PostFxTexture::kNormalDepth, kRead);
  Use(PostFxTexture::kColorHalf, kWrite);
  Use(PostFxTexture::kColorLow, kWrite);
  Dispatch(list, kDownsample, constants, {kColorSrv}, {Uav(PostFxTexture::kColorHalf), Uav(PostFxTexture::kColorLow)}, (width_ + 1) / 2,
           (height_ + 1) / 2);
  Use(PostFxTexture::kColorHalf, kRead);
  Use(PostFxTexture::kColorLow, kRead);
  gpu.Mark("prepass");

  if (runAo) {
    Use(PostFxTexture::kAoRaw, kWrite);
    Dispatch(list, kGtao, constants, {kDepthSrv, Srv(PostFxTexture::kNormalDepth)}, {Uav(PostFxTexture::kAoRaw)}, aoWidth, aoHeight);
    Use(PostFxTexture::kAoRaw, kRead);
    gpu.Mark("gtao");
    const PostFxTexture current = historyParity_ == 0 ? PostFxTexture::kAoHistory0 : PostFxTexture::kAoHistory1;
    const PostFxTexture previous = historyParity_ == 0 ? PostFxTexture::kAoHistory1 : PostFxTexture::kAoHistory0;
    Use(current, kWrite);
    Dispatch(list, kAoTemporal, constants, {Srv(PostFxTexture::kAoRaw), Srv(previous), kMotionSrv, Srv(PostFxTexture::kNormalDepth)},
             {Uav(current)}, aoWidth, aoHeight);
    Use(current, kRead);
    gpu.Mark("ao-temporal");
    Use(PostFxTexture::kAoFull, kWrite);
    Dispatch(list, kAoFilter, constants, {Srv(current), Srv(PostFxTexture::kNormalDepth)}, {Uav(PostFxTexture::kAoFull)}, width_, height_);
    Use(PostFxTexture::kAoFull, kRead);
    gpu.Mark("ao-filter");
    historyParity_ ^= 1;
    historyValid_ = true;
    historyFullRes_ = fullRes;
  } else {
    historyValid_ = false;
  }

  if (runGi) {
    const uint32_t giWidth = giFullRes ? width_ : (width_ + 1) / 2;
    const uint32_t giHeight = giFullRes ? height_ : (height_ + 1) / 2;
    const bool even = giParity_ == 0;
    const PostFxTexture history = even ? PostFxTexture::kGiHistory0 : PostFxTexture::kGiHistory1;
    const PostFxTexture frames = even ? PostFxTexture::kGiFrames0 : PostFxTexture::kGiFrames1;
    const PostFxTexture lastHistory = even ? PostFxTexture::kGiHistory1 : PostFxTexture::kGiHistory0;
    const PostFxTexture lastFrames = even ? PostFxTexture::kGiFrames1 : PostFxTexture::kGiFrames0;
    Use(PostFxTexture::kGiRaw, kWrite);
    Dispatch(list, kGiTrace, constants,
             {kDepthSrv, Srv(PostFxTexture::kNormalDepth), Srv(PostFxTexture::kColorHalf), Srv(PostFxTexture::kColorLow)},
             {Uav(PostFxTexture::kGiRaw)}, giWidth, giHeight);
    Use(PostFxTexture::kGiRaw, kRead);
    gpu.Mark("gi-trace");
    Use(history, kWrite);
    Use(frames, kWrite);
    Dispatch(list, kGiTemporal, constants,
             {Srv(PostFxTexture::kGiRaw), Srv(lastHistory), Srv(lastFrames), kMotionSrv, Srv(PostFxTexture::kNormalDepth)},
             {Uav(history), Uav(frames)}, giWidth, giHeight);
    Use(history, kRead);
    Use(frames, kRead);
    gpu.Mark("gi-temporal");
    Use(PostFxTexture::kGiBlur, kWrite);
    Dispatch(list, kGiBlurPass, constants, {Srv(history), Srv(frames), Srv(PostFxTexture::kNormalDepth)}, {Uav(PostFxTexture::kGiBlur)}, giWidth,
             giHeight);
    Use(PostFxTexture::kGiBlur, kRead);
    gpu.Mark("gi-blur");
    Use(PostFxTexture::kGiFull, kWrite);
    Dispatch(list, kGiFilter, constants,
             {Srv(PostFxTexture::kGiBlur), Srv(PostFxTexture::kNormalDepth), kColorSrv, Srv(PostFxTexture::kColorLow)},
             {Uav(PostFxTexture::kGiFull)}, width_, height_);
    Use(PostFxTexture::kGiFull, kRead);
    gpu.Mark("gi-filter");
    giParity_ ^= 1;
    giHistoryFullRes_ = giFullRes;
  }
  giHistoryValid_ = runGi;

  if (runSsr) {
    const uint32_t ssrWidth = (width_ + 1) / 2;
    const uint32_t ssrHeight = (height_ + 1) / 2;
    const bool even = ssrParity_ == 0;
    const PostFxTexture history = even ? PostFxTexture::kSsrHistory0 : PostFxTexture::kSsrHistory1;
    const PostFxTexture info = even ? PostFxTexture::kSsrInfo0 : PostFxTexture::kSsrInfo1;
    const PostFxTexture lastHistory = even ? PostFxTexture::kSsrHistory1 : PostFxTexture::kSsrHistory0;
    const PostFxTexture lastInfo = even ? PostFxTexture::kSsrInfo1 : PostFxTexture::kSsrInfo0;
    Use(PostFxTexture::kSsrRaw, kWrite);
    Use(PostFxTexture::kSsrHit, kWrite);
    Dispatch(list, kSsrTrace, constants,
             {kDepthSrv, Srv(PostFxTexture::kNormalDepth), Srv(PostFxTexture::kColorHalf), Srv(PostFxTexture::kColorLow)},
             {Uav(PostFxTexture::kSsrRaw), Uav(PostFxTexture::kSsrHit)}, ssrWidth, ssrHeight);
    Use(PostFxTexture::kSsrRaw, kRead);
    Use(PostFxTexture::kSsrHit, kRead);
    gpu.Mark("ssr-trace");
    Use(history, kWrite);
    Use(info, kWrite);
    Dispatch(list, kSsrTemporal, constants,
             {Srv(PostFxTexture::kSsrRaw), Srv(PostFxTexture::kSsrHit), Srv(lastHistory), Srv(lastInfo), kMotionSrv}, {Uav(history), Uav(info)},
             ssrWidth, ssrHeight);
    Use(history, kRead);
    Use(info, kRead);
    gpu.Mark("ssr-temporal");
    Use(PostFxTexture::kSsrFull, kWrite);
    Dispatch(list, kSsrFilter, constants, {Srv(history), Srv(info), Srv(PostFxTexture::kNormalDepth)}, {Uav(PostFxTexture::kSsrFull)}, width_,
             height_);
    Use(PostFxTexture::kSsrFull, kRead);
    gpu.Mark("ssr-filter");
    ssrParity_ ^= 1;
  }
  ssrHistoryValid_ = runSsr;

  if (runShafts) {
    const uint32_t shaftsWidth = (width_ + 3) / 4;
    const uint32_t shaftsHeight = (height_ + 3) / 4;
    Use(PostFxTexture::kShafts0, kWrite);
    Dispatch(list, kShaftsMask, constants, {kDepthSrv, kColorSrv, Srv(PostFxTexture::kColorLow)}, {Uav(PostFxTexture::kShafts0)}, shaftsWidth,
             shaftsHeight);
    Use(PostFxTexture::kShafts0, kRead);
    Use(PostFxTexture::kShafts1, kWrite);
    Dispatch(list, kShaftsBlur, constants, {Srv(PostFxTexture::kShafts0)}, {Uav(PostFxTexture::kShafts1)}, shaftsWidth, shaftsHeight, 0);
    Use(PostFxTexture::kShafts1, kRead);
    Use(PostFxTexture::kShafts0, kWrite);
    Dispatch(list, kShaftsBlur, constants, {Srv(PostFxTexture::kShafts1)}, {Uav(PostFxTexture::kShafts0)}, shaftsWidth, shaftsHeight, 1);
    Use(PostFxTexture::kShafts0, kRead);
    gpu.Mark("shafts");
  }

  if (runContact) {
    Use(PostFxTexture::kContactRaw, kWrite);
    Dispatch(list, kContactTrace, constants, {kDepthSrv, Srv(PostFxTexture::kNormalDepth)}, {Uav(PostFxTexture::kContactRaw)}, width_, height_);
    Use(PostFxTexture::kContactRaw, kRead);
    gpu.Mark("contact-trace");
    Use(PostFxTexture::kContactFull, kWrite);
    Dispatch(list, kContactFilter, constants, {Srv(PostFxTexture::kContactRaw), Srv(PostFxTexture::kNormalDepth)},
             {Uav(PostFxTexture::kContactFull)}, width_, height_);
    Use(PostFxTexture::kContactFull, kRead);
    gpu.Mark("contact-filter");
  }

  const bool lit = target == PostFxTarget::kLitColor;
  if (lit) Use(PostFxTexture::kLitColor, kWrite);
  Dispatch(list, kComposite, constants,
           {kColorSrv, Srv(PostFxTexture::kNormalDepth), Srv(PostFxTexture::kAoFull), Srv(PostFxTexture::kColorLow),
            Srv(PostFxTexture::kGiFull), Srv(PostFxTexture::kSsrFull), Srv(PostFxTexture::kShafts0), Srv(PostFxTexture::kContactFull)},
           {lit ? Uav(PostFxTexture::kLitColor) : kOutputUav}, width_, height_);
  if (lit) Use(PostFxTexture::kLitColor, kRead);
  FlushBarriers(list);
  gpu.Mark("composite");
}

void PostFx::RecordCopy(ID3D12GraphicsCommandList* list, Gpu& gpu) {
  if (!configured_) return;
  // The composite with no effect and no debug view is a copy (finite values bit for bit).
  PostFxFrame none;
  const D3D12_GPU_VIRTUAL_ADDRESS constants = PushConstants(MakeConstants(none, 0, 0, false, PFX_FLAG_RESET_HISTORY | PFX_FLAG_RESET_SSR | PFX_FLAG_RESET_GI));
  Use(PostFxTexture::kLitColor, kWrite);
  Dispatch(list, kComposite, constants, {kColorSrv}, {Uav(PostFxTexture::kLitColor)}, width_, height_);
  Use(PostFxTexture::kLitColor, kRead);
  FlushBarriers(list);
  historyValid_ = false;
  ssrHistoryValid_ = false;
  giHistoryValid_ = false;
  gpu.Mark("postfx-copy");
}

}  // namespace dsf_dlss5
