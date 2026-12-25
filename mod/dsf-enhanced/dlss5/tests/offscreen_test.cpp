// SPDX-License-Identifier: MIT
//
// dsf-dlss5-offscreen: runs the DLSS 5 (DLSSNR) pass on synthetic or saved inputs with no
// window and no game, and writes the result as PNG.
//
//   dsf-dlss5-offscreen.exe --runtime <dir with nvngx_dlssnr.dll> --out <dir>
//       [--color in.png [--depth depth.pfm] [--mv motion.pfm]]   still image instead of the scene
//       [--frames N] [--width W --height H] [--style 0..2] [--intensity f] [--tone f]
//       [--structure f] [--input-format f16|u8] [--no-jitter] [--save-every] [--verbose-ngx]
//       [--static-camera] [--jitter-scale f] [--stability] [--zero-mv] [--flat-depth]
//       [--allow-runtime-sha256 <hash>]
//       [--hdr in.pfm [--exposure f] [--no-highlight-recovery] [--bypass]]
//   dsf-dlss5-offscreen.exe --feature dlaa --runtime <dir with nvngx_dlss.dll> --out <dir>
//       [--frames N (16+)] [--width W --height H] [--phases N] [--preset K|L]
//       [--jitter-sign sx,sy] [--allow-runtime-sha256 <hash>]
//   dsf-dlss5-offscreen.exe --feature fsr --runtime <dir with the two amd_fidelityfx_*_dx12.dll> --out <dir>
//       [--frames N (16+)] [--width W --height H] [--phases N] [--fsr-version 3|4] [--fsr-debug]
//       [--camera near,far,fovY] [--jitter-sign sx,sy] [--allow-runtime-sha256 <hash>]
//   dsf-dlss5-offscreen.exe --postfx [--feature fsr --runtime <dir with AMD's two DLLs>] --out <dir>
//       [--size WxH] [--frames N] [--ao-full] [--ao-rays N] [--sun] [--allow-runtime-sha256 <hash>]
//
// --feature dlaa runs DLAA (DLSS Super Resolution at 1.0, research/dlaa.md) instead: the jitter
// sign and scale test described at RunDlaa below. It runs every sign and scale variant unless
// --jitter-sign names one, and exits with 10 if the expected one (+x +y, 1x) is not the best.
//
// --feature fsr runs AMD FSR at native resolution (src/fsr_d3d12.h) through the same test, plus
// the motion vectors' sign and scale. It runs on any GPU; --fsr-version 3 forces the fallback that GPUs
// without FSR 4 get. Exit code 10 as above.
//
// --postfx runs the helper's post-FX (src/postfx_d3d12.h) the way the helper does, through the same
// PostFx::Record, against ray-traced ground truth; with --feature fsr FSR follows on litColor, as in
// the helper. See RunPostFx for the metrics and their limits (exit code 10 when one is outside).
//
// --static-camera keeps the synthetic camera still (only the jitter moves), --jitter-scale
// multiplies the jitter reported to NGX (-1 tests the opposite sign convention), and
// --stability reads back every output and reports the mean frame-to-frame change, which is
// how the jitter convention in research/dlss5-helper.md was checked.
//
// --hdr takes a linear HDR frame (an RGB PFM, as DSF Enhanced's TraceDump writes the scene
// target) and runs it the way DSF Enhanced's Input=1 does in game: the fast tone map (exposure,
// ACES approximation, 1/2.2 gamma) into the f16 colour input, DLSS 5, then the inverse tone map
// with highlight recovery back to HDR (hdr_output.pfm). The maths here mirrors the D3D9 shaders
// in src/dlss5_bridge.inl (HdrTonemapPS, HdrInversePS) and Remix's fast and inverse tone map.
// --bypass skips DLSS 5 (output = input) to check that the round trip gives the frame back.
//
// Exit code 0 means every evaluate succeeded and the output was written.

#include <windows.h>
#include <DirectXPackedVector.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>
#include <string>
#include <vector>

#include "../src/capture.h"
#include "../src/d3d12_util.h"
#include "../src/fsr_d3d12.h"
#include "../src/image_io.h"
#include "../src/log.h"
#include "../src/ngx_d3d12.h"
#include "../src/ngx_trust.h"
#include "../src/nr_d3d12.h"
#include "../src/postfx_d3d12.h"
#include "../src/sr_d3d12.h"
#include "synthetic_scene.h"

using namespace dsf_dlss5;
using DirectX::PackedVector::XMConvertFloatToHalf;
using DirectX::PackedVector::XMConvertHalfToFloat;

namespace {

struct Options {
  std::wstring runtimeDir = L"out\\ngx";
  std::wstring outDir = L"out\\dlss5-test";
  std::wstring colorPath, depthPath, mvPath;
  int frames = 24;
  uint32_t width = 1280;
  uint32_t height = 720;
  bool f16Input = true;
  bool jitter = true;
  bool saveEvery = false;
  bool verboseNgx = false;
  bool staticCamera = false;
  float jitterScale = 1.0f;
  bool stability = false;
  bool zeroMotion = false;
  bool flatDepth = false;
  std::wstring hdrPath;
  float exposure = 1.0f;
  bool highlightRecovery = true;
  bool bypass = false;
  std::vector<std::string> allowedSha256;
  NrSettings nr;
  // --feature dlaa and --feature fsr
  bool dlaa = false;
  bool fsr = false;
  int fsrVersion = FsrD3D12::kVersionAuto;
  bool fsrDebug = false;
  FsrSettings fsrCamera;  // the scene's, set in wmain
  bool sizeGiven = false;
  int phases = 16;
  int dlaaPreset = SrD3D12::kPresetK;
  bool signGiven = false;
  float signX = 1.0f, signY = 1.0f;
  // --postfx
  bool postFx = false;
  std::vector<std::wstring> replay;  // --replay: captures from the game, consecutive frames when several
  std::vector<std::pair<std::wstring, float>> params;  // --param name.index=value
  int effects = -1;     // --effects: DSF_DLSS5_FX_*, -1 the capture's
  bool aoFullRes = false;
  int aoRays = 64;
  bool aoOnly = false;  // stop after the AO's metrics: for tuning it
  float relief = 0.0f;  // surface relief strength
  bool sunKnown = false;
  float ssrStrength = 0.5f, ssrGloss = 0.3f;  // the last SSR run; the game's defaults
  float giStrength = 0.5f;                      // the last GI run
  float shaftsStrength = 0.25f;                 // the last shafts run
  float contactStrength = 0.35f;                // the last contact shadow run
  bool giFullRes = false;
};

bool ParseArgs(int argc, wchar_t** argv, Options* o) {
  for (int i = 1; i < argc; ++i) {
    const std::wstring a = argv[i];
    auto next = [&]() -> const wchar_t* { return i + 1 < argc ? argv[++i] : L""; };
    if (a == L"--runtime") o->runtimeDir = next();
    else if (a == L"--out") o->outDir = next();
    else if (a == L"--color") o->colorPath = next();
    else if (a == L"--depth") o->depthPath = next();
    else if (a == L"--mv") o->mvPath = next();
    else if (a == L"--frames") o->frames = _wtoi(next());
    else if (a == L"--width") o->width = static_cast<uint32_t>(_wtoi(next())), o->sizeGiven = true;
    else if (a == L"--height") o->height = static_cast<uint32_t>(_wtoi(next())), o->sizeGiven = true;
    else if (a == L"--feature") {
      const std::wstring feature = next();
      o->dlaa = feature == L"dlaa";
      o->fsr = feature == L"fsr";
      if (!o->dlaa && !o->fsr && feature != L"nr") return false;
    }
    else if (a == L"--fsr-version") o->fsrVersion = _wtoi(next());
    else if (a == L"--fsr-debug") o->fsrDebug = true;
    else if (a == L"--camera") {
      if (swscanf_s(next(), L"%f,%f,%f", &o->fsrCamera.cameraNear, &o->fsrCamera.cameraFar, &o->fsrCamera.fovY) != 3) return false;
    }
    else if (a == L"--phases") o->phases = std::max(1, _wtoi(next()));
    else if (a == L"--preset") o->dlaaPreset = std::wstring(next()) == L"L" ? SrD3D12::kPresetL : SrD3D12::kPresetK;
    else if (a == L"--jitter-sign") {
      o->signGiven = true;
      if (swscanf_s(next(), L"%f,%f", &o->signX, &o->signY) == 1) o->signY = o->signX;
    }
    else if (a == L"--style") o->nr.style = static_cast<uint32_t>(_wtoi(next()));
    else if (a == L"--intensity") o->nr.intensity = static_cast<float>(_wtof(next()));
    else if (a == L"--tone") o->nr.toneStrength = static_cast<float>(_wtof(next()));
    else if (a == L"--structure") o->nr.structureStrength = static_cast<float>(_wtof(next()));
    else if (a == L"--input-format") o->f16Input = std::wstring(next()) != L"u8";
    else if (a == L"--no-jitter") o->jitter = false;
    else if (a == L"--save-every") o->saveEvery = true;
    else if (a == L"--verbose-ngx") o->verboseNgx = true;
    else if (a == L"--static-camera") o->staticCamera = true;
    else if (a == L"--jitter-scale") o->jitterScale = static_cast<float>(_wtof(next()));
    else if (a == L"--stability") o->stability = true;
    else if (a == L"--zero-mv") o->zeroMotion = true;
    else if (a == L"--flat-depth") o->flatDepth = true;
    else if (a == L"--hdr") o->hdrPath = next();
    else if (a == L"--exposure") o->exposure = static_cast<float>(_wtof(next()));
    else if (a == L"--no-highlight-recovery") o->highlightRecovery = false;
    else if (a == L"--bypass") o->bypass = true;
    else if (a == L"--allow-runtime-sha256") o->allowedSha256.push_back(Narrow(next()));
    else if (a == L"--postfx") o->postFx = true;
    else if (a == L"--size") {
      if (swscanf_s(next(), L"%ux%u", &o->width, &o->height) != 2) return false;
      o->sizeGiven = true;
    }
    else if (a == L"--ao-full") o->aoFullRes = true;
    else if (a == L"--replay") o->replay.push_back(next());
    else if (a == L"--effects") o->effects = static_cast<int>(wcstol(next(), nullptr, 0));
    else if (a == L"--param") {
      const std::wstring value = next();
      const size_t equals = value.find(L'=');
      if (equals == std::wstring::npos) return false;
      o->params.push_back({value.substr(0, equals), static_cast<float>(_wtof(value.c_str() + equals + 1))});
    }
    else if (a == L"--ao-only") o->aoOnly = true;
    else if (a == L"--ao-rays") o->aoRays = std::max(1, _wtoi(next()));
    else if (a == L"--sun") o->sunKnown = true;
    else if (a == L"--ssr") {
      if (swscanf_s(next(), L"%f,%f", &o->ssrStrength, &o->ssrGloss) != 2) return false;
    }
    else if (a == L"--gi") o->giStrength = static_cast<float>(_wtof(next()));
    else if (a == L"--gi-full") o->giFullRes = true;
    else if (a == L"--shafts") o->shaftsStrength = static_cast<float>(_wtof(next()));
    else if (a == L"--contact") o->contactStrength = static_cast<float>(_wtof(next()));
    else if (a == L"--relief") o->relief = static_cast<float>(_wtof(next()));
    else {
      std::fwprintf(stderr, L"unknown argument: %ls\n", a.c_str());
      return false;
    }
  }
  return o->frames > 0 && o->width > 0 && o->height > 0;
}

std::wstring FullPath(const std::wstring& path) {
  wchar_t buffer[MAX_PATH] = {};
  GetFullPathNameW(path.c_str(), MAX_PATH, buffer, nullptr);
  return buffer;
}

uint8_t ToByte(float v) { return static_cast<uint8_t>(std::lround(std::clamp(v, 0.0f, 1.0f) * 255.0f)); }

Rgba8Image ToRgba8(const std::vector<float>& rgba, uint32_t width, uint32_t height) {
  Rgba8Image image{width, height, std::vector<uint8_t>(static_cast<size_t>(width) * height * 4)};
  for (size_t i = 0; i < image.pixels.size(); ++i) image.pixels[i] = (i % 4 == 3) ? 255 : ToByte(rgba[i]);
  return image;
}

// Side by side: input | output | |difference| x4.
Rgba8Image Compare(const Rgba8Image& in, const Rgba8Image& out) {
  const uint32_t w = in.width;
  const uint32_t h = in.height;
  Rgba8Image c{w * 3, h, std::vector<uint8_t>(static_cast<size_t>(w) * 3 * h * 4, 255)};
  for (uint32_t y = 0; y < h; ++y) {
    for (uint32_t x = 0; x < w; ++x) {
      const size_t s = (static_cast<size_t>(y) * w + x) * 4;
      for (int k = 0; k < 3; ++k) {
        const int diff = std::abs(static_cast<int>(out.pixels[s + k]) - static_cast<int>(in.pixels[s + k]));
        c.pixels[(static_cast<size_t>(y) * w * 3 + x) * 4 + k] = in.pixels[s + k];
        c.pixels[(static_cast<size_t>(y) * w * 3 + w + x) * 4 + k] = out.pixels[s + k];
        c.pixels[(static_cast<size_t>(y) * w * 3 + 2 * w + x) * 4 + k] = static_cast<uint8_t>(std::min(255, diff * 4));
      }
    }
  }
  return c;
}

bool Save(const std::wstring& path, const Rgba8Image& image) {
  std::string error;
  if (!SavePngRgba8(path, image, &error)) {
    Log("could not write %ls: %s", path.c_str(), error.c_str());
    return false;
  }
  Log("wrote %ls", path.c_str());
  return true;
}

// Remix's fast tone map and its inverse with highlight recovery (thresholds 1, 8, 0.75, 0.99),
// per channel, as HdrTonemapPS and HdrInversePS do it on the GPU.
float Aces(float x) {
  return std::clamp((x * (2.51f * x + 0.03f)) / (x * (2.43f * x + 0.59f) + 0.14f), 0.0f, 1.0f);
}

float Sanitize(float v) { return std::isfinite(v) ? std::clamp(v, 0.0f, 65504.0f) : 0.0f; }

float Smooth(float e0, float e1, float v) {
  const float t = std::clamp((v - e0) / (e1 - e0), 0.0f, 1.0f);
  return t * t * (3.0f - 2.0f * t);
}

void FastTonemap(const float* hdr, float exposure, float* ldr) {
  for (int c = 0; c < 3; ++c) ldr[c] = std::pow(Aces(Sanitize(hdr[c]) * exposure), 1.0f / 2.2f);
  ldr[3] = 1.0f;
}

void InverseTonemap(const float* nr, const float* hdr, float exposure, bool recovery, float* out) {
  float x[3], t[3], original[3];
  float hdrMax = 0.0f, ldrMax = 0.0f;
  for (int c = 0; c < 3; ++c) {
    original[c] = Sanitize(hdr[c]);
    x[c] = original[c] * exposure;
    t[c] = Aces(x[c]);
    const float linear = std::pow(std::clamp(std::isfinite(nr[c]) ? nr[c] : 0.0f, 0.0f, 1.0f), 2.2f);
    out[c] = linear * (x[c] / std::max(t[c], 1e-6f)) / exposure;
    hdrMax = std::max(hdrMax, x[c]);
    ldrMax = std::max(ldrMax, std::pow(t[c], 1.0f / 2.2f));
  }
  const float mask = recovery ? Smooth(1.0f, 8.0f, hdrMax) * Smooth(0.75f, 0.99f, ldrMax) : 0.0f;
  for (int c = 0; c < 3; ++c) out[c] = std::clamp(out[c] + (original[c] - out[c]) * mask, 0.0f, 65504.0f);
}

// Mean |a - b| per channel, in 1/255 of the [0,1] range.
void LogChannelDiff(const char* what, const std::vector<float>& a, const std::vector<float>& b, size_t stride) {
  double sum[3] = {};
  const size_t n = a.size() / stride;
  for (size_t i = 0; i < n; ++i) {
    for (int c = 0; c < 3; ++c) sum[c] += std::fabs(std::clamp(a[i * stride + c], 0.0f, 1.0f) - std::clamp(b[i * stride + c], 0.0f, 1.0f));
  }
  Log("%s: mean |difference| per channel R %.2f G %.2f B %.2f /255", what, 255.0 * sum[0] / n, 255.0 * sum[1] / n, 255.0 * sum[2] / n);
}

struct Inputs {
  std::vector<float> color;   // RGBA
  std::vector<float> depth;   // 1 channel
  std::vector<float> motion;  // RG
};

// --feature dlaa: DLAA (DLSS Super Resolution at 1.0) on the synthetic scene against a
// supersampled reference, to check the jitter's sign and scale (research/dlaa.md, "Sequence,
// scale and sign"). Each frame is rendered at the pixel centres minus the Halton (2,3) jitter,
// the jitter DSF Enhanced's patched vertex shaders apply, and the jitter reported to NGX is that
// one times a variant's factors. The reference averages an 8x8 grid of sub-pixel samples with no
// jitter. Both are compared after the scene's tone map, in 1/255.
//   static camera: the error against the reference after 1, 8, 16 and the last frame, the mean
//                  frame-to-frame change over the last 16 frames (shimmer), and the sharpness
//                  (mean gradient of the last frame over the reference's; below 1 is blurrier);
//   moving camera: the error after 8, 16 and the last frame.
// With the right sign the error falls over the first frames and the still image settles; with a
// wrong sign or scale the samples land in the wrong places, so the image blurs or crawls.
// --feature fsr goes the same way, and then checks the motion vectors with a third camera, a slow
// diagonal pan (synthetic::Path::kPan), and the error averaged from frame 17 on. The drive can't tell
// them apart: where the motion is wrong FSR drops its history and shows the plain input, which at
// that speed is about as close to the reference as the right result.
struct DlaaVariant {
  float sx, sy;  // factors on the jitter reported to NGX or FSR
  bool jitter;   // render with jitter at all
  const char* name;
  float mx = 1.0f, my = 1.0f;  // factors on the motion vectors (mvScale)
};

std::vector<float> ToneMapped(const std::vector<float>& linear) {
  std::vector<float> out(linear.size());
  for (size_t i = 0; i < linear.size(); ++i) out[i] = i % 4 == 3 ? 1.0f : synthetic::ToneMapValue(linear[i]);
  return out;
}

// Mean |horizontal and vertical difference| over RGB, of tone-mapped values.
double Gradient(const std::vector<float>& a, uint32_t width, uint32_t height) {
  double sum = 0.0;
  for (uint32_t y = 0; y + 1 < height; ++y) {
    for (uint32_t x = 0; x + 1 < width; ++x) {
      const size_t i = (static_cast<size_t>(y) * width + x) * 4;
      for (int c = 0; c < 3; ++c) sum += std::fabs(a[i + c] - a[i + 4 + c]) + std::fabs(a[i + c] - a[i + width * 4 + c]);
    }
  }
  return sum;
}

// Mean |a - b| over RGB, in 1/255, of tone-mapped values.
double MeanError(const std::vector<float>& a, const std::vector<float>& b) {
  double sum = 0.0;
  size_t n = 0;
  for (size_t i = 0; i < a.size(); ++i) {
    if (i % 4 == 3) continue;
    sum += std::fabs(a[i] - b[i]);
    ++n;
  }
  return 255.0 * sum / static_cast<double>(n);
}

int RunDlaa(const Options& o, uint32_t width, uint32_t height) {
  // The scene is ray traced on every core; stay out of the way of whatever else runs.
  SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
  // runtime is nvngx_dlss.dll or AMD's upscaler, fsrLoader AMD's loader. Before gpu: released last.
  VerifiedRuntime runtime, fsrLoader;
  std::string error;
  auto verify = [&](VerifiedRuntime* r, const RuntimeSpec& spec) {
    if (!r->Verify(o.runtimeDir + L"\\" + spec.file, spec, o.allowedSha256, &error)) {
      Log("runtime check failed: %s", error.c_str());
      return false;
    }
    Log("runtime %ls: version %u.%u.%u.%u, signer \"%ls\", %llu bytes, sha256 %s (%s)", r->Path().c_str(), r->Version()[0],
        r->Version()[1], r->Version()[2], r->Version()[3], r->Signer().c_str(), static_cast<unsigned long long>(r->Size()),
        r->Sha256().c_str(), r->Description());
    return true;
  };
  if (o.fsr ? !verify(&fsrLoader, kFsrLoaderRuntime) || !verify(&runtime, kFsrUpscalerRuntime) : !verify(&runtime, kDlssRuntime)) return 3;
  Gpu gpu;
  if (!gpu.Create(LUID{}, &error, o.fsr)) {
    Log("D3D12: %s", error.c_str());
    return 5;
  }
  Log("adapter: %ls; %s %ux%u, %d frames, %d jitter phases, %s %d", gpu.AdapterName().c_str(), o.fsr ? "FSR" : "DLAA", width, height,
      o.frames, o.phases, o.fsr ? "version" : "preset", o.fsr ? o.fsrVersion : o.dlaaPreset);
  NgxD3D12 ngx;
  SrD3D12 sr;
  FsrD3D12 fsr;
  fsr.SetDebugChecking(o.fsrDebug);
  if (o.fsr ? !fsr.Initialize(gpu.Device(), fsrLoader, runtime)
            : !ngx.Initialize(gpu.Device(), runtime.Directory(), o.outDir, o.verboseNgx) || !sr.Initialize(ngx, runtime)) {
    return 6;
  }
  const std::wstring prefix = o.fsr ? L"\\fsr_" : L"\\dlaa_";
  std::vector<double> gpuTimes;

  const D3D12_RESOURCE_STATES kRead = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
  ComPtr<ID3D12Resource> color = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16B16A16_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> output = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16B16A16_FLOAT,
                                                    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
  ComPtr<ID3D12Resource> depth = gpu.CreateTexture(width, height, DXGI_FORMAT_R32_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> motion = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  if (!color || !output || !depth || !motion) {
    Log("could not create the textures");
    return 5;
  }

  // The reference: an 8x8 grid of samples per pixel, no jitter, averaged in linear.
  const int grid = 8;
  auto reference = [&](int frame, synthetic::Path path = synthetic::Path::kDrive) {
    std::vector<float> sum(static_cast<size_t>(width) * height * 4, 0.0f);
    synthetic::Frame s;
    for (int gy = 0; gy < grid; ++gy) {
      for (int gx = 0; gx < grid; ++gx) {
        synthetic::Render(width, height, frame, (gx + 0.5f) / grid - 0.5f, (gy + 0.5f) / grid - 0.5f, &s, path);
        for (size_t i = 0; i < sum.size(); ++i) sum[i] += s.linear[i];
      }
    }
    for (float& v : sum) v /= static_cast<float>(grid * grid);
    return ToneMapped(sum);
  };

  std::vector<DlaaVariant> variants;
  if (o.signGiven) {
    variants.push_back({o.signX, o.signY, o.signX != 0.0f || o.signY != 0.0f, "given"});
  } else {
    variants = {{1, 1, true, "+x +y (expected)"}, {-1, -1, true, "-x -y"}, {1, -1, true, "+x -y"}, {-1, 1, true, "-x +y"},
                {2, 2, true, "2x scale"}, {0.5f, 0.5f, true, "0.5x scale"}, {0, 0, false, "no jitter"}};
    if (o.fsr) {
      for (const DlaaVariant& v : {DlaaVariant{1, 1, true, "motion -x -y", -1, -1}, DlaaVariant{1, 1, true, "motion +x -y", 1, -1},
                                   DlaaVariant{1, 1, true, "motion -x +y", -1, 1}, DlaaVariant{1, 1, true, "motion 2x", 2, 2},
                                   DlaaVariant{1, 1, true, "motion 0.5x", 0.5f, 0.5f}, DlaaVariant{1, 1, true, "motion zero", 0, 0}}) {
        variants.push_back(v);
      }
    }
  }
  const int last = o.frames;
  std::vector<uint16_t> halves;
  std::vector<uint16_t> motionHalves;
  bool ok = true;
  struct Result {
    double staticError[4] = {};
    double shimmer = 0.0;
    double sharpness = 0.0;
    double movingError[3] = {};
    double panError = 0.0;
  };
  std::vector<Result> results(variants.size());

  // Pass 0 the static camera, 1 the drive, 2 (FSR only) the pan.
  for (int moving = 0; moving < (o.fsr && !o.signGiven ? 3 : 2) && ok; ++moving) {
    const bool pan = moving == 2;
    const synthetic::Path path = pan ? synthetic::Path::kPan : synthetic::Path::kDrive;
    // References at the frames the errors are read at (the static camera has one).
    std::vector<int> checkpoints = moving ? std::vector<int>{8, 16, last} : std::vector<int>{1, 8, 16, last};
    if (pan) {
      checkpoints.clear();
      for (int f = std::min(17, last); f <= last; ++f) checkpoints.push_back(f);
    }
    std::vector<std::vector<float>> refs;
    for (size_t c = 0; c < (moving ? checkpoints.size() : 1); ++c) refs.push_back(reference(moving ? checkpoints[c] - 1 : 0, path));
    if (!moving) Save(o.outDir + prefix + L"reference.png", ToRgba8(refs[0], width, height));

    for (size_t v = 0; v < variants.size() && ok; ++v) {
      const DlaaVariant& variant = variants[v];
      // Changed motion vectors only count in the pan; changed jitter was judged before it.
      const bool motionVariant = variant.mx != 1.0f || variant.my != 1.0f;
      if (pan ? v != 0 && !motionVariant : motionVariant) continue;
      ID3D12GraphicsCommandList* list = gpu.Begin();
      const bool created = o.fsr ? fsr.CreateFeature(width, height, width, height, o.fsrVersion, false)
                                 : sr.CreateFeature(list, width, height, o.dlaaPreset);
      if (!gpu.SubmitAndWait() || !created) {
        Log("feature creation failed");
        return 7;
      }
      if (o.fsr && !moving && v == 0) {
        // AMD's own jitter sequence, against the Halton (2,3) one the game uses.
        const int count = fsr.JitterPhaseCount();
        float worst = 0.0f;
        for (int i = 0; i < count; ++i) {
          float ax = 0.0f, ay = 0.0f, hx = 0.0f, hy = 0.0f;
          if (!fsr.JitterOffset(i, count, &ax, &ay)) worst = 1.0f;
          synthetic::HaltonJitter(i, &hx, &hy);
          worst = std::max({worst, std::fabs(ax - hx), std::fabs(ay - hy)});
        }
        Log("FSR's jitter sequence at this scale: %d phases, largest difference from Halton (2,3) - 0.5: %.5f px", count, worst);
      }
      std::vector<float> previous;
      double shimmer = 0.0;
      int shimmerFrames = 0;
      size_t nextCheckpoint = 0;
      for (int f = 0; f < last && ok; ++f) {
        float jx = 0.0f, jy = 0.0f;
        if (variant.jitter) synthetic::HaltonJitter(f % o.phases, &jx, &jy);
        synthetic::Frame s;
        synthetic::Render(width, height, moving ? f : 0, jx, jy, &s, path);
        // Frame 0's motion is the move from frame -1; a still camera has none.
        if (!moving) std::fill(s.motion.begin(), s.motion.end(), 0.0f);

        list = gpu.Begin();
        for (ID3D12Resource* r : {color.Get(), depth.Get(), motion.Get()}) Gpu::Transition(list, r, kRead, D3D12_RESOURCE_STATE_COPY_DEST);
        halves.resize(s.linear.size());
        for (size_t i = 0; i < s.linear.size(); ++i) halves[i] = XMConvertFloatToHalf(s.linear[i]);
        gpu.Upload(color.Get(), halves.data(), 8);
        gpu.Upload(depth.Get(), s.depth.data(), 4);
        motionHalves.resize(s.motion.size());
        for (size_t i = 0; i < s.motion.size(); ++i) motionHalves[i] = XMConvertFloatToHalf(s.motion[i]);
        gpu.Upload(motion.Get(), motionHalves.data(), 4);
        for (ID3D12Resource* r : {color.Get(), depth.Get(), motion.Get()}) Gpu::Transition(list, r, D3D12_RESOURCE_STATE_COPY_DEST, kRead);
        if (!gpu.SubmitAndWait()) {
          Log("upload failed (device removed?)");
          return 8;
        }

        list = gpu.Begin();
        bool evaluated = false;
        if (o.fsr) {
          FsrSettings settings = o.fsrCamera;
          settings.reset = f == 0;
          settings.jitter[0] = jx * variant.sx;
          settings.jitter[1] = jy * variant.sy;
          settings.mvScale[0] = variant.mx;
          settings.mvScale[1] = variant.my;
          evaluated = fsr.Evaluate(list, {color.Get(), output.Get(), motion.Get(), depth.Get()}, settings);
        } else {
          SrSettings settings;
          settings.reset = f == 0;
          settings.jitter[0] = jx * variant.sx;
          settings.jitter[1] = jy * variant.sy;
          evaluated = sr.Evaluate(list, {color.Get(), output.Get(), motion.Get(), depth.Get()}, settings);
        }
        double gpuMs = -1.0;
        Gpu::Transition(list, output.Get(), D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE);
        std::vector<uint8_t> raw;
        if (!gpu.SubmitAndWait(&gpuMs) || !evaluated || !gpu.Readback(output.Get(), 8, &raw)) {
          Log("frame %d: evaluate or readback failed: %s", f, (o.fsr ? fsr.LastError() : sr.LastError()).c_str());
          ok = false;
          break;
        }
        if (gpuMs >= 0.0 && f != 0) gpuTimes.push_back(gpuMs);
        list = gpu.Begin();
        Gpu::Transition(list, output.Get(), D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
        gpu.SubmitAndWait();
        const uint16_t* h = reinterpret_cast<const uint16_t*>(raw.data());
        std::vector<float> out(static_cast<size_t>(width) * height * 4);
        for (size_t i = 0; i < out.size(); ++i) out[i] = XMConvertHalfToFloat(h[i]);
        out = ToneMapped(out);

        if (!moving && f >= last - 16 && !previous.empty()) {
          shimmer += MeanError(out, previous);
          ++shimmerFrames;
        }
        previous = out;
        if (nextCheckpoint < checkpoints.size() && f + 1 == checkpoints[nextCheckpoint]) {
          const double e = MeanError(out, refs[moving ? nextCheckpoint : 0]);
          if (pan) {
            results[v].panError += e / static_cast<double>(checkpoints.size());
          } else if (moving) {
            results[v].movingError[nextCheckpoint] = e;
          } else {
            results[v].staticError[nextCheckpoint] = e;
          }
          ++nextCheckpoint;
        }
        if (!moving && f == last - 1) results[v].sharpness = Gradient(out, width, height) / Gradient(refs[0], width, height);
        if (!moving && f == last - 1 && (v == 0 || v == 1 || !variant.jitter)) {
          Save(o.outDir + prefix + L"output_" + std::to_wstring(v) + L".png", ToRgba8(out, width, height));
          if (v == 0) Save(o.outDir + prefix + L"input_last.png", ToRgba8(ToneMapped(s.linear), width, height));
        }
      }
      if (!moving) results[v].shimmer = shimmerFrames ? shimmer / shimmerFrames : 0.0;
      sr.ReleaseFeature();
      fsr.ReleaseFeature();
    }
  }
  if (!ok) return 9;
  if (!gpuTimes.empty()) {
    std::sort(gpuTimes.begin(), gpuTimes.end());
    Log("evaluate GPU time at %ux%u over %zu frames: median %.2f ms, max %.2f ms", width, height, gpuTimes.size(),
        gpuTimes[gpuTimes.size() / 2], gpuTimes.back());
  }

  // The input alone: one sample per pixel at the centre, against the reference.
  synthetic::Frame single;
  synthetic::Render(width, height, 0, 0.0f, 0.0f, &single);
  const std::vector<float> staticRef = reference(0);
  Log("input without %s (one sample per pixel), static camera: error %.3f/255", o.fsr ? "FSR" : "DLAA", MeanError(ToneMapped(single.linear), staticRef));
  Log("%-18s | static: error after 1 / 8 / 16 / %d frames, shimmer, sharpness | moving: error after 8 / 16 / %d", "variant", last,
      last);
  for (size_t v = 0; v < variants.size(); ++v) {
    const Result& r = results[v];
    if (variants[v].mx != 1.0f || variants[v].my != 1.0f) continue;
    Log("%-18s | %6.3f %6.3f %6.3f %6.3f   %6.3f  %5.3f | %6.3f %6.3f %6.3f", variants[v].name, r.staticError[0], r.staticError[1],
        r.staticError[2], r.staticError[3], r.shimmer, r.sharpness, r.movingError[0], r.movingError[1], r.movingError[2]);
  }
  sr.Shutdown();
  ngx.Shutdown();
  fsr.Shutdown();
  if (o.signGiven) return 0;
  // The expected sign must beat the three other signs on the static error, the shimmer and the
  // moving error, and the other scales on the shimmer. (A smaller reported jitter blurs the
  // result a little, which a box-filtered reference can score as closer: the shimmer and the
  // sharpness tell the scales apart.)
  const Result& e = results[0];
  bool sign = true, scale = true;
  for (size_t v = 1; v <= 3; ++v) {
    sign = sign && e.staticError[3] < results[v].staticError[3] && e.shimmer < results[v].shimmer &&
           e.movingError[2] < results[v].movingError[2];
  }
  for (size_t v = 4; v <= 5; ++v) scale = scale && e.shimmer < results[v].shimmer;
  Log("jitter sign: +x +y %s; jitter scale: 1x %s", sign ? "is the best (as the protocol defines it)" : "is NOT the best",
      scale ? "shimmers least" : "does NOT shimmer least");
  // FSR: the protocol's motion vectors as they are must beat every changed sign and scale.
  bool motionBest = true;
  if (o.fsr) Log("slow pan, mean error from frame 17 on: %.3f with the motion vectors as they are", e.panError);
  for (size_t v = 7; v < variants.size(); ++v) {
    Log("  %-16s %.3f", variants[v].name, results[v].panError);
    motionBest = motionBest && e.panError < results[v].panError;
  }
  if (o.fsr) Log("motion vectors: previous minus current in pixels %s", motionBest ? "is the best (as the protocol defines it)" : "is NOT the best");
  return sign && scale && motionBest ? 0 : 10;
}

// The hardware adapter with the most dedicated memory: on a machine with an integrated GPU as well,
// the discrete one, whatever the enumeration order.
bool LargestAdapter(LUID* luid, std::wstring* name) {
  ComPtr<IDXGIFactory1> factory;
  if (FAILED(CreateDXGIFactory1(IID_PPV_ARGS(&factory)))) return false;
  SIZE_T best = 0;
  ComPtr<IDXGIAdapter1> adapter;
  for (UINT i = 0; factory->EnumAdapters1(i, &adapter) != DXGI_ERROR_NOT_FOUND; ++i, adapter.Reset()) {
    DXGI_ADAPTER_DESC1 desc = {};
    adapter->GetDesc1(&desc);
    if ((desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE) != 0 || desc.DedicatedVideoMemory <= best) continue;
    best = desc.DedicatedVideoMemory;
    *luid = desc.AdapterLuid;
    *name = desc.Description;
  }
  return best != 0;
}

// --postfx: the helper's post-FX on the synthetic scene, through PostFx::Record as the helper calls
// it (BYPASS + POSTFX: the composite writes the Output slot; with --feature fsr: litColor, then FSR on
// it, one FSR context for the whole run). Two camera paths of --frames frames each: a still camera
// (only the jitter moves, motion zero) and the drive. On the last frame of each the passes' textures
// are read back and compared with the scene's ground truth at that frame's jitter:
//   AO MAE, AO bias   |filtered AO - ray-traced visibility| and its signed mean over surface pixels;
//                     the reference uses --ao-rays cosine-weighted rays per pixel, max distance =
//                     the AO radius (synthetic::Extras). Screen-space AO cannot see what is off
//                     screen or hidden, so it never matches exactly; the limits catch a broken pass.
//                     Most of the street is open (visibility near 1), so the same two are also
//                     taken over the occluded pixels alone (reference below 0.8): corners, kerbs,
//                     contact under the spheres and the car (whose underside screen space cannot see);
//   normals           angle between the prepass normal and the true one: mean and 95th percentile;
//   NaN/Inf           in the composite target (and FSR's output);
//   sky               sky pixels (depth 1) of the composite target that differ from the input at
//                     all (bit-exact f16), and pixels whose alpha changed;
//   luminance         mean luminance change of the composite target over the input (AO only darkens);
//   GPU ms            per pass (Gpu::Mark): over the paths, from each one's third frame on (the GPU
//                     idles while the CPU traces the next frame, so its clocks are low), and warm:
//                     kWarmFrames more frames on the last inputs, back to back, averaged over the
//                     last kWarmFrames - 20.
// Then SSR alone on both paths, the ground marked as reflecting, at gloss 1 and strength 1 (close to a mirror, so that the scene's own
// mirror ray is a reference; synthetic::Extras::reflectionDistance), on the last frame:
//   found             of the upward-facing pixels whose mirror ray ends on something the camera also sees
//                     (screen space can find it), away from the screen's borders: how many got a weight;
//   error             of those, |luma - reference| / (luma + reference), mean: 0 = equal, 1 = unrelated;
//   false             pixels whose mirror ray meets nothing within the distance but which got a weight
//                     above 0.1 (reflections out of nowhere);
//   walls             pixels that do not face up (normal y < 0.85) but got any weight: must be 0;
//   shimmer           still camera only: mean |difference| of the lit image's luma between the last two
//                     frames where SSR has a weight, relative to the luma (the jitter alone: the input's);
// and the game's defaults (strength 0.5, gloss 0.3; or --ssr strength,gloss) once for the mean luminance change and a picture.
// Then GI alone on both paths, at strength 1 and 6 m rays, on the last frame. The reference is ray traced
// (synthetic::Extras::giRays) and counts only light from points the camera sees, as screen space does. Both
// are averaged over 16x16 pixels, over blocks of surface within 45 m, before the albedo is applied (giBlur):
//   energy            the sum of the GI's luma over the reference's;
//   error             the sum of |luma - reference| over the reference's sum;
//   red               of the blocks where the reference is clearly red (next to the red car): how many of the
//                     GI's are too;
//   shimmer           as for SSR;
// and once more at a game strength (--gi strength) for the mean luminance change and a picture.
// Then contact shadows alone at strength 1 on both paths, on the last frame. The reference is the ray towards
// the sun (synthetic::Extras::sunDistance). Over pixels that face the sun, within 35 m, not on an edge:
//   found             of those blocked within half the marched length by something the camera sees: how many are
//                     mostly shadowed;
//   false             of those with nothing in the way: how many are clearly shadowed all the same;
// and once at a game strength (--contact strength).
// Then sun shafts alone with a low sun ahead, partly behind the buildings. The reference is the same mean along
// the line to the sun, taken from the input with 256 steps per pixel on a coarse grid:
//   energy, error     the shafts' luma against it, as for GI (shafts0, before strength and distance);
//   near              the gain of surfaces within 5 m over those beyond 60 m: the player's car stays clear;
// at strength 1 and a game strength (--shafts strength). With the sun behind the camera or unknown the image must
// be the input, bit for bit, also for contact shadows with an unknown sun.
// Then one frame per debug view (AO, NORMALS, DEPTH, GI, SSR, SHAFTS, CONTACT) into Output.
// PNGs: postfx_<path>_input, _lit (tone mapped), _ao, _ao_truth, _ao_compare (truth | AO | diff x4),
// _normals, _normals_truth, _fsr_output (with FSR); postfx_debug_<view>.
// Exit code 10 when a metric is outside these limits:
constexpr double kMaxAoMae = 0.12;
constexpr double kMaxAoBias = 0.08;          // either sign
constexpr double kMaxOccludedAoMae = 0.25;
constexpr double kMaxOccludedAoBias = 0.20;  // either sign; positive = too open
constexpr double kMaxNormalMeanDeg = 6.0;
constexpr double kMaxNormalP95Deg = 25.0;
constexpr double kMaxLuminanceGain = 0.001;  // relative; AO must not brighten the image
constexpr double kMinLuminanceChange = -0.30;
constexpr double kMinSsrFound = 0.75;
constexpr double kMaxSsrError = 0.20;
constexpr double kMaxSsrFalse = 0.05;
constexpr double kMaxSsrShimmer = 0.02;        // above the input's
constexpr double kMaxSsrLuminanceChange = 0.05;  // either sign, the game's defaults
constexpr double kMinGiEnergy = 0.70;
constexpr double kMaxGiEnergy = 1.25;
constexpr double kMaxGiError = 0.30;
constexpr double kMinGiRed = 0.80;
constexpr double kMaxGiShimmer = 0.01;          // above the input's
constexpr double kMaxGiLuminanceChange = 0.06;  // at the game strength; GI only adds
constexpr double kMinContactFound = 0.75;
constexpr double kMaxContactFalse = 0.01;
constexpr double kMaxContactShimmer = 0.02;        // above the input's, at the game strength: a shadow of a few pixels moves with the jitter
constexpr double kMaxContactLuminanceLoss = 0.03;  // at the game strength; contact shadows only darken
constexpr double kMinShaftsEnergy = 0.85;
constexpr double kMaxShaftsEnergy = 1.15;
constexpr double kMaxShaftsError = 0.20;
constexpr double kMaxShaftsNear = 0.15;
constexpr double kMaxShaftsShimmer = 0.005;        // above the input's
constexpr double kMaxShaftsLuminanceChange = 0.08;  // at the game strength; shafts only add
constexpr int kWarmFrames = 120;
// --replay capture.dsfcap: post-FX on a frame from the game (src/capture.h), as if the camera stood still:
// the same inputs --frames times with no motion, so what needs motion (reprojection, ghosting) is not in it.
//   --effects 0x1f               which effects (DSF_DLSS5_FX_*), instead of the capture's
//   --param ao.1=3.0             one of FRAME_PARAMS' ao, gi, ssr, post, shafts, contact, by index 0..3; repeatable
// Several --replay are consecutive frames of a drive: they run once each, in order, with their own cameras, and the
// last one is compared with the same frame standing still (what ghosts, trails or has not settled is the difference).
// A capture without motion vectors gets the camera's, from its depth and matrices.
// PNGs: replay_input, replay_lit (tone mapped with one exposure, the input's mean to a middle grey), replay_diff
// (|lit - input| x4) and replay_<debug view>, and with several captures replay_move_<the same>. Also the GPU times and what the effects do to the luminance.
int RunReplay(const Options& o) {
  std::vector<Capture> frames(o.replay.size());
  for (size_t i = 0; i < frames.size(); ++i) {
    if (!LoadCapture(FullPath(o.replay[i]), &frames[i]) || frames[i].header.hasParams == 0 ||
        frames[i].header.width != frames[0].header.width || frames[i].header.height != frames[0].header.height) {
      Log("%ls: not a capture with a camera, or not the size of the first one", o.replay[i].c_str());
      return 2;
    }
  }
  Capture& c = frames.back();
  const uint32_t width = c.header.width, height = c.header.height;
  const size_t pixels = static_cast<size_t>(width) * height;
  DsfDlss5FrameParams params = c.params;
  if (o.effects >= 0) params.effects = static_cast<uint32_t>(o.effects);
  for (const auto& [name, value] : o.params) {
    const std::pair<const wchar_t*, float*> fields[] = {{L"ao", params.ao}, {L"gi", params.gi}, {L"ssr", params.ssr},
                                                        {L"post", params.post}, {L"shafts", params.shafts}, {L"contact", params.contact}};
    const size_t dot = name.find(L'.');
    const auto field = std::find_if(std::begin(fields), std::end(fields), [&](const auto& f) { return name.substr(0, dot) == f.first; });
    const int index = dot == std::wstring::npos ? -1 : _wtoi(name.c_str() + dot + 1);
    if (field == std::end(fields) || index < 0 || index > 3) {
      Log("--param %ls: no such parameter", name.c_str());
      return 2;
    }
    field->second[index] = value;
  }
  LUID luid = {};
  std::wstring adapterName;
  std::string error;
  Gpu gpu;
  PostFx postFx;
  if (!LargestAdapter(&luid, &adapterName) || !gpu.Create(luid, &error, true) || !postFx.Initialize(gpu.Device())) {
    Log("D3D12 or post-FX: %s %s", error.c_str(), postFx.LastError().c_str());
    return 5;
  }
  const D3D12_RESOURCE_STATES kRead = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
  const D3D12_RESOURCE_STATES kUav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
  const DXGI_FORMAT formats[3] = {DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R16G16_FLOAT};
  for (Capture& f : frames) {
    if (std::any_of(f.slots[2].begin(), f.slots[2].end(), [](uint8_t b) { return b != 0; })) continue;
    // Previous minus current position in pixels, y down, of the surface under each pixel.
    const float* z = reinterpret_cast<const float*>(f.slots[1].data());
    uint16_t* mv = reinterpret_cast<uint16_t*>(f.slots[2].data());
    const float* inverse = f.params.inv_view_proj;
    const float* previous = f.params.prev_view_proj;
    for (size_t i = 0; i < pixels; ++i) {
      const float px = static_cast<float>(i % width) + 0.5f, py = static_cast<float>(i / width) + 0.5f;
      const float clip[4] = {2.0f * px / width - 1.0f, 1.0f - 2.0f * py / height, z[i], 1.0f};
      float p[4] = {}, q[4] = {};
      for (int row = 0; row < 4; ++row) for (int k = 0; k < 4; ++k) p[row] += inverse[row * 4 + k] * clip[k];
      for (int row = 0; row < 4; ++row) for (int k = 0; k < 4; ++k) q[row] += previous[row * 4 + k] * p[k] / p[3];
      if (!(q[3] > 0.0f)) continue;
      mv[i * 2] = XMConvertFloatToHalf((q[0] / q[3] * 0.5f + 0.5f) * width - px);
      mv[i * 2 + 1] = XMConvertFloatToHalf((0.5f - q[1] / q[3] * 0.5f) * height - py);
    }
  }
  const std::vector<uint8_t> noMotion(c.slots[2].size(), 0);
  ComPtr<ID3D12Resource> slots[3];
  for (int i = 0; i < 3; ++i) {
    slots[i] = gpu.CreateTexture(width, height, formats[i], D3D12_RESOURCE_FLAG_NONE, kRead);
    if (!slots[i]) return 5;
  }
  auto upload = [&](const Capture& f, bool still) {
    ID3D12GraphicsCommandList* list = gpu.Begin();
    for (const auto& slot : slots) Gpu::Transition(list, slot.Get(), kRead, D3D12_RESOURCE_STATE_COPY_DEST);
    for (int i = 0; i < 3; ++i) gpu.Upload(slots[i].Get(), still && i == 2 ? noMotion.data() : f.slots[i].data(), kCaptureBytesPerPixel[i]);
    for (const auto& slot : slots) Gpu::Transition(list, slot.Get(), D3D12_RESOURCE_STATE_COPY_DEST, kRead);
    return gpu.SubmitAndWait();
  };
  ComPtr<ID3D12Resource> output = gpu.CreateTexture(width, height, formats[0], D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, kUav);
  if (!output || !postFx.Configure(gpu, width, height, {slots[0].Get(), slots[1].Get(), slots[2].Get(), output.Get()},
                                   (c.header.configFlags & DSF_DLSS5_CONFIG_DEPTH_INVERTED) != 0)) {
    Log("post-FX configure: %s", postFx.LastError().c_str());
    return 7;
  }
  uint64_t n = 0;
  std::map<std::string, double> times;
  // The last capture --frames times, or all of them once (moving); the image after the last one, linear.
  auto run = [&](uint32_t view, bool moving, std::vector<float>* image) {
    if (!moving && !upload(c, true)) return false;
    const int count = moving ? static_cast<int>(frames.size()) : o.frames;
    for (int f = 0; f < count; ++f) {
      if (moving && !upload(frames[f], false)) return false;
      const DsfDlss5FrameParams& camera = moving ? frames[f].params : c.params;
      std::memcpy(params.view_proj, camera.view_proj, sizeof(params.view_proj));
      std::memcpy(params.inv_view_proj, camera.inv_view_proj, sizeof(params.inv_view_proj));
      std::memcpy(params.prev_view_proj, moving ? camera.prev_view_proj : camera.view_proj, sizeof(params.prev_view_proj));
      std::memcpy(params.view, camera.view, sizeof(params.view));
      std::memcpy(params.proj, camera.proj, sizeof(params.proj));
      params.debug_view = view;
      params.frame = ++n;
      PostFxFrame frame;
      frame.params = &params;
      frame.frame = n;
      std::copy(c.header.jitter, c.header.jitter + 2, frame.jitter);
      std::copy(c.header.mvScale, c.header.mvScale + 2, frame.mvScale);
      frame.reset = f == 0;
      postFx.Record(gpu.Begin(), gpu, frame, PostFxTarget::kOutput);
      if (!gpu.SubmitAndWait()) return false;
      if (view == DSF_DLSS5_DEBUG_OFF && !moving && f >= o.frames / 2) {
        for (const Gpu::Span& span : gpu.Spans()) times[span.name] += span.ms / (o.frames - o.frames / 2);
      }
    }
    std::vector<uint8_t> raw;
    Gpu::Transition(gpu.Begin(), output.Get(), kUav, D3D12_RESOURCE_STATE_COPY_SOURCE);
    bool ok = gpu.SubmitAndWait() && gpu.Readback(output.Get(), 8, &raw);
    Gpu::Transition(gpu.Begin(), output.Get(), D3D12_RESOURCE_STATE_COPY_SOURCE, kUav);
    ok = gpu.SubmitAndWait() && ok;
    const uint16_t* halves = reinterpret_cast<const uint16_t*>(raw.data());
    image->resize(pixels * 4);
    for (size_t i = 0; i < image->size() && ok; ++i) (*image)[i] = XMConvertHalfToFloat(halves[i]);
    return ok;
  };
  std::vector<float> input(pixels * 4), lit;
  for (size_t i = 0; i < input.size(); ++i) input[i] = XMConvertHalfToFloat(reinterpret_cast<const uint16_t*>(c.slots[0].data())[i]);
  if (!run(DSF_DLSS5_DEBUG_OFF, false, &lit)) return 9;
  double logSum = 0.0, before = 0.0, after = 0.0;
  size_t nonFinite = 0;
  auto luma = [](const float* p) { return 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]; };
  for (size_t i = 0; i < pixels; ++i) {
    logSum += std::log(std::max(luma(&input[i * 4]), 1e-6));
    before += luma(&input[i * 4]);
    after += luma(&lit[i * 4]);
    nonFinite += !std::isfinite(lit[i * 4]) || !std::isfinite(lit[i * 4 + 1]) || !std::isfinite(lit[i * 4 + 2]);
  }
  const float exposure = static_cast<float>(0.18 / std::exp(logSum / static_cast<double>(pixels)));
  std::string line;
  for (const auto& [name, ms] : times) {
    char item[64];
    std::snprintf(item, sizeof(item), "%s%s %.3f", line.empty() ? "" : ", ", name.c_str(), ms);
    line += item;
  }
  size_t surfaces = 0, reflecting = 0, windows = 0;
  for (size_t i = 0; i < pixels; ++i) {
    if (reinterpret_cast<const float*>(c.slots[1].data())[i] >= 1.0f) continue;
    ++surfaces;
    reflecting += input[i * 4 + 3] < 0.0f;
    windows += input[i * 4 + 3] == 0.0f;
  }
  Log("scene alpha, of the surfaces: %.1f%% reflect, %.1f%% car windows", 100.0 * reflecting / std::max<size_t>(surfaces, 1),
      100.0 * windows / std::max<size_t>(surfaces, 1));
  Log("replay %ux%u, effects 0x%X, jitter %.3f %.3f, sun %s: mean luminance %+.2f%%, NaN/Inf %zu, shown with exposure %.3f", width, height,
      params.effects, c.header.jitter[0], c.header.jitter[1], params.sun_dir[3] > 0.5f ? "known" : "unknown", 100.0 * (after / before - 1.0),
      nonFinite, exposure);
  Log("ao %.2f %.2f %.2f %.0f; gi %.2f %.2f %.2f %.0f; ssr %.2f %.2f %.2f %.2f; post %.2f %.2f %.3f; shafts %.2f; contact %.2f", params.ao[0],
      params.ao[1], params.ao[2], params.ao[3], params.gi[0], params.gi[1], params.gi[2], params.gi[3], params.ssr[0], params.ssr[1],
      params.ssr[2], params.ssr[3], params.post[0], params.post[1], params.post[2], params.shafts[0], params.contact[0]);
  Log("GPU ms per pass: %s", line.c_str());
  auto exposed = [&](std::vector<float> image) {
    for (float& v : image) v *= exposure;
    return ToRgba8(ToneMapped(image), width, height);
  };
  const Rgba8Image inputImage = exposed(input), litImage = exposed(lit);
  Rgba8Image diff = litImage;
  for (size_t i = 0; i < diff.pixels.size(); ++i) {
    diff.pixels[i] = i % 4 == 3 ? 255 : static_cast<uint8_t>(std::min(255, 4 * std::abs(litImage.pixels[i] - inputImage.pixels[i])));
  }
  Save(o.outDir + L"\\replay_input.png", inputImage);
  Save(o.outDir + L"\\replay_lit.png", litImage);
  Save(o.outDir + L"\\replay_diff.png", diff);
  const std::pair<uint32_t, const wchar_t*> views[] = {{DSF_DLSS5_DEBUG_AO, L"ao"}, {DSF_DLSS5_DEBUG_NORMALS, L"normals"},
                                                       {DSF_DLSS5_DEBUG_GI, L"gi"}, {DSF_DLSS5_DEBUG_SSR, L"ssr"}};
  for (const auto& [view, name] : views) {
    std::vector<float> image, moved;
    if (!run(view, false, &image)) return 9;
    Save(o.outDir + L"\\replay_" + name + L".png", ToRgba8(image, width, height));
    if (frames.size() < 2) continue;
    if (!run(view, true, &moved)) return 9;
    Save(o.outDir + L"\\replay_move_" + name + L".png", ToRgba8(moved, width, height));
    double sum = 0.0, difference = 0.0;
    std::vector<float> each(pixels);
    for (size_t i = 0; i < pixels; ++i) {
      sum += luma(&image[i * 4]);
      each[i] = static_cast<float>(std::fabs(luma(&moved[i * 4]) - luma(&image[i * 4])));
      difference += each[i];
    }
    std::nth_element(each.begin(), each.begin() + pixels * 99 / 100, each.end());
    Log("%ls after %zu frames of the drive against standing still: mean difference %.4f (mean value %.4f), p99 %.4f", name, frames.size(),
        difference / static_cast<double>(pixels), sum / static_cast<double>(pixels), each[pixels * 99 / 100]);
  }
  if (frames.size() > 1) {
    std::vector<float> moved;
    if (!run(DSF_DLSS5_DEBUG_OFF, true, &moved)) return 9;
    Save(o.outDir + L"\\replay_move_lit.png", exposed(moved));
  }
  postFx.Shutdown();
  return nonFinite == 0 ? 0 : 10;
}

int RunPostFx(const Options& o, uint32_t width, uint32_t height) {
  // The scene and its reference AO are ray traced on every core; stay out of the way of whatever else runs.
  SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
  VerifiedRuntime fsrLoader, fsrUpscaler;  // before gpu: released last
  std::string error;
  if (o.fsr) {
    for (auto [r, spec] : {std::pair<VerifiedRuntime*, const RuntimeSpec*>{&fsrLoader, &kFsrLoaderRuntime},
                           std::pair<VerifiedRuntime*, const RuntimeSpec*>{&fsrUpscaler, &kFsrUpscalerRuntime}}) {
      if (!r->Verify(o.runtimeDir + L"\\" + spec->file, *spec, o.allowedSha256, &error)) {
        Log("runtime check failed: %s", error.c_str());
        return 3;
      }
      Log("runtime %ls: version %u.%u.%u.%u, sha256 %s", r->Path().c_str(), r->Version()[0], r->Version()[1], r->Version()[2],
          r->Version()[3], r->Sha256().c_str());
    }
  }
  LUID luid = {};
  std::wstring adapterName;
  Gpu gpu;
  if (!LargestAdapter(&luid, &adapterName) || !gpu.Create(luid, &error, true)) {
    Log("D3D12: %s", error.empty() ? "no hardware adapter" : error.c_str());
    return 5;
  }
  Log("adapter: %ls; post-FX%s at %ux%u, %d frames per camera path, AO %s resolution, %d reference rays per pixel",
      gpu.AdapterName().c_str(), o.fsr ? " + FSR" : "", width, height, o.frames, o.aoFullRes ? "full" : "half", o.aoRays);
  FsrD3D12 fsr;
  if (o.fsr && (!fsr.Initialize(gpu.Device(), fsrLoader, fsrUpscaler) || !fsr.CreateFeature(width, height, width, height, o.fsrVersion, false))) {
    Log("FSR: %s", fsr.LastError().c_str());
    return 6;
  }
  PostFx postFx;
  if (!postFx.Initialize(gpu.Device())) {
    Log("post-FX: %s", postFx.LastError().c_str());
    return 6;
  }

  const D3D12_RESOURCE_STATES kRead = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
  const D3D12_RESOURCE_STATES kUav = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
  // The slots as the helper gets them: only Output allows UAV access.
  ComPtr<ID3D12Resource> color = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16B16A16_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> output = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16B16A16_FLOAT,
                                                    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, kUav);
  ComPtr<ID3D12Resource> depth = gpu.CreateTexture(width, height, DXGI_FORMAT_R32_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> motion = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  if (!color || !output || !depth || !motion) {
    Log("could not create the textures");
    return 5;
  }
  if (!postFx.Configure(gpu, width, height, {color.Get(), depth.Get(), motion.Get(), output.Get()}, false)) {
    Log("post-FX configure: %s", postFx.LastError().c_str());
    return 7;
  }

  // Reads a texture back; it is in state before and is left there.
  auto readBack = [&](ID3D12Resource* texture, D3D12_RESOURCE_STATES before, uint32_t bytesPerPixel, std::vector<uint8_t>* raw) {
    Gpu::Transition(gpu.Begin(), texture, before, D3D12_RESOURCE_STATE_COPY_SOURCE);
    bool ok = gpu.SubmitAndWait() && gpu.Readback(texture, bytesPerPixel, raw);
    Gpu::Transition(gpu.Begin(), texture, D3D12_RESOURCE_STATE_COPY_SOURCE, before);
    return gpu.SubmitAndWait() && ok;
  };
  auto halvesToFloats = [](const std::vector<uint8_t>& raw) {
    const uint16_t* h = reinterpret_cast<const uint16_t*>(raw.data());
    std::vector<float> out(raw.size() / 2);
    for (size_t i = 0; i < out.size(); ++i) out[i] = XMConvertHalfToFloat(h[i]);
    return out;
  };
  auto luma = [](const float* c) { return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; };

  DsfDlss5FrameParams params = {};
  params.feature = DSF_DLSS5_FEATURE_FSR;
  params.effects = DSF_DLSS5_FX_AO;
  params.world_up[1] = 1.0f;
  params.world_up[3] = 1.0f;
  params.ao[0] = 1.0f;   // strength
  params.ao[1] = 1.5f;   // radius (m)
  params.ao[2] = 0.6f;   // sunlit protection, the game's default
  params.ao[3] = o.aoFullRes ? 1.0f : 0.0f;
  params.post[1] = o.relief;
  synthetic::Extras truth;
  truth.normals = true;
  truth.aoRays = o.aoRays;
  truth.aoRadius = params.ao[1];

  const size_t pixels = static_cast<size_t>(width) * height;
  std::vector<uint16_t> colorHalves(pixels * 4), motionHalves(pixels * 2);
  struct PassTime {
    const char* name;
    double ms;
    int frames;
  };
  std::vector<PassTime> passTimes, warmTimes;
  auto addTimes = [](std::vector<PassTime>* times, const std::vector<Gpu::Span>& spans) {
    for (const Gpu::Span& span : spans) {
      auto it = std::find_if(times->begin(), times->end(), [&](const PassTime& t) { return std::strcmp(t.name, span.name) == 0; });
      if (it == times->end()) it = times->insert(times->end(), PassTime{span.name, 0.0, 0});
      it->ms += span.ms;
      ++it->frames;
    }
  };
  uint64_t n = 0;  // FRAME numbers, increasing over the whole run as in the helper
  bool sunKnown = o.sunKnown;
  bool pass = true;
  auto check = [&](bool ok, const char* what) {
    if (!ok) Log("  FAIL: %s", what);
    pass = pass && ok;
  };

  // The scene's alpha (postfx_common.hlsli): 1 the game's surfaces, or everywhere a car window (0), or the ground a
  // mirror (-1, and 1 elsewhere). The last one needs the frame's normals.
  enum class Alpha { kPlain, kCarWindow, kMirrorGround } alpha = Alpha::kPlain;
  // Records one frame the way the helper's Frame does and submits it.
  auto runFrame = [&](const synthetic::Frame& s, const synthetic::CameraParams& cam, float jx, float jy, bool reset,
                      PostFxTarget target, bool withFsr, std::vector<Gpu::Span>* spans, bool upload = true) {
    std::memcpy(params.view_proj, cam.viewProj, sizeof(params.view_proj));
    std::memcpy(params.inv_view_proj, cam.invViewProj, sizeof(params.inv_view_proj));
    std::memcpy(params.prev_view_proj, cam.prevViewProj, sizeof(params.prev_view_proj));
    std::memcpy(params.view, cam.view, sizeof(params.view));
    std::memcpy(params.proj, cam.proj, sizeof(params.proj));
    for (int k = 0; k < 3; ++k) params.sun_dir[k] = cam.sunDir[k];
    params.sun_dir[3] = sunKnown ? 1.0f : 0.0f;
    params.frame = ++n;
    std::string why;
    if (!PostFx::ParamsUsable(params, &why)) {
      Log("FRAME_PARAMS not usable: %s", why.c_str());
      return false;
    }
    ID3D12GraphicsCommandList* list = nullptr;
    if (upload) {
      list = gpu.Begin();
      for (ID3D12Resource* r : {color.Get(), depth.Get(), motion.Get()}) Gpu::Transition(list, r, kRead, D3D12_RESOURCE_STATE_COPY_DEST);
      for (size_t i = 0; i < s.linear.size(); ++i) colorHalves[i] = XMConvertFloatToHalf(s.linear[i]);
      for (size_t i = 0; i < pixels && alpha != Alpha::kPlain; ++i) {
        const float* n3 = alpha == Alpha::kMirrorGround ? &s.normal[i * 3] : nullptr;
        const bool ground = n3 != nullptr && n3[0] * cam.view[1] + n3[1] * cam.view[5] + n3[2] * cam.view[9] > 0.85f;
        colorHalves[i * 4 + 3] = XMConvertFloatToHalf(ground ? -1.0f : n3 != nullptr ? 1.0f : 0.0f);
      }
      gpu.Upload(color.Get(), colorHalves.data(), 8);
      gpu.Upload(depth.Get(), s.depth.data(), 4);
      for (size_t i = 0; i < s.motion.size(); ++i) motionHalves[i] = XMConvertFloatToHalf(s.motion[i]);
      gpu.Upload(motion.Get(), motionHalves.data(), 4);
      for (ID3D12Resource* r : {color.Get(), depth.Get(), motion.Get()}) Gpu::Transition(list, r, D3D12_RESOURCE_STATE_COPY_DEST, kRead);
      if (!gpu.SubmitAndWait()) {
        Log("upload failed (device removed?)");
        return false;
      }
    }
    PostFxFrame frame;
    frame.params = &params;
    frame.frame = n;
    frame.jitter[0] = jx;
    frame.jitter[1] = jy;
    frame.reset = reset;
    list = gpu.Begin();
    postFx.Record(list, gpu, frame, target);
    bool evaluated = true;
    if (withFsr) {
      FsrSettings settings;
      settings.reset = reset;
      settings.jitter[0] = jx;
      settings.jitter[1] = jy;
      settings.cameraNear = params.proj[0];
      settings.cameraFar = params.proj[1];
      settings.fovY = 2.0f * std::atan(params.proj[3]);
      evaluated = fsr.Evaluate(list, {postFx.LitColor(), output.Get(), motion.Get(), depth.Get()}, settings);
    }
    if (!gpu.SubmitAndWait() || !evaluated) {
      Log("frame %llu: submission or FSR failed: %s", static_cast<unsigned long long>(n), fsr.LastError().c_str());
      return false;
    }
    if (spans != nullptr) *spans = gpu.Spans();
    return true;
  };

  const synthetic::Path path = synthetic::Path::kDrive;
  for (const bool moving : {false, true}) {
    const std::wstring prefix = o.outDir + (moving ? L"\\postfx_drive_" : L"\\postfx_static_");
    synthetic::Frame s;
    synthetic::CameraParams cam;
    const auto started = std::chrono::steady_clock::now();
    double renderSeconds = 0.0;
    for (int f = 0; f < o.frames; ++f) {
      float jx = 0.0f, jy = 0.0f;
      synthetic::HaltonJitter(f % 16, &jx, &jy);
      const bool last = f == o.frames - 1;
      const auto renderStart = std::chrono::steady_clock::now();
      synthetic::Render(width, height, moving ? f : 0, jx, jy, &s, path, last ? truth : synthetic::Extras());
      renderSeconds += std::chrono::duration<double>(std::chrono::steady_clock::now() - renderStart).count();
      if (!moving) std::fill(s.motion.begin(), s.motion.end(), 0.0f);
      synthetic::CameraParamsAt(width, height, moving ? f : 0, moving ? f - 1 : 0, path, &cam);
      std::vector<Gpu::Span> spans;
      if (!runFrame(s, cam, jx, jy, f == 0, o.fsr ? PostFxTarget::kLitColor : PostFxTarget::kOutput, o.fsr, &spans)) return 9;
      if (f >= 2) addTimes(&passTimes, spans);
    }
    Log("%s camera: %d frames in %.1f s (%.1f s ray tracing the scene and its reference)", moving ? "moving" : "still", o.frames,
        std::chrono::duration<double>(std::chrono::steady_clock::now() - started).count(), renderSeconds);

    // The last frame's textures.
    std::vector<uint8_t> aoRaw, normalRaw, targetRaw, fsrRaw;
    ID3D12Resource* target = o.fsr ? postFx.LitColor() : output.Get();
    if (!readBack(postFx.Texture(PostFxTexture::kAoFull), kRead, 2, &aoRaw) ||
        !readBack(postFx.Texture(PostFxTexture::kNormalDepth), kRead, 8, &normalRaw) ||
        !readBack(target, o.fsr ? kRead : kUav, 8, &targetRaw) || (o.fsr && !readBack(output.Get(), kUav, 8, &fsrRaw))) {
      Log("readback failed");
      return 8;
    }
    const uint16_t* aoUnorm = reinterpret_cast<const uint16_t*>(aoRaw.data());
    const std::vector<float> normals = halvesToFloats(normalRaw);
    const std::vector<float> lit = halvesToFloats(targetRaw);
    const uint16_t* litHalves = reinterpret_cast<const uint16_t*>(targetRaw.data());

    double aoAbs = 0.0, aoSigned = 0.0, occludedAbs = 0.0, occludedSigned = 0.0, lumaIn = 0.0, lumaOut = 0.0;
    size_t surface = 0, occluded = 0, skyChanged = 0, alphaChanged = 0, nonFinite = 0;
    std::vector<double> angles;
    angles.reserve(pixels);
    Rgba8Image aoImage{width, height, std::vector<uint8_t>(pixels * 4, 255)};
    Rgba8Image truthImage = aoImage, normalImage = aoImage, normalTruthImage = aoImage;
    for (size_t i = 0; i < pixels; ++i) {
      const float ao = aoUnorm[i] / 65535.0f;
      for (int k = 0; k < 3; ++k) {
        aoImage.pixels[i * 4 + k] = ToByte(ao);
        truthImage.pixels[i * 4 + k] = ToByte(s.ao[i]);
        normalImage.pixels[i * 4 + k] = ToByte(normals[i * 4 + k] * 0.5f + 0.5f);
        normalTruthImage.pixels[i * 4 + k] = ToByte(s.normal[i * 3 + k] * 0.5f + 0.5f);
      }
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(lit[i * 4 + k]);
      alphaChanged += litHalves[i * 4 + 3] != colorHalves[i * 4 + 3];
      lumaIn += luma(&s.linear[i * 4]);
      lumaOut += luma(&lit[i * 4]);
      if (s.depth[i] >= 1.0f) {
        skyChanged += std::memcmp(&litHalves[i * 4], &colorHalves[i * 4], 8) != 0;
        continue;
      }
      ++surface;
      aoAbs += std::fabs(ao - s.ao[i]);
      aoSigned += ao - s.ao[i];
      if (s.ao[i] < 0.8f) {
        ++occluded;
        occludedAbs += std::fabs(ao - s.ao[i]);
        occludedSigned += ao - s.ao[i];
      }
      const float* g = &normals[i * 4];
      const double length = std::sqrt(g[0] * g[0] + g[1] * g[1] + g[2] * g[2]);
      const double cosine = length > 0.0 ? (g[0] * s.normal[i * 3] + g[1] * s.normal[i * 3 + 1] + g[2] * s.normal[i * 3 + 2]) / length : -1.0;
      angles.push_back(std::acos(std::clamp(cosine, -1.0, 1.0)) * 57.29577951308232);
    }
    if (o.fsr) {
      for (const float v : halvesToFloats(fsrRaw)) nonFinite += !std::isfinite(v);
    }
    std::sort(angles.begin(), angles.end());
    double angleMean = 0.0;
    for (const double a : angles) angleMean += a;
    angleMean /= std::max<size_t>(angles.size(), 1);
    const double angleP95 = angles.empty() ? 0.0 : angles[std::min(angles.size() - 1, angles.size() * 95 / 100)];
    const double mae = aoAbs / std::max<size_t>(surface, 1);
    const double bias = aoSigned / std::max<size_t>(surface, 1);
    const double occludedMae = occludedAbs / std::max<size_t>(occluded, 1);
    const double occludedBias = occludedSigned / std::max<size_t>(occluded, 1);
    const double lumaChange = lumaIn > 0.0 ? lumaOut / lumaIn - 1.0 : 0.0;
    Log("%s camera, last frame (%zu surface pixels, %zu occluded): AO MAE %.4f, bias %+.4f; occluded MAE %.4f, bias %+.4f; "
        "normal error mean %.2f deg, p95 %.2f deg; NaN/Inf %zu; sky pixels changed %zu, alpha changed %zu; mean luminance %+.2f%%",
        moving ? "moving" : "still", surface, occluded, mae, bias, occludedMae, occludedBias, angleMean, angleP95, nonFinite, skyChanged,
        alphaChanged, 100.0 * lumaChange);
    check(mae <= kMaxAoMae, "AO MAE");
    check(std::fabs(bias) <= kMaxAoBias, "AO bias");
    check(occludedMae <= kMaxOccludedAoMae, "AO MAE where occluded");
    check(std::fabs(occludedBias) <= kMaxOccludedAoBias, "AO bias where occluded");
    check(angleMean <= kMaxNormalMeanDeg, "normal error mean");
    check(angleP95 <= kMaxNormalP95Deg, "normal error p95");
    check(nonFinite == 0, "no NaN or Inf");
    check(skyChanged == 0, "sky unchanged");
    check(alphaChanged == 0, "alpha unchanged");
    check(lumaChange <= kMaxLuminanceGain && lumaChange >= kMinLuminanceChange, "mean luminance change");
    Save(prefix + L"input.png", ToRgba8(ToneMapped(s.linear), width, height));
    Save(prefix + L"lit.png", ToRgba8(ToneMapped(lit), width, height));
    Save(prefix + L"ao.png", aoImage);
    Save(prefix + L"ao_truth.png", truthImage);
    Save(prefix + L"ao_compare.png", Compare(truthImage, aoImage));
    Save(prefix + L"normals.png", normalImage);
    Save(prefix + L"normals_truth.png", normalTruthImage);
    if (o.fsr) Save(prefix + L"fsr_output.png", ToRgba8(ToneMapped(halvesToFloats(fsrRaw)), width, height));
    if (moving) {
      // Warm timing, after the metrics: the last frame again and again, nothing for the CPU to do in between.
      for (int k = 0; k < kWarmFrames; ++k) {
        std::vector<Gpu::Span> spans;
        if (!runFrame(s, cam, 0.0f, 0.0f, false, o.fsr ? PostFxTarget::kLitColor : PostFxTarget::kOutput, o.fsr, &spans, false)) return 9;
        if (k >= 20) addTimes(&warmTimes, spans);
      }
    }
  }

  if (o.aoOnly) {
    std::string times;
    for (const PassTime& t : warmTimes) {
      char text[64];
      std::snprintf(text, sizeof(text), "%s%s %.3f", times.empty() ? "" : ", ", t.name, t.ms / std::max(t.frames, 1));
      times += text;
    }
    Log("GPU ms per pass, warm: %s", times.c_str());
    return pass ? 0 : 10;
  }

  // SSR alone, with the ground as the one reflecting surface: a mirror (against the reference), then the game's defaults.
  params.effects = DSF_DLSS5_FX_SSR;
  alpha = Alpha::kMirrorGround;
  params.post[1] = 0.0f;
  for (const int run : {0, 1, 2}) {
    const bool moving = run != 0;
    const bool defaults = run == 2;
    params.ssr[0] = defaults ? o.ssrStrength : 1.0f;
    params.ssr[1] = 60.0f;
    params.ssr[2] = defaults ? o.ssrGloss : 1.0f;
    synthetic::Extras mirror;
    mirror.normals = true;
    synthetic::Extras normals = mirror;
    mirror.reflectionDistance = 0.7f * params.ssr[1];  // beyond it SSR fades out
    synthetic::Frame s;
    synthetic::CameraParams cam;
    std::vector<uint8_t> raw;
    std::vector<float> before, beforeInput;
    for (int f = 0; f < o.frames; ++f) {
      float jx = 0.0f, jy = 0.0f;
      synthetic::HaltonJitter(f % 16, &jx, &jy);
      const bool last = f == o.frames - 1;
      synthetic::Render(width, height, moving ? f : 0, jx, jy, &s, path, last ? mirror : normals);
      if (!moving) std::fill(s.motion.begin(), s.motion.end(), 0.0f);
      synthetic::CameraParamsAt(width, height, moving ? f : 0, moving ? f - 1 : 0, path, &cam);
      std::vector<Gpu::Span> spans;
      if (!runFrame(s, cam, jx, jy, f == 0, PostFxTarget::kOutput, false, &spans)) return 9;
      if (f == o.frames - 2) {
        if (!readBack(output.Get(), kUav, 8, &raw)) return 8;
        before = halvesToFloats(raw);
        beforeInput = s.linear;
      }
    }
    std::vector<uint8_t> ssrRaw;
    if (!readBack(postFx.Texture(PostFxTexture::kSsrFull), kRead, 8, &ssrRaw) || !readBack(output.Get(), kUav, 8, &raw)) return 8;
    const std::vector<float> ssr = halvesToFloats(ssrRaw);
    const std::vector<float> lit = halvesToFloats(raw);
    size_t findable = 0, found = 0, empty = 0, invented = 0, walls = 0, nonFinite = 0, weighted = 0, skyChanged = 0;
    double error = 0.0, shimmer = 0.0, shimmerInput = 0.0, lumaIn = 0.0, lumaOut = 0.0;
    std::vector<float> shown(pixels * 4, 1.0f), reference(pixels * 4, 1.0f);
    const uint16_t* litHalves = reinterpret_cast<const uint16_t*>(raw.data());
    const float up[3] = {cam.view[1], cam.view[5], cam.view[9]};  // world +Y in view space
    for (size_t i = 0; i < pixels; ++i) {
      const float* r = &ssr[i * 4];
      const float* t = &s.reflection[i * 4];
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(r[k]) + !std::isfinite(lit[i * 4 + k]);
      for (int k = 0; k < 3; ++k) {
        shown[i * 4 + k] = r[3] > 0.0f ? r[k] : 0.0f;
        reference[i * 4 + k] = t[3] == 1.0f ? t[k] : 0.0f;
      }
      lumaIn += luma(&s.linear[i * 4]);
      lumaOut += luma(&lit[i * 4]);
      if (s.depth[i] >= 1.0f) {
        skyChanged += std::memcmp(&litHalves[i * 4], &colorHalves[i * 4], 8) != 0;
        continue;
      }
      const float* n3 = &s.normal[i * 3];
      const float facesUp = n3[0] * up[0] + n3[1] * up[1] + n3[2] * up[2];
      // A pixel on an edge takes the normal of either side.
      const size_t x = i % width, y = i / width;
      bool edge = x == 0 || y == 0 || x + 1 == width || y + 1 == height;
      for (const ptrdiff_t step : {ptrdiff_t{1}, ptrdiff_t{-1}, static_cast<ptrdiff_t>(width), -static_cast<ptrdiff_t>(width)}) {
        if (edge) break;
        const float* other = &s.normal[(i + step) * 3];
        edge = other[0] * n3[0] + other[1] * n3[1] + other[2] * n3[2] < 0.98f;
      }
      if (facesUp < 0.85f && !edge) walls += r[3] > 0.0f;
      if (facesUp > 0.99f && !edge) {
        if (t[3] == 1.0f) {
          ++findable;
          if (r[3] > 0.05f) {
            ++found;
            const double a = luma(r), b = luma(t);
            error += std::fabs(a - b) / std::max(a + b, 1e-6);
          }
        } else if (t[3] == 0.0f) {
          ++empty;
          invented += r[3] > 0.1f;
        }
      }
      if (r[3] > 0.02f) {
        ++weighted;
        shimmer += std::fabs(luma(&lit[i * 4]) - luma(&before[i * 4])) / std::max(luma(&lit[i * 4]), 1e-4);
        shimmerInput += std::fabs(luma(&s.linear[i * 4]) - luma(&beforeInput[i * 4])) / std::max(luma(&s.linear[i * 4]), 1e-4);
      }
    }
    const double foundPart = static_cast<double>(found) / std::max<size_t>(findable, 1);
    const double falsePart = static_cast<double>(invented) / std::max<size_t>(empty, 1);
    error /= std::max<size_t>(found, 1);
    shimmer /= std::max<size_t>(weighted, 1);
    shimmerInput /= std::max<size_t>(weighted, 1);
    const double lumaChange = lumaIn > 0.0 ? lumaOut / lumaIn - 1.0 : 0.0;
    Log("SSR, %s camera, strength %.1f, gloss %.1f: %zu pixels reflect; found %.1f%% of %zu, error %.3f; false %.2f%% of %zu; walls %zu; "
        "shimmer %.4f (input %.4f); NaN/Inf %zu; sky pixels changed %zu; mean luminance %+.2f%%",
        moving ? "moving" : "still", params.ssr[0], params.ssr[2], weighted, 100.0 * foundPart, findable, error, 100.0 * falsePart, empty, walls,
        shimmer, shimmerInput, nonFinite, skyChanged, 100.0 * lumaChange);
    check(nonFinite == 0, "SSR without NaN or Inf");
    check(skyChanged == 0, "SSR leaves the sky unchanged");
    check(walls == 0, "SSR only on surfaces that reflect");
    if (!defaults) {
      check(findable > 0 && foundPart >= kMinSsrFound, "SSR finds what is on screen");
      check(error <= kMaxSsrError, "SSR error against the mirror ray");
      check(falsePart <= kMaxSsrFalse, "SSR invents nothing");
    } else {
      check(std::fabs(lumaChange) <= kMaxSsrLuminanceChange, "SSR mean luminance change at the game's defaults");
    }
    if (!moving) check(shimmer <= shimmerInput + kMaxSsrShimmer, "SSR shimmer, still camera");
    const std::wstring prefix = o.outDir + (defaults ? L"\\postfx_ssr_defaults_" : moving ? L"\\postfx_ssr_drive_" : L"\\postfx_ssr_static_");
    Save(prefix + L"input.png", ToRgba8(ToneMapped(s.linear), width, height));
    Save(prefix + L"lit.png", ToRgba8(ToneMapped(lit), width, height));
    Save(prefix + L"reflection.png", ToRgba8(ToneMapped(shown), width, height));
    Save(prefix + L"reference.png", ToRgba8(ToneMapped(reference), width, height));
  }

  alpha = Alpha::kPlain;

  // GI alone: strength 1 against the reference, then the game strength.
  params.effects = DSF_DLSS5_FX_GI;
  for (const int run : {0, 1, 2}) {
    const bool moving = run != 0;
    const bool defaults = run == 2;
    params.gi[0] = defaults ? o.giStrength : 1.0f;
    params.gi[1] = 6.0f;
    params.gi[2] = 1.0f;
    params.gi[3] = o.giFullRes ? 1.0f : 0.0f;
    synthetic::Extras bounce;
    bounce.giRays = defaults ? 0 : 32;
    bounce.giDistance = 0.9f * params.gi[1];  // the middle of the fade
    synthetic::Frame s;
    synthetic::CameraParams cam;
    std::vector<uint8_t> raw, blurRaw, fullRaw;
    std::vector<float> before, beforeInput;
    for (int f = 0; f < o.frames; ++f) {
      float jx = 0.0f, jy = 0.0f;
      synthetic::HaltonJitter(f % 16, &jx, &jy);
      const bool last = f == o.frames - 1;
      synthetic::Render(width, height, moving ? f : 0, jx, jy, &s, path, last ? bounce : synthetic::Extras());
      if (!moving) std::fill(s.motion.begin(), s.motion.end(), 0.0f);
      synthetic::CameraParamsAt(width, height, moving ? f : 0, moving ? f - 1 : 0, path, &cam);
      if (!runFrame(s, cam, jx, jy, f == 0, PostFxTarget::kOutput, false, nullptr)) return 9;
      if (f == o.frames - 2) {
        if (!readBack(output.Get(), kUav, 8, &raw)) return 8;
        before = halvesToFloats(raw);
        beforeInput = s.linear;
      }
    }
    if (!readBack(postFx.Texture(PostFxTexture::kGiBlur), kRead, 8, &blurRaw) || !readBack(postFx.Texture(PostFxTexture::kGiFull), kRead, 8, &fullRaw) ||
        !readBack(output.Get(), kUav, 8, &raw)) {
      return 8;
    }
    const std::vector<float> blur = halvesToFloats(blurRaw);
    const std::vector<float> full = halvesToFloats(fullRaw);
    const std::vector<float> lit = halvesToFloats(raw);
    const uint16_t* litHalves = reinterpret_cast<const uint16_t*>(raw.data());
    size_t nonFinite = 0, skyChanged = 0, darker = 0, lighted = 0;
    double shimmer = 0.0, shimmerInput = 0.0, lumaIn = 0.0, lumaOut = 0.0;
    std::vector<float> shown(pixels * 4, 1.0f), reference(pixels * 4, 1.0f);
    for (size_t i = 0; i < pixels; ++i) {
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(full[i * 4 + k]) + !std::isfinite(lit[i * 4 + k]);
      const double in = luma(&s.linear[i * 4]), now = luma(&lit[i * 4]);
      lumaIn += in;
      lumaOut += now;
      if (s.depth[i] >= 1.0f) {
        skyChanged += std::memcmp(&litHalves[i * 4], &colorHalves[i * 4], 8) != 0;
        continue;
      }
      darker += now < in * 0.998 - 1e-4;
      if (luma(&full[i * 4]) * full[i * 4 + 3] > 0.01 * in) {
        ++lighted;
        shimmer += std::fabs(now - luma(&before[i * 4])) / std::max(now, 1e-4);
        shimmerInput += std::fabs(in - luma(&beforeInput[i * 4])) / std::max(in, 1e-4);
      }
    }
    shimmer /= std::max<size_t>(lighted, 1);
    shimmerInput /= std::max<size_t>(lighted, 1);
    const double lumaChange = lumaIn > 0.0 ? lumaOut / lumaIn - 1.0 : 0.0;
    Log("GI, %s camera, strength %.2f: %.1f%% of the pixels gain more than 1%%; darker %zu; shimmer %.4f (input %.4f); NaN/Inf %zu; "
        "sky pixels changed %zu; mean luminance %+.2f%%",
        moving ? "moving" : "still", params.gi[0], 100.0 * lighted / pixels, darker, shimmer, shimmerInput, nonFinite, skyChanged, 100.0 * lumaChange);
    check(nonFinite == 0, "GI without NaN or Inf");
    check(skyChanged == 0, "GI leaves the sky unchanged");
    check(darker == 0, "GI only adds light");
    check(lighted > pixels / 50, "GI reaches something");
    if (!moving) check(shimmer <= shimmerInput + kMaxGiShimmer, "GI shimmer, still camera");
    if (defaults) check(lumaChange >= 0.0 && lumaChange <= kMaxGiLuminanceChange, "GI mean luminance change at the game strength");
    if (!defaults) {
      double sum = 0.0, referenceSum = 0.0, difference = 0.0;
      size_t blocks = 0, red = 0, redFound = 0;
      const float maxZ = 45.0f, zNear = params.proj[0], zFar = params.proj[1];
      for (uint32_t by = 0; by + 16 <= height; by += 16) {
        for (uint32_t bx = 0; bx + 16 <= width; bx += 16) {
          double a[3] = {}, b[3] = {};
          bool usable = true;
          for (uint32_t y = by; y < by + 16 && usable; y += 2) {
            for (uint32_t x = bx; x < bx + 16; x += 2) {
              const size_t i = static_cast<size_t>(y) * width + x;
              const float d = s.depth[i];
              if (d >= 1.0f || zNear * zFar / (zFar - d * (zFar - zNear)) > maxZ) {
                usable = false;
                break;
              }
              const float* measured = &blur[(o.giFullRes ? i : static_cast<size_t>(y / 2) * width + x / 2) * 4];
              for (int k = 0; k < 3; ++k) {
                a[k] += measured[k] / 64.0;
                b[k] += s.gi[i * 4 + k] / 64.0;
              }
            }
          }
          if (!usable) continue;
          ++blocks;
          const double la = 0.2126 * a[0] + 0.7152 * a[1] + 0.0722 * a[2], lb = 0.2126 * b[0] + 0.7152 * b[1] + 0.0722 * b[2];
          sum += la;
          referenceSum += lb;
          difference += std::fabs(la - lb);
          if (b[0] > 1.7 * b[1] && b[0] > 1.7 * b[2] && b[0] > 0.005) {
            ++red;
            redFound += a[0] > 1.3 * a[1] && a[0] > 1.3 * a[2] && a[0] > 0.3 * b[0];
          }
          for (uint32_t y = by; y < by + 16; ++y) {
            for (uint32_t x = bx; x < bx + 16; ++x) {
              for (int k = 0; k < 3; ++k) {
                shown[(static_cast<size_t>(y) * width + x) * 4 + k] = static_cast<float>(a[k]);
                reference[(static_cast<size_t>(y) * width + x) * 4 + k] = static_cast<float>(b[k]);
              }
            }
          }
        }
      }
      const double energy = sum / std::max(referenceSum, 1e-9), error = difference / std::max(referenceSum, 1e-9);
      const double redPart = static_cast<double>(redFound) / std::max<size_t>(red, 1);
      Log("  against the reference over %zu blocks: energy %.3f, error %.3f; red %.1f%% of %zu", blocks, energy, error, 100.0 * redPart, red);
      check(energy >= kMinGiEnergy && energy <= kMaxGiEnergy, "GI energy against the reference");
      check(error <= kMaxGiError, "GI error against the reference");
      check(red > 0 && redPart >= kMinGiRed, "GI is red next to the red car");
    }
    const std::wstring prefix = o.outDir + (defaults ? L"\\postfx_gi_defaults_" : moving ? L"\\postfx_gi_drive_" : L"\\postfx_gi_static_");
    Save(prefix + L"input.png", ToRgba8(ToneMapped(s.linear), width, height));
    Save(prefix + L"lit.png", ToRgba8(ToneMapped(lit), width, height));
    if (!defaults) {
      std::vector<float> added(pixels * 4, 1.0f);
      for (size_t i = 0; i < pixels; ++i) {
        for (int k = 0; k < 3; ++k) added[i * 4 + k] = 4.0f * full[i * 4 + k] * full[i * 4 + 3];
      }
      Save(prefix + L"added.png", ToRgba8(ToneMapped(added), width, height));
      Save(prefix + L"light.png", ToRgba8(ToneMapped(shown), width, height));
      Save(prefix + L"reference.png", ToRgba8(ToneMapped(reference), width, height));
    }
    if (defaults) {
      // Warm timing with everything together, as in the game.
      params.effects = DSF_DLSS5_FX_AO | DSF_DLSS5_FX_GI | DSF_DLSS5_FX_SSR;
      std::vector<PassTime> bothTimes;
      for (int k = 0; k < kWarmFrames; ++k) {
        std::vector<Gpu::Span> spans;
        if (!runFrame(s, cam, 0.0f, 0.0f, false, PostFxTarget::kOutput, false, &spans, false)) return 9;
        if (k >= 20) addTimes(&bothTimes, spans);
      }
      double total = 0.0;
      std::string line;
      for (const PassTime& t : bothTimes) {
        const double ms = t.ms / std::max(t.frames, 1);
        total += ms;
        char item[64];
        std::snprintf(item, sizeof(item), "%s%s %.3f", line.empty() ? "" : ", ", t.name, ms);
        line += item;
      }
      Log("GPU ms per pass at %ux%u, AO + GI + SSR, warm: %s; total %.3f ms", width, height, line.c_str(), total);
    }
  }

  // The sun's effects, as the game sends them: AO and relief do not look at the sun.
  sunKnown = true;
  params.sun_color[0] = 1.0f;
  params.sun_color[1] = 0.95f;
  params.sun_color[2] = 0.85f;
  params.sun_color[3] = 1.0f;
  params.contact[1] = 0.8f;
  params.contact[2] = 0.4f;
  params.shafts[1] = 150.0f;
  params.shafts[2] = 0.5f;
  auto viewDepth = [&](float d) { return params.proj[0] * params.proj[1] / (params.proj[1] - d * (params.proj[1] - params.proj[0])); };
  // runs: 0 still and 1 moving at strength 1, 2 moving and 3 still at the game's strength.
  for (const bool shafts : {false, true}) {
    params.effects = shafts ? DSF_DLSS5_FX_SHAFTS : DSF_DLSS5_FX_CONTACT;
    if (shafts) synthetic::SetSunDirection(0.12f, 0.24f, 1.0f);
    const char* name = shafts ? "sun shafts" : "contact shadows";
    for (const int run : {3, 0, 1, 2}) {
      const bool moving = run == 1 || run == 2;
      const bool defaults = run >= 2;
      params.shafts[0] = defaults ? o.shaftsStrength : 1.0f;
      params.contact[0] = defaults ? o.contactStrength : 1.0f;
      synthetic::Extras truthSun;
      truthSun.normals = true;
      truthSun.sunDistance = shafts ? 0.0f : 1000.0f;
      synthetic::Frame s;
      synthetic::CameraParams cam;
      std::vector<uint8_t> raw, effectRaw;
      std::vector<float> before, beforeInput;
      for (int f = 0; f < o.frames; ++f) {
        float jx = 0.0f, jy = 0.0f;
        synthetic::HaltonJitter(f % 16, &jx, &jy);
        const bool last = f == o.frames - 1;
        synthetic::Render(width, height, moving ? f : 0, jx, jy, &s, path, last ? truthSun : synthetic::Extras());
        if (!moving) std::fill(s.motion.begin(), s.motion.end(), 0.0f);
        synthetic::CameraParamsAt(width, height, moving ? f : 0, moving ? f - 1 : 0, path, &cam);
        if (!runFrame(s, cam, jx, jy, f == 0, PostFxTarget::kOutput, false, nullptr)) return 9;
        if (f == o.frames - 2) {
          if (!readBack(output.Get(), kUav, 8, &raw)) return 8;
          before = halvesToFloats(raw);
          beforeInput = s.linear;
        }
      }
      if (!readBack(output.Get(), kUav, 8, &raw) ||
          !readBack(postFx.Texture(shafts ? PostFxTexture::kShafts0 : PostFxTexture::kContactFull), kRead, shafts ? 8 : 1, &effectRaw)) {
        return 8;
      }
      const std::vector<float> lit = halvesToFloats(raw);
      const uint16_t* litHalves = reinterpret_cast<const uint16_t*>(raw.data());
      const float sunView[3] = {cam.view[0] * cam.sunDir[0] + cam.view[1] * cam.sunDir[1] + cam.view[2] * cam.sunDir[2],
                                cam.view[4] * cam.sunDir[0] + cam.view[5] * cam.sunDir[1] + cam.view[6] * cam.sunDir[2],
                                cam.view[8] * cam.sunDir[0] + cam.view[9] * cam.sunDir[1] + cam.view[10] * cam.sunDir[2]};
      size_t nonFinite = 0, skyChanged = 0, wrongWay = 0, changed = 0, blocked = 0, found = 0, open = 0, invented = 0, nearPixels = 0, farPixels = 0;
      double shimmer = 0.0, shimmerInput = 0.0, lumaIn = 0.0, lumaOut = 0.0, nearGain = 0.0, farGain = 0.0;
      for (size_t i = 0; i < pixels; ++i) {
        for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(lit[i * 4 + k]);
        const double in = luma(&s.linear[i * 4]), now = luma(&lit[i * 4]);
        lumaIn += in;
        lumaOut += now;
        if (s.depth[i] >= 1.0f) {
          skyChanged += std::memcmp(&litHalves[i * 4], &colorHalves[i * 4], 8) != 0;
          continue;
        }
        wrongWay += shafts ? now < in * 0.998 - 1e-4 : now > in * 1.002 + 1e-4;
        if (std::fabs(now - in) > 0.01 * in) {
          ++changed;
          shimmer += std::fabs(now - luma(&before[i * 4])) / std::max(in, 1e-4);  // of the input: a full shadow is near 0
          shimmerInput += std::fabs(in - luma(&beforeInput[i * 4])) / std::max(in, 1e-4);
        }
        const float z = viewDepth(s.depth[i]);
        if (shafts) {
          if (z < 5.0f) {
            ++nearPixels;
            nearGain += now - in;
          } else if (z > 60.0f) {
            ++farPixels;
            farGain += now - in;
          }
          continue;
        }
        const size_t x = i % width, y = i / width;
        if (z > 35.0f || x < 3 || y < 3 || x + 3 >= width || y + 3 >= height) continue;
        const float* n3 = &s.normal[i * 3];
        if (n3[0] * sunView[0] + n3[1] * sunView[1] + n3[2] * sunView[2] < 0.25f) continue;
        bool edge = false;
        for (const ptrdiff_t step : {ptrdiff_t{2}, ptrdiff_t{-2}, 2 * static_cast<ptrdiff_t>(width), -2 * static_cast<ptrdiff_t>(width)}) {
          const float* other = &s.normal[(i + step) * 3];
          edge = edge || other[0] * n3[0] + other[1] * n3[1] + other[2] * n3[2] < 0.98f;
        }
        if (edge) continue;
        // The length that is marched: as far as 0.1 of the height reaches (postfx_d3d12.cpp, kContactMaxFraction).
        const float perMetre = 0.5f * height / params.proj[3] / z;
        const float length = std::min(params.contact[1], 0.1f * height / perMetre);
        const float visibility = effectRaw[i] / 255.0f;
        if (s.sun[i * 2] < 0.5f * length && s.sun[i * 2] > 0.04f && s.sun[i * 2 + 1] > 0.5f) {
          ++blocked;
          // The 3x3 filter softens the shadow's outermost pixels, which are a good part of a shadow this small.
          bool inside = true;
          for (int k = 0; k < 9; ++k) {
            const size_t q = (y + k / 3 - 1) * width + x + k % 3 - 1;
            inside = inside && s.sun[q * 2] < length;
          }
          found += visibility < (inside ? 0.5f : 0.8f);
        } else if (s.sun[i * 2] > 2.0f * params.contact[1]) {
          ++open;
          invented += visibility < 0.7f;
        }
      }
      shimmer /= std::max<size_t>(changed, 1);
      shimmerInput /= std::max<size_t>(changed, 1);
      const double lumaChange = lumaIn > 0.0 ? lumaOut / lumaIn - 1.0 : 0.0;
      Log("%s, %s camera, strength %.2f: %.1f%% of the pixels change by more than 1%%; %s %zu; shimmer %.4f (input %.4f); NaN/Inf %zu; "
          "sky pixels changed %zu; mean luminance %+.2f%%",
          name, moving ? "moving" : "still", shafts ? params.shafts[0] : params.contact[0], 100.0 * changed / pixels, shafts ? "darker" : "brighter",
          wrongWay, shimmer, shimmerInput, nonFinite, skyChanged, 100.0 * lumaChange);
      check(nonFinite == 0, "the sun's effects without NaN or Inf");
      check(skyChanged == 0, "the sun's effects leave the sky unchanged");
      check(wrongWay == 0, shafts ? "shafts only add light" : "contact shadows only darken");
      if (!moving && (defaults || shafts)) check(shimmer <= shimmerInput + (shafts ? kMaxShaftsShimmer : kMaxContactShimmer), "the sun's effects, shimmer, still camera");
      if (defaults && shafts) check(lumaChange >= 0.0 && lumaChange <= kMaxShaftsLuminanceChange, "shafts, mean luminance change at the game strength");
      if (defaults && !shafts) check(lumaChange <= 0.0 && lumaChange >= -kMaxContactLuminanceLoss, "contact shadows, mean luminance at the game strength");
      if (!defaults && !shafts) {
        const double foundPart = static_cast<double>(found) / std::max<size_t>(blocked, 1);
        const double falsePart = static_cast<double>(invented) / std::max<size_t>(open, 1);
        Log("  against the ray to the sun: found %.1f%% of %zu, false %.2f%% of %zu", 100.0 * foundPart, blocked, 100.0 * falsePart, open);
        check(blocked > 100 && foundPart >= kMinContactFound, "contact shadows find what is on screen");
        check(falsePart <= kMaxContactFalse, "contact shadows invent nothing");
      }
      if (shafts) {
        check(changed > pixels / 50, "shafts reach something");
        const double nearPart = nearGain / std::max<size_t>(nearPixels, 1) / std::max(farGain / std::max<size_t>(farPixels, 1), 1e-9);
        // The reference: the mean source along the line to the sun, from the input itself.
        const std::vector<float> measured = halvesToFloats(effectRaw);
        const uint32_t lowWidth = (width + 3) / 4;
        const double tanX = params.proj[2], tanY = params.proj[3];
        const double sunX = (0.5 + 0.5 * sunView[0] / (sunView[2] * tanX)) * width, sunY = (0.5 - 0.5 * sunView[1] / (sunView[2] * tanY)) * height;
        // What limits the sun's disc, as the shader does: 4 times the Karis mean of the 16x16 block.
        const uint32_t blocksX = (width + 15) / 16, blocksY = (height + 15) / 16;
        std::vector<double> blockSum(static_cast<size_t>(blocksX) * blocksY), blockWeight(blockSum.size());
        for (size_t i = 0; i < pixels; ++i) {
          const size_t b = i / width / 16 * blocksX + i % width / 16;
          const double l = luma(&s.linear[i * 4]), w = 1.0 / (1.0 + l);
          blockSum[b] += l * w;
          blockWeight[b] += w;
        }
        double sum = 0.0, referenceSum = 0.0, difference = 0.0;
        for (uint32_t y = 18; y < height; y += 32) {
          for (uint32_t x = 18; x < width; x += 32) {
            const double dx = sunX - x, dy = sunY - y;
            const double near2 = std::max(0.0, 1.0 - (dx * dx + dy * dy) / (static_cast<double>(height) * height));
            double mean = 0.0;
            int count = 0;
            for (int k = 0; k < 256; ++k) {
              const double qx = x + dx * k / 256.0, qy = y + dy * k / 256.0;
              if (qx < 0.0 || qy < 0.0 || qx >= width || qy >= height) continue;
              ++count;
              const size_t q = static_cast<size_t>(qy) * width + static_cast<size_t>(qx);
              if (s.depth[q] < 1.0f) continue;
              const double vx = (2.0 * qx / width - 1.0) * tanX, vy = (1.0 - 2.0 * qy / height) * tanY;
              const double cosine = (vx * sunView[0] + vy * sunView[1] + sunView[2]) / std::sqrt(vx * vx + vy * vy + 1.0);
              const size_t b = static_cast<size_t>(qy) / 16 * blocksX + static_cast<size_t>(qx) / 16;
              mean += std::min(luma(&s.linear[q * 4]), 4.0 * blockSum[b] / blockWeight[b]) * std::exp(-29.3 * (1.0 - cosine));
            }
            mean *= near2 * near2 / std::max(count, 1);
            const double value = luma(&measured[(static_cast<size_t>(y / 4) * lowWidth + x / 4) * 4]);
            sum += value;
            referenceSum += mean;
            difference += std::fabs(value - mean);
          }
        }
        const double energy = sum / std::max(referenceSum, 1e-9), error = difference / std::max(referenceSum, 1e-9);
        Log("  against the line to the sun at %.0f, %.0f: energy %.3f, error %.3f; gain within 5 m %.3f of that beyond 60 m", sunX, sunY, energy, error,
            nearPart);
        check(energy >= kMinShaftsEnergy && energy <= kMaxShaftsEnergy, "shafts, energy against the reference");
        check(error <= kMaxShaftsError, "shafts, error against the reference");
        check(nearPart <= kMaxShaftsNear, "shafts spare what is close");
      }
      const std::wstring prefix = o.outDir + (shafts ? L"\\postfx_shafts_" : L"\\postfx_contact_") + (defaults ? (moving ? L"defaults_" : L"defaults_static_") : moving ? L"drive_" : L"static_");
      Save(prefix + L"input.png", ToRgba8(ToneMapped(s.linear), width, height));
      Save(prefix + L"lit.png", ToRgba8(ToneMapped(lit), width, height));
      std::vector<float> shown(pixels * 4, 1.0f);
      for (size_t i = 0; i < pixels; ++i) {
        for (int k = 0; k < 3; ++k) shown[i * 4 + k] = shafts ? 4.0f * (lit[i * 4 + k] - s.linear[i * 4 + k]) : effectRaw[i] / 255.0f;
      }
      Save(prefix + L"effect.png", shafts ? ToRgba8(ToneMapped(shown), width, height) : ToRgba8(shown, width, height));
      if (defaults && moving && shafts) {
        // Warm timing with everything the game runs.
        params.effects = DSF_DLSS5_FX_AO | DSF_DLSS5_FX_GI | DSF_DLSS5_FX_SSR | DSF_DLSS5_FX_SHAFTS | DSF_DLSS5_FX_CONTACT;
        params.contact[0] = o.contactStrength;
        std::vector<PassTime> allTimes;
        for (int k = 0; k < kWarmFrames; ++k) {
          std::vector<Gpu::Span> spans;
          if (!runFrame(s, cam, 0.0f, 0.0f, false, PostFxTarget::kOutput, false, &spans, false)) return 9;
          if (k >= 20) addTimes(&allTimes, spans);
        }
        double total = 0.0;
        std::string line;
        for (const PassTime& t : allTimes) {
          const double ms = t.ms / std::max(t.frames, 1);
          total += ms;
          char item[64];
          std::snprintf(item, sizeof(item), "%s%s %.3f", line.empty() ? "" : ", ", t.name, ms);
          line += item;
        }
        Log("GPU ms per pass at %ux%u, AO + GI + SSR + shafts + contact, warm: %s; total %.3f ms", width, height, line.c_str(), total);
      }
    }
  }
  // Without a sun to show: the input, bit for bit.
  for (const int how : {0, 1}) {
    synthetic::Frame s;
    synthetic::CameraParams cam;
    if (how == 0) synthetic::SetSunDirection(0.1f, 0.3f, -1.0f);
    synthetic::Render(width, height, 0, 0.0f, 0.0f, &s, path);
    synthetic::CameraParamsAt(width, height, 0, 0, path, &cam);
    sunKnown = how == 0;
    params.effects = DSF_DLSS5_FX_SHAFTS | (how == 0 ? 0u : DSF_DLSS5_FX_CONTACT);
    std::vector<uint8_t> raw;
    if (!runFrame(s, cam, 0.0f, 0.0f, true, PostFxTarget::kOutput, false, nullptr) || !readBack(output.Get(), kUav, 8, &raw)) return 9;
    const bool same = raw.size() == colorHalves.size() * 2 && std::memcmp(raw.data(), colorHalves.data(), raw.size()) == 0;
    Log("%s: the image is %s", how == 0 ? "shafts with the sun behind the camera" : "shafts and contact shadows with an unknown sun",
        same ? "the input" : "CHANGED");
    check(same, "no sun, no change");
  }
  // Nothing reflects, and car windows have no depth of their own: every effect but the shafts leaves the image as it is.
  for (const bool window : {false, true}) {
    synthetic::SetSunDirection();
    synthetic::Frame s;
    synthetic::CameraParams cam;
    synthetic::Render(width, height, 0, 0.0f, 0.0f, &s, path);
    synthetic::CameraParamsAt(width, height, 0, 0, path, &cam);
    sunKnown = true;
    alpha = window ? Alpha::kCarWindow : Alpha::kPlain;
    params.effects = DSF_DLSS5_FX_SSR | (window ? DSF_DLSS5_FX_AO | DSF_DLSS5_FX_GI | DSF_DLSS5_FX_CONTACT : 0u);
    params.post[1] = window ? 1.2f : 0.0f;
    std::vector<uint8_t> raw;
    if (!runFrame(s, cam, 0.0f, 0.0f, true, PostFxTarget::kOutput, false, nullptr) || !readBack(output.Get(), kUav, 8, &raw)) return 9;
    const bool same = raw.size() == colorHalves.size() * 2 && std::memcmp(raw.data(), colorHalves.data(), raw.size()) == 0;
    Log("%s: the image is %s", window ? "every effect on car windows" : "reflections with nothing that reflects", same ? "the input" : "CHANGED");
    check(same, "surfaces without the effect keep their colour");
    alpha = Alpha::kPlain;
    params.post[1] = 0.0f;
  }
  // The known sun must not reach AO and relief unless it is meant to (sun_color[3] = 0).
  {
    synthetic::SetSunDirection();
    synthetic::Frame s;
    synthetic::CameraParams cam;
    synthetic::Render(width, height, 0, 0.0f, 0.0f, &s, path);
    synthetic::CameraParamsAt(width, height, 0, 0, path, &cam);
    params.effects = DSF_DLSS5_FX_AO;
    params.post[1] = 1.2f;
    std::vector<uint8_t> images[3];
    for (const int how : {0, 1, 2}) {
      sunKnown = how != 0;
      params.sun_color[3] = how == 2 ? 0.0f : 1.0f;
      const uint64_t keep = n;
      if (!runFrame(s, cam, 0.0f, 0.0f, true, PostFxTarget::kOutput, false, nullptr) || !readBack(output.Get(), kUav, 8, &images[how])) return 9;
      n = keep;  // the same noise for each
    }
    Log("AO and relief with a known sun: %s without SunRelief, %s with it", images[0] == images[1] ? "unchanged" : "CHANGED",
        images[0] == images[2] ? "UNCHANGED" : "changed");
    check(images[0] == images[1], "the sun leaves AO and relief alone");
    check(images[0] != images[2], "SunRelief reaches AO and relief");
  }
  params.sun_color[3] = 1.0f;
  params.effects = DSF_DLSS5_FX_AO;
  params.post[1] = o.relief;

  for (const bool warm : {false, true}) {
    double total = 0.0;
    std::string line;
    for (const PassTime& t : warm ? warmTimes : passTimes) {
      const double ms = t.ms / std::max(t.frames, 1);
      const bool rest = std::strcmp(t.name, "rest") == 0;
      if (!rest) total += ms;
      char item[64];
      std::snprintf(item, sizeof(item), "%s%s %.3f", line.empty() ? "" : ", ", rest ? (o.fsr ? "rest (FSR)" : "rest") : t.name, ms);
      line += item;
    }
    Log("GPU ms per pass at %ux%u, AO %s resolution, %s: %s; post-FX total %.3f ms", width, height, o.aoFullRes ? "full" : "half",
        warm ? "warm (back to back)" : "over the camera paths", line.c_str(), total);
  }

  // The debug views, into Output as with FRAME BYPASS, on the drive's first frame (a fresh history).
  const struct {
    uint32_t view;
    const wchar_t* name;
  } views[] = {{DSF_DLSS5_DEBUG_AO, L"ao"}, {DSF_DLSS5_DEBUG_NORMALS, L"normals"}, {DSF_DLSS5_DEBUG_DEPTH, L"depth"},
               {DSF_DLSS5_DEBUG_GI, L"gi"}, {DSF_DLSS5_DEBUG_SSR, L"ssr"},
               {DSF_DLSS5_DEBUG_SHAFTS, L"shafts"}, {DSF_DLSS5_DEBUG_CONTACT, L"contact"}};
  sunKnown = true;
  synthetic::SetSunDirection(0.12f, 0.24f, 1.0f);
  synthetic::Frame s;
  synthetic::CameraParams cam;
  synthetic::Extras normals;
  normals.normals = true;
  synthetic::Render(width, height, 0, 0.0f, 0.0f, &s, path, normals);
  synthetic::CameraParamsAt(width, height, 0, -1, path, &cam);
  for (const auto& v : views) {
    params.debug_view = v.view;
    alpha = v.view == DSF_DLSS5_DEBUG_SSR ? Alpha::kMirrorGround : Alpha::kPlain;
    std::vector<uint8_t> raw;
    if (!runFrame(s, cam, 0.0f, 0.0f, true, PostFxTarget::kOutput, false, nullptr) || !readBack(output.Get(), kUav, 8, &raw)) return 9;
    const std::vector<float> image = halvesToFloats(raw);
    size_t lit = 0, nonFinite = 0;
    for (size_t i = 0; i < pixels; ++i) {
      for (int k = 0; k < 3; ++k) {
        lit += image[i * 4 + k] != 0.0f;
        nonFinite += !std::isfinite(image[i * 4 + k]);
      }
    }
    Save(o.outDir + L"\\postfx_debug_" + v.name + L".png", ToRgba8(image, width, height));
    Log("debug view %ls: %zu non-zero channel values, %zu NaN/Inf", v.name, lit, nonFinite);
    check(nonFinite == 0, "debug view without NaN or Inf");
    check(lit != 0, "debug view shows something");
  }
  postFx.Shutdown();
  fsr.Shutdown();
  Log("post-FX metrics %s (limits: AO MAE <= %.2f, |bias| <= %.2f, where occluded <= %.2f and %.2f, normal error mean <= %.0f deg, "
      "p95 <= %.0f deg, no NaN/Inf, sky and alpha unchanged, mean luminance change %.0f%%..%+.1f%%)",
      pass ? "within their limits" : "OUTSIDE their limits", kMaxAoMae, kMaxAoBias, kMaxOccludedAoMae, kMaxOccludedAoBias, kMaxNormalMeanDeg,
      kMaxNormalP95Deg, 100.0 * kMinLuminanceChange, 100.0 * kMaxLuminanceGain);
  return pass ? 0 : 10;
}

}  // namespace

int wmain(int argc, wchar_t** argv) {
  // Same DLL search policy as the helper: System32 only for loads by name.
  SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS);
  Options o;
  o.fsrCamera.cameraNear = synthetic::kCameraNear;
  o.fsrCamera.cameraFar = synthetic::kCameraFar;
  o.fsrCamera.fovY = synthetic::kCameraFovY;
  if (!ParseArgs(argc, argv, &o)) {
    std::fprintf(stderr, "usage: see the comment at the top of offscreen_test.cpp\n");
    return 2;
  }
  o.runtimeDir = FullPath(o.runtimeDir);
  o.outDir = FullPath(o.outDir);
  CreateDirectoryW(o.outDir.c_str(), nullptr);
  OpenLogFile((o.outDir + L"\\offscreen_test.log").c_str());
  if (!o.replay.empty()) return RunReplay(o);
  if (o.postFx) return RunPostFx(o, o.width, o.height);
  if (o.dlaa || o.fsr) {
    if (o.frames < 16) {
      Log("--feature dlaa and fsr need --frames 16 or more");
      return 2;
    }
    // Small by default: the scene is ray traced on the CPU, 64 times per reference.
    return RunDlaa(o, o.sizeGiven ? o.width : 640, o.sizeGiven ? o.height : 360);
  }

  // 1. The runtime the user supplied must be a known (or explicitly allowed) NVIDIA-signed
  // public release. It stays locked until NGX has shut down.
  VerifiedRuntime runtime;
  std::string error;
  if (!runtime.Verify(o.runtimeDir + L"\\nvngx_dlssnr.dll", kDlssnrRuntime, o.allowedSha256, &error)) {
    Log("runtime check failed: %s", error.c_str());
    return 3;
  }
  Log("runtime %ls: version %u.%u.%u.%u, signer \"%ls\", %llu bytes, sha256 %s (%s)", runtime.Path().c_str(),
      runtime.Version()[0], runtime.Version()[1], runtime.Version()[2], runtime.Version()[3], runtime.Signer().c_str(),
      static_cast<unsigned long long>(runtime.Size()), runtime.Sha256().c_str(), runtime.Description());

  // 2. Inputs: a still image, or the synthetic scene.
  uint32_t width = o.width;
  uint32_t height = o.height;
  const bool hdrMode = !o.hdrPath.empty();
  const bool still = !o.colorPath.empty() || hdrMode;
  Inputs stillInputs;
  FloatImage hdr;
  if (hdrMode) {
    if (!LoadPfm(o.hdrPath, &hdr, &error) || hdr.channels != 3) {
      Log("%ls: %s (needs an RGB PFM)", o.hdrPath.c_str(), error.c_str());
      return 4;
    }
    width = hdr.width;
    height = hdr.height;
    const size_t n = static_cast<size_t>(width) * height;
    stillInputs.color.resize(n * 4);
    double sum[3] = {};
    float peak = 0.0f;
    for (size_t i = 0; i < n; ++i) {
      FastTonemap(&hdr.pixels[i * 3], o.exposure, &stillInputs.color[i * 4]);
      for (int c = 0; c < 3; ++c) {
        sum[c] += Sanitize(hdr.pixels[i * 3 + c]);
        peak = std::max(peak, Sanitize(hdr.pixels[i * 3 + c]));
      }
    }
    stillInputs.depth.assign(n, 0.5f);
    stillInputs.motion.assign(n * 2, 0.0f);
    o.jitter = false;
    Log("HDR input %ls, %ux%u, mean R %.4f G %.4f B %.4f, peak %.3f, exposure %.3f", o.hdrPath.c_str(), width, height, sum[0] / n,
        sum[1] / n, sum[2] / n, static_cast<double>(peak), static_cast<double>(o.exposure));
  } else if (still) {
    Rgba8Image color;
    if (!LoadImageRgba8(o.colorPath, &color, &error)) {
      Log("%ls: %s", o.colorPath.c_str(), error.c_str());
      return 4;
    }
    width = color.width;
    height = color.height;
    const size_t n = static_cast<size_t>(width) * height;
    stillInputs.color.resize(n * 4);
    for (size_t i = 0; i < n * 4; ++i) stillInputs.color[i] = color.pixels[i] / 255.0f;
    stillInputs.depth.assign(n, 0.5f);
    stillInputs.motion.assign(n * 2, 0.0f);
    if (!o.depthPath.empty()) {
      FloatImage depth;
      if (!LoadPfm(o.depthPath, &depth, &error) || depth.width != width || depth.height != height || depth.channels != 1) {
        Log("%ls: %s (needs a 1-channel PFM the size of the colour)", o.depthPath.c_str(), error.c_str());
        return 4;
      }
      stillInputs.depth = depth.pixels;
    }
    if (!o.mvPath.empty()) {
      FloatImage mv;
      if (!LoadPfm(o.mvPath, &mv, &error) || mv.width != width || mv.height != height || mv.channels != 3) {
        Log("%ls: %s (needs a 3-channel PFM the size of the colour)", o.mvPath.c_str(), error.c_str());
        return 4;
      }
      for (size_t i = 0; i < n; ++i) {
        stillInputs.motion[i * 2] = mv.pixels[i * 3];
        stillInputs.motion[i * 2 + 1] = mv.pixels[i * 3 + 1];
      }
    }
    o.jitter = false;
    Log("still input %ls, %ux%u", o.colorPath.c_str(), width, height);
  } else {
    Log("synthetic street scene, %ux%u, %d frames", width, height, o.frames);
  }

  // 3. D3D12 and NGX.
  Gpu gpu;
  if (!gpu.Create(LUID{}, &error)) {
    Log("D3D12: %s", error.c_str());
    return 5;
  }
  Log("adapter: %ls", gpu.AdapterName().c_str());
  NgxD3D12 ngx;
  NrD3D12 nr;
  if (!ngx.Initialize(gpu.Device(), runtime.Directory(), o.outDir, o.verboseNgx) || !nr.Initialize(ngx, runtime)) return 6;

  const DXGI_FORMAT colorFormat = o.f16Input ? DXGI_FORMAT_R16G16B16A16_FLOAT : DXGI_FORMAT_R8G8B8A8_UNORM;
  const D3D12_RESOURCE_STATES kRead = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
  ComPtr<ID3D12Resource> color = gpu.CreateTexture(width, height, colorFormat, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> output = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16B16A16_FLOAT,
                                                    D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
  ComPtr<ID3D12Resource> depth = gpu.CreateTexture(width, height, DXGI_FORMAT_R32_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> motion = gpu.CreateTexture(width, height, DXGI_FORMAT_R16G16_FLOAT, D3D12_RESOURCE_FLAG_NONE, kRead);
  ComPtr<ID3D12Resource> mask = gpu.CreateTexture(width, height, DXGI_FORMAT_R8G8B8A8_UNORM, D3D12_RESOURCE_FLAG_NONE, kRead);
  if (!color || !output || !depth || !motion || !mask) {
    Log("could not create the textures");
    return 5;
  }

  {
    ID3D12GraphicsCommandList* list = gpu.Begin();
    // The control mask is all ones (apply NR everywhere), as Remix clears it.
    std::vector<uint8_t> ones(static_cast<size_t>(width) * height * 4, 255);
    Gpu::Transition(list, mask.Get(), kRead, D3D12_RESOURCE_STATE_COPY_DEST);
    gpu.Upload(mask.Get(), ones.data(), 4);
    Gpu::Transition(list, mask.Get(), D3D12_RESOURCE_STATE_COPY_DEST, kRead);
    if (!nr.CreateFeature(list, width, height, 2 /* preset B, as Remix */) || !gpu.SubmitAndWait()) {
      Log("feature creation failed");
      return 7;
    }
  }

  Inputs frame;
  std::vector<uint8_t> colorBytes;
  std::vector<uint16_t> colorHalves, motionHalves;
  Rgba8Image firstInput, lastInput;
  std::vector<double> gpuTimes;
  std::vector<float> previousOutput;
  double stabilitySum = 0.0;
  int stabilityFrames = 0;
  int failures = 0;
  for (int f = 0; f < o.frames; ++f) {
    float jx = 0.0f, jy = 0.0f;
    if (o.jitter) synthetic::HaltonJitter(f % 32, &jx, &jy);
    if (still) {
      frame = stillInputs;
    } else {
      synthetic::Frame s;
      synthetic::Render(width, height, o.staticCamera ? 0 : f, jx, jy, &s);
      frame.color = std::move(s.color);
      frame.depth = std::move(s.depth);
      frame.motion = std::move(s.motion);
    }
    // Ablations: does the runtime use the guides at all?
    if (o.zeroMotion) std::fill(frame.motion.begin(), frame.motion.end(), 0.0f);
    if (o.flatDepth) std::fill(frame.depth.begin(), frame.depth.end(), 0.5f);
    if (f == 0) firstInput = ToRgba8(frame.color, width, height);
    if (f == o.frames - 1) lastInput = ToRgba8(frame.color, width, height);

    ID3D12GraphicsCommandList* list = gpu.Begin();
    for (ID3D12Resource* r : {color.Get(), depth.Get(), motion.Get()}) Gpu::Transition(list, r, kRead, D3D12_RESOURCE_STATE_COPY_DEST);
    if (o.f16Input) {
      colorHalves.resize(frame.color.size());
      for (size_t i = 0; i < frame.color.size(); ++i) colorHalves[i] = XMConvertFloatToHalf(frame.color[i]);
      gpu.Upload(color.Get(), colorHalves.data(), 8);
    } else {
      colorBytes.resize(frame.color.size());
      for (size_t i = 0; i < frame.color.size(); ++i) colorBytes[i] = ToByte(frame.color[i]);
      gpu.Upload(color.Get(), colorBytes.data(), 4);
    }
    gpu.Upload(depth.Get(), frame.depth.data(), 4);
    motionHalves.resize(frame.motion.size());
    for (size_t i = 0; i < frame.motion.size(); ++i) motionHalves[i] = XMConvertFloatToHalf(frame.motion[i]);
    gpu.Upload(motion.Get(), motionHalves.data(), 4);
    for (ID3D12Resource* r : {color.Get(), depth.Get(), motion.Get()}) Gpu::Transition(list, r, D3D12_RESOURCE_STATE_COPY_DEST, kRead);
    if (!gpu.SubmitAndWait()) {
      Log("upload failed (device removed?)");
      return 8;
    }

    NrSettings settings = o.nr;
    settings.reset = f == 0;
    settings.jitter[0] = jx * o.jitterScale;
    settings.jitter[1] = jy * o.jitterScale;
    list = gpu.Begin();
    bool ok = true;
    if (o.bypass) {
      // The round trip without DLSS 5: the colour input is copied to the output.
      Gpu::Transition(list, color.Get(), kRead, D3D12_RESOURCE_STATE_COPY_SOURCE);
      Gpu::Transition(list, output.Get(), D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_DEST);
      list->CopyResource(output.Get(), color.Get());
      Gpu::Transition(list, color.Get(), D3D12_RESOURCE_STATE_COPY_SOURCE, kRead);
      Gpu::Transition(list, output.Get(), D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
    } else {
      ok = nr.Evaluate(list, {color.Get(), output.Get(), motion.Get(), depth.Get(), mask.Get()}, settings);
    }
    double gpuMs = -1.0;
    if (!gpu.SubmitAndWait(&gpuMs) || !ok) {
      ++failures;
      Log("frame %d: evaluate failed: %s", f, nr.LastError().c_str());
      continue;
    }
    gpuTimes.push_back(gpuMs);

    if (o.saveEvery || o.stability || f == o.frames - 1) {
      list = gpu.Begin();
      Gpu::Transition(list, output.Get(), D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE);
      gpu.SubmitAndWait();
      std::vector<uint8_t> raw;
      if (!gpu.Readback(output.Get(), 8, &raw)) {
        Log("readback failed");
        return 8;
      }
      list = gpu.Begin();
      Gpu::Transition(list, output.Get(), D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
      gpu.SubmitAndWait();
      const uint16_t* halves = reinterpret_cast<const uint16_t*>(raw.data());
      std::vector<float> out(static_cast<size_t>(width) * height * 4);
      for (size_t i = 0; i < out.size(); ++i) out[i] = XMConvertHalfToFloat(halves[i]);
      if (o.stability && !previousOutput.empty() && f >= 8) {
        double sum = 0.0;
        for (size_t i = 0; i < out.size(); ++i) {
          if (i % 4 != 3) sum += std::fabs(out[i] - previousOutput[i]);
        }
        stabilitySum += sum / (static_cast<double>(width) * height * 3);
        ++stabilityFrames;
      }
      previousOutput = out;
      const Rgba8Image outImage = ToRgba8(out, width, height);
      const Rgba8Image inImage = ToRgba8(frame.color, width, height);
      wchar_t name[64];
      if (o.saveEvery) {
        swprintf_s(name, L"\\frame_%03d_output.png", f);
        Save(o.outDir + name, outImage);
      }
      if (f == o.frames - 1) {
        Save(o.outDir + L"\\input_last.png", inImage);
        Save(o.outDir + L"\\output_last.png", outImage);
        Save(o.outDir + L"\\compare_last.png", Compare(inImage, outImage));
        double sum = 0.0;
        int changed = 0;
        for (size_t i = 0; i < inImage.pixels.size(); i += 4) {
          int d = 0;
          for (int k = 0; k < 3; ++k) d = std::max(d, std::abs(int(outImage.pixels[i + k]) - int(inImage.pixels[i + k])));
          sum += d;
          changed += d > 8;
        }
        const double pixels = static_cast<double>(width) * height;
        Log("last frame: mean max-channel difference %.2f/255, %.1f%% of pixels changed by more than 8/255", sum / pixels,
            100.0 * changed / pixels);
        LogChannelDiff("last frame, DLSS 5 output against its input", out, frame.color, 4);
        if (hdrMode) {
          // Back to HDR, as the game's post chain would get it.
          const size_t n = static_cast<size_t>(width) * height;
          FloatImage back{width, height, 3, std::vector<float>(n * 3)};
          std::vector<float> again(n * 4);
          double relative = 0.0;
          for (size_t i = 0; i < n; ++i) {
            InverseTonemap(&out[i * 4], &hdr.pixels[i * 3], o.exposure, o.highlightRecovery, &back.pixels[i * 3]);
            FastTonemap(&back.pixels[i * 3], o.exposure, &again[i * 4]);
            for (int c = 0; c < 3; ++c) {
              const float h = Sanitize(hdr.pixels[i * 3 + c]);
              relative += std::fabs(back.pixels[i * 3 + c] - h) / std::max(h, 1e-3f);
            }
          }
          Log("HDR round trip: mean relative change of the HDR values %.4f", relative / (3.0 * n));
          LogChannelDiff("HDR round trip, tone-mapped again against the input", again, frame.color, 4);
          SavePfm(o.outDir + L"\\hdr_output.pfm", back, &error);
          Save(o.outDir + L"\\hdr_roundtrip.png", ToRgba8(again, width, height));
        }
      }
    }
  }
  Save(o.outDir + L"\\input_first.png", firstInput);

  if (!gpuTimes.empty()) {
    std::vector<double> sorted = gpuTimes;
    std::sort(sorted.begin(), sorted.end());
    Log("evaluate GPU time over %zu frames: median %.2f ms, max %.2f ms", sorted.size(), sorted[sorted.size() / 2], sorted.back());
  }
  if (stabilityFrames != 0) {
    Log("output stability: mean frame-to-frame change %.3f/255 over %d frames (jitter scale %.1f)",
        255.0 * stabilitySum / stabilityFrames, stabilityFrames, o.jitterScale);
  }
  Log("NGX mapped %ls", nr.LoadedRuntimePath().c_str());
  Log("%d/%d evaluates succeeded", o.frames - failures, o.frames);
  nr.Shutdown();
  ngx.Shutdown();
  return failures == 0 ? 0 : 9;
}
