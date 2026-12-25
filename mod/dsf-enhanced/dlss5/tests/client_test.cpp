// SPDX-License-Identifier: MIT
//
// dsf-dlss5-client-test (x86): stands in for the 32-bit game side. It starts the helper,
// shares D3D11 textures and fences with it, feeds the synthetic scene through the real
// protocol and writes the helper's output as PNG. No window, no game.
//
//   dsf-dlss5-client-test.exe --helper <dsf-dlss5-helper.exe> --runtime <dir> --out <dir>
//       [--frames N] [--width W --height H] [--host-creates] [--bypass] [--style 0..2]
//       [--feature nr|dlaa|fsr|both] [--preset N] [--robustness] [--postfx]
//
// --feature picks what runs (protocol version 2): DLSS 5 (nr, the default, needs
// nvngx_dlssnr.dll), DLAA (needs nvngx_dlss.dll; it gets the scene's linear values in f16), FSR
// (the same inputs, AMD's two DLLs, any GPU), or DLSS 5 and DLAA both over the one pipe, each with
// its own textures, fences and frame numbers, frame by frame. --preset sets CONFIGURE::preset (FSR:
// 3 or 4 asks for that version).
//
// --robustness then checks the failure paths: a repeated frame number, a frame whose
// fence_in never arrives (the helper must time out, reach fence_out and ask for a new
// CONFIGURE), a frame while unconfigured, a fresh CONFIGURE with frames after it, an unknown
// feature in FRAME and CONFIGURE, and a version 1 header. With one feature it also sends a
// FRAME for the other, unconfigured one.
//
// --postfx (implies --feature fsr) checks the post-FX protocol (FRAME_PARAMS, FRAME_POSTFX): the helper
// must announce DSF_DLSS5_CAP_FRAME_PARAMS; every frame then sends FRAME_PARAMS with the synthetic
// camera and asks for AO, GI and SSR. Afterwards, with AO alone, on a still camera with BYPASS + POSTFX (post-FX into Output, no
// FSR), the output read back as f16 must equal the input bit for bit on the sky and be darker where
// the ray-traced AO is dark; GI alone may only add light and SSR alone must change what reflects, neither the sky. FRAME_PARAMS for another frame or another feature must give the plain
// path (BYPASS: Output = Color exactly) with status OK, and FSR frames without matching FRAME_PARAMS
// must still run.
//
// Exit code 0 means every frame and check came back as expected and the output was written.

#include <windows.h>
#include <d3d11_4.h>
#include <dxgi1_6.h>
#include <wrl/client.h>
#include <DirectXPackedVector.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include "dsf_dlss5_pipe.h"
#include "../src/capture.h"
#include "../src/image_io.h"
#include "synthetic_scene.h"

using Microsoft::WRL::ComPtr;
using DirectX::PackedVector::XMConvertFloatToHalf;
using namespace dsf_dlss5;

namespace {

// Pipe timeouts on the game side. HELLO includes NGX start-up, which loads every feature.
constexpr DWORD kHelloTimeoutMs = 30000;
constexpr DWORD kConfigureTimeoutMs = 15000;
constexpr DWORD kFrameTimeoutMs = 5000;

struct Options {
  std::wstring helper = L"dlss5\\build\\x64\\dsf-dlss5-helper.exe";
  std::wstring runtime = L"out\\ngx";
  std::wstring outDir = L"out\\dlss5-client-test";
  int frames = 24;
  uint32_t width = 1280;
  uint32_t height = 720;
  bool hostCreates = false;
  bool bypass = false;
  bool robustness = false;
  bool postFx = false;
  uint32_t style = 0;
  int preset = -1;  // -1: each feature's default
  bool features[DSF_DLSS5_FEATURE_COUNT] = {true};
};

const char* FeatureName(uint32_t feature) {
  switch (feature) {
    case DSF_DLSS5_FEATURE_DLAA: return "DLAA";
    case DSF_DLSS5_FEATURE_FSR: return "FSR";
    default: return "DLSS 5";
  }
}

uint8_t ToByte(float v) { return static_cast<uint8_t>(std::lround(std::clamp(v, 0.0f, 1.0f) * 255.0f)); }

std::wstring FullPath(const std::wstring& path) {
  wchar_t buffer[MAX_PATH] = {};
  GetFullPathNameW(path.c_str(), MAX_PATH, buffer, nullptr);
  return buffer;
}

void Say(const char* format, ...) {
  va_list args;
  va_start(args, format);
  std::vprintf(format, args);
  va_end(args);
  std::printf("\n");
  std::fflush(stdout);
}

// This is a 32-bit process, and the driver's upload copies of 1440p frames take a lot of its address space.
unsigned long long FreeAddressSpaceMb() {
  MEMORYSTATUSEX status = {sizeof(status)};
  GlobalMemoryStatusEx(&status);
  return status.ullAvailVirtual >> 20;
}

HANDLE AsHandle(uint64_t value) { return reinterpret_cast<HANDLE>(static_cast<uintptr_t>(value)); }

HANDLE StartHelper(const Options& o, PROCESS_INFORMATION* pi) {
  // Hand the helper a handle to this process, so it needs no OpenProcess rights on us.
  HANDLE self = nullptr;
  DuplicateHandle(GetCurrentProcess(), GetCurrentProcess(), GetCurrentProcess(), &self, PROCESS_DUP_HANDLE | SYNCHRONIZE, TRUE, 0);
  std::wstring cmd = L"\"" + o.helper + L"\" --game-pid " + std::to_wstring(GetCurrentProcessId()) + L" --game-process " +
                     std::to_wstring(reinterpret_cast<uintptr_t>(self)) + L" --runtime \"" + o.runtime + L"\" --log \"" +
                     o.outDir + L"\\helper.log\"";

  SIZE_T attrSize = 0;
  InitializeProcThreadAttributeList(nullptr, 1, 0, &attrSize);
  std::vector<char> attrBuffer(attrSize);
  auto* attrs = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(attrBuffer.data());
  InitializeProcThreadAttributeList(attrs, 1, 0, &attrSize);
  UpdateProcThreadAttribute(attrs, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &self, sizeof(self), nullptr, nullptr);
  STARTUPINFOEXW si = {};
  si.StartupInfo.cb = sizeof(si);
  si.lpAttributeList = attrs;
  const BOOL ok = CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, TRUE, EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW,
                                 nullptr, nullptr, &si.StartupInfo, pi);
  DeleteProcThreadAttributeList(attrs);
  CloseHandle(self);
  if (!ok) {
    Say("could not start the helper (error %lu): %ls", GetLastError(), cmd.c_str());
    return INVALID_HANDLE_VALUE;
  }
  wchar_t name[128];
  swprintf_s(name, DSF_DLSS5_PIPE_FMT, GetCurrentProcessId());
  for (int attempt = 0; attempt < 200; ++attempt) {
    // Overlapped, so the pipe calls can time out.
    HANDLE pipe = CreateFileW(name, GENERIC_READ | GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, nullptr);
    if (pipe != INVALID_HANDLE_VALUE) return pipe;
    if (WaitForSingleObject(pi->hProcess, 0) == WAIT_OBJECT_0) break;
    Sleep(50);
  }
  Say("could not connect to the helper pipe");
  return INVALID_HANDLE_VALUE;
}

class Client {
 public:
  Client(const Options& o, ID3D11Device5* device, ID3D11DeviceContext4* context, HANDLE pipe, uint32_t feature)
      : o_(o), device_(device), context_(context), pipe_(pipe), feature_(feature) {}

  uint32_t Feature() const { return feature_; }
  bool Hdr() const { return feature_ != DSF_DLSS5_FEATURE_NR; }

  // Sends CONFIGURE and opens what the helper returns. Frame numbers restart at 1.
  bool Configure() {
    for (auto& t : textures_) t.Reset();
    fenceIn_.Reset();
    fenceOut_.Reset();
    // DLAA and FSR: linear HDR in and out.
    const DXGI_FORMAT colorFormat = Hdr() ? DXGI_FORMAT_R16G16B16A16_FLOAT : DXGI_FORMAT_R8G8B8A8_UNORM;
    const DXGI_FORMAT formats[DSF_DLSS5_SLOT_COUNT] = {colorFormat, colorFormat, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R16G16_FLOAT,
                                                      DXGI_FORMAT_UNKNOWN};
    DsfDlss5Configure configure = {};
    configure.width = o_.width;
    configure.height = o_.height;
    // K for DLAA, the best version for FSR, B (Remix) for DLSS 5
    const int defaultPreset = feature_ == DSF_DLSS5_FEATURE_DLAA ? 11 : feature_ == DSF_DLSS5_FEATURE_FSR ? 0 : 2;
    configure.preset = o_.preset >= 0 ? o_.preset : defaultPreset;
    configure.feature = feature_;
    for (int slot = 0; slot < DSF_DLSS5_SLOT_COUNT; ++slot) configure.formats[slot] = formats[slot];
    if (!o_.hostCreates) {
      configure.flags |= DSF_DLSS5_CONFIG_CLIENT_CREATES;
      for (int slot = 0; slot < DSF_DLSS5_SLOT_MASK; ++slot) {
        const UINT bind = D3D11_BIND_SHADER_RESOURCE | (slot == DSF_DLSS5_SLOT_OUTPUT ? D3D11_BIND_UNORDERED_ACCESS : 0);
        textures_[slot] = CreateShared(formats[slot], bind);
        configure.textures[slot] = textures_[slot] ? NtHandleOf(textures_[slot].Get()) : 0;
        if (configure.textures[slot] == 0) {
          Say("could not create shared texture %d", slot);
          return false;
        }
      }
    }
    DsfDlss5ConfigureAck ack;
    DsfDlss5Error error = {};
    const bool sent = PipeSend(pipe_, DSF_DLSS5_MSG_CONFIGURE, configure, kConfigureTimeoutMs) &&
                      PipeReceive(pipe_, DSF_DLSS5_MSG_CONFIGURE_ACK, &ack, kConfigureTimeoutMs, &error);
    // The helper duplicated our handles; ours are no longer needed.
    for (uint64_t handle : configure.textures) {
      if (handle != 0) CloseHandle(AsHandle(handle));
    }
    if (!sent) {
      Say("CONFIGURE failed on the pipe (error message: status %d, %s)", error.status, error.message);
      return false;
    }
    Say("configure %s: status %d, %s", FeatureName(feature_), ack.status, ack.message);
    if (ack.status != DSF_DLSS5_OK) return false;
    if (o_.hostCreates) {
      for (int slot = 0; slot < DSF_DLSS5_SLOT_MASK; ++slot) {
        const HRESULT hr = device_->OpenSharedResource1(AsHandle(ack.textures[slot]), IID_PPV_ARGS(&textures_[slot]));
        CloseHandle(AsHandle(ack.textures[slot]));
        if (FAILED(hr)) {
          Say("OpenSharedResource1 failed for helper-created slot %d: 0x%08lX", slot, static_cast<unsigned long>(hr));
          return false;
        }
      }
    }
    const bool fences = SUCCEEDED(device_->OpenSharedFence(AsHandle(ack.fence_in), IID_PPV_ARGS(&fenceIn_))) &&
                        SUCCEEDED(device_->OpenSharedFence(AsHandle(ack.fence_out), IID_PPV_ARGS(&fenceOut_)));
    CloseHandle(AsHandle(ack.fence_in));
    CloseHandle(AsHandle(ack.fence_out));
    if (!fences) {
      Say("OpenSharedFence failed");
      return false;
    }
    D3D11_TEXTURE2D_DESC stagingDesc = {};
    textures_[DSF_DLSS5_SLOT_OUTPUT]->GetDesc(&stagingDesc);
    stagingDesc.Usage = D3D11_USAGE_STAGING;
    stagingDesc.BindFlags = 0;
    stagingDesc.MiscFlags = 0;
    stagingDesc.CPUAccessFlags = D3D11_CPU_ACCESS_READ;
    staging_.Reset();
    device_->CreateTexture2D(&stagingDesc, nullptr, &staging_);
    return staging_ != nullptr;
  }

  // Converts a rendered frame to the texture formats (CPU work a game would not have).
  void Prepare(const synthetic::Frame& s) {
    colorBytes_.resize(s.color.size());
    for (size_t i = 0; i < colorBytes_.size(); ++i) colorBytes_[i] = ToByte(s.color[i]);
    if (Hdr()) {
      colorHalves_.resize(s.linear.size());
      for (size_t i = 0; i < colorHalves_.size(); ++i) colorHalves_[i] = XMConvertFloatToHalf(s.linear[i]);
    }
    depth_ = s.depth;
    motionHalves_.resize(s.motion.size());
    for (size_t i = 0; i < motionHalves_.size(); ++i) motionHalves_[i] = XMConvertFloatToHalf(s.motion[i]);
  }

  // Uploads the prepared inputs. signalIn=false leaves fence_in alone (a stalled game).
  void Upload(uint64_t n, bool signalIn) {
    const UINT pitch = o_.width * 4;
    if (Hdr()) {
      context_->UpdateSubresource(textures_[DSF_DLSS5_SLOT_COLOR].Get(), 0, nullptr, colorHalves_.data(), pitch * 2, 0);
    } else {
      context_->UpdateSubresource(textures_[DSF_DLSS5_SLOT_COLOR].Get(), 0, nullptr, colorBytes_.data(), pitch, 0);
    }
    context_->UpdateSubresource(textures_[DSF_DLSS5_SLOT_DEPTH].Get(), 0, nullptr, depth_.data(), pitch, 0);
    context_->UpdateSubresource(textures_[DSF_DLSS5_SLOT_MOTION].Get(), 0, nullptr, motionHalves_.data(), pitch, 0);
    if (signalIn) context_->Signal(fenceIn_.Get(), n);
    // The signal must reach the GPU before FRAME is sent (protocol: flush before FRAME).
    context_->Flush();
  }

  // Sends FRAME n and reads the ACK. False only when the pipe failed.
  bool Frame(uint64_t n, uint32_t extraFlags, float jx, float jy, DsfDlss5FrameAck* ack) {
    DsfDlss5Frame frame = {};
    frame.frame = n;
    frame.flags = DSF_DLSS5_FRAME_AUTO_MASK | DSF_DLSS5_FRAME_GPU_TIME | extraFlags | (o_.bypass ? DSF_DLSS5_FRAME_BYPASS : 0);
    frame.style = o_.style;
    frame.jitter[0] = jx;
    frame.jitter[1] = jy;
    frame.mv_scale[0] = frame.mv_scale[1] = 1.0f;
    frame.intensity = 1.0f;
    frame.tone_strength = 0.3f;
    frame.structure_strength = 0.7f;
    frame.skin_strength = 0.5f;
    frame.feature = feature_;
    DsfDlss5Error error = {};
    if (!PipeSend(pipe_, DSF_DLSS5_MSG_FRAME, frame, kFrameTimeoutMs) ||
        !PipeReceive(pipe_, DSF_DLSS5_MSG_FRAME_ACK, ack, kFrameTimeoutMs, &error)) {
      Say("FRAME %llu failed on the pipe (error %lu; message status %d, %s)", static_cast<unsigned long long>(n), GetLastError(),
          error.status, error.message);
      return false;
    }
    return true;
  }

  // After an OK ACK: wait on fence_out on the GPU and read Output back.
  bool ReadOutput(uint64_t n, Rgba8Image* out) {
    context_->Wait(fenceOut_.Get(), n);
    context_->CopyResource(staging_.Get(), textures_[DSF_DLSS5_SLOT_OUTPUT].Get());
    D3D11_MAPPED_SUBRESOURCE mapped = {};
    if (FAILED(context_->Map(staging_.Get(), 0, D3D11_MAP_READ, 0, &mapped))) return false;
    if (out != nullptr) {
      *out = {o_.width, o_.height, std::vector<uint8_t>(static_cast<size_t>(o_.width) * o_.height * 4)};
      for (uint32_t y = 0; y < o_.height; ++y) {
        const uint8_t* row = static_cast<uint8_t*>(mapped.pData) + y * mapped.RowPitch;
        uint8_t* dst = out->pixels.data() + static_cast<size_t>(y) * o_.width * 4;
        if (Hdr()) {
          // Linear HDR: through the scene's tone map, to compare with the colour input.
          const uint16_t* halves = reinterpret_cast<const uint16_t*>(row);
          for (uint32_t i = 0; i < o_.width * 4; ++i) {
            dst[i] = ToByte(synthetic::ToneMapValue(DirectX::PackedVector::XMConvertHalfToFloat(halves[i])));
          }
        } else {
          std::memcpy(dst, row, o_.width * 4);
        }
      }
      for (size_t i = 3; i < out->pixels.size(); i += 4) out->pixels[i] = 255;
    }
    context_->Unmap(staging_.Get(), 0);
    return true;
  }

  // After an OK ACK: Output as it is (f16 for DLAA and FSR), rows packed.
  bool ReadOutputRaw(uint64_t n, std::vector<uint16_t>* halves) {
    context_->Wait(fenceOut_.Get(), n);
    context_->CopyResource(staging_.Get(), textures_[DSF_DLSS5_SLOT_OUTPUT].Get());
    D3D11_MAPPED_SUBRESOURCE mapped = {};
    if (!Hdr() || FAILED(context_->Map(staging_.Get(), 0, D3D11_MAP_READ, 0, &mapped))) return false;
    halves->resize(static_cast<size_t>(o_.width) * o_.height * 4);
    for (uint32_t y = 0; y < o_.height; ++y) {
      std::memcpy(halves->data() + static_cast<size_t>(y) * o_.width * 4, static_cast<uint8_t*>(mapped.pData) + y * mapped.RowPitch,
                  o_.width * 8);
    }
    context_->Unmap(staging_.Get(), 0);
    return true;
  }

  // FRAME_PARAMS (no reply) for FRAME n of this feature, unless told otherwise.
  bool Params(uint64_t n, const synthetic::CameraParams& cam, uint32_t effects, uint32_t feature) {
    DsfDlss5FrameParams p = {};
    p.frame = n;
    p.feature = feature;
    p.effects = effects;
    std::memcpy(p.view_proj, cam.viewProj, sizeof(p.view_proj));
    std::memcpy(p.inv_view_proj, cam.invViewProj, sizeof(p.inv_view_proj));
    std::memcpy(p.prev_view_proj, cam.prevViewProj, sizeof(p.prev_view_proj));
    std::memcpy(p.view, cam.view, sizeof(p.view));
    std::memcpy(p.proj, cam.proj, sizeof(p.proj));
    p.world_up[1] = p.world_up[3] = 1.0f;
    // The game's defaults (src/postfx.inl): strength 1, radius 1.5 m, sunlit protection 0.6, half res.
    p.ao[0] = 1.0f;
    p.ao[1] = 1.5f;
    p.ao[2] = 0.6f;
    // And for SSR: strength 0.5, 60 m, gloss 0.3.
    p.ssr[0] = 0.5f;
    p.ssr[1] = 60.0f;
    p.ssr[2] = 0.3f;
    // GI at strength 1, 6 m rays, half res.
    p.gi[0] = 1.0f;
    p.gi[1] = 6.0f;
    p.gi[2] = 1.0f;
    // The sun's effects, as the game sends them.
    for (int k = 0; k < 3; ++k) p.sun_dir[k] = cam.sunDir[k];
    p.sun_dir[3] = sunCap_ ? 1.0f : 0.0f;
    p.sun_color[0] = p.sun_color[1] = p.sun_color[2] = p.sun_color[3] = 1.0f;
    p.shafts[0] = 1.0f;
    p.contact[0] = 1.0f;
    if (!PipeSendFrameParams(pipe_, p, sunCap_ ? DSF_DLSS5_CAP_SUN : 0u, kFrameTimeoutMs)) {
      Say("FRAME_PARAMS %llu failed on the pipe (error %lu)", static_cast<unsigned long long>(n), GetLastError());
      return false;
    }
    return true;
  }

  // Whether FRAME_PARAMS go out with the sun's fields, or at the size an older game sends.
  void SetSunCap(bool on) { sunCap_ = on; }

  uint64_t FenceOutValue() const { return fenceOut_ ? fenceOut_->GetCompletedValue() : 0; }
  const std::vector<uint8_t>& LastColor() const { return colorBytes_; }
  const std::vector<uint16_t>& LastColorHalves() const { return colorHalves_; }

 private:
  ComPtr<ID3D11Texture2D> CreateShared(DXGI_FORMAT format, UINT bind) {
    D3D11_TEXTURE2D_DESC desc = {};
    desc.Width = o_.width;
    desc.Height = o_.height;
    desc.MipLevels = 1;
    desc.ArraySize = 1;
    desc.Format = format;
    desc.SampleDesc.Count = 1;
    desc.Usage = D3D11_USAGE_DEFAULT;
    desc.BindFlags = bind;
    desc.MiscFlags = D3D11_RESOURCE_MISC_SHARED | D3D11_RESOURCE_MISC_SHARED_NTHANDLE;
    ComPtr<ID3D11Texture2D> texture;
    device_->CreateTexture2D(&desc, nullptr, &texture);
    return texture;
  }

  static uint64_t NtHandleOf(ID3D11Texture2D* texture) {
    ComPtr<IDXGIResource1> resource;
    HANDLE handle = nullptr;
    if (FAILED(texture->QueryInterface(IID_PPV_ARGS(&resource))) ||
        FAILED(resource->CreateSharedHandle(nullptr, DXGI_SHARED_RESOURCE_READ | DXGI_SHARED_RESOURCE_WRITE, nullptr, &handle))) {
      return 0;
    }
    return static_cast<uint64_t>(reinterpret_cast<uintptr_t>(handle));
  }

  const Options& o_;
  ID3D11Device5* device_;
  ID3D11DeviceContext4* context_;
  HANDLE pipe_;
  bool sunCap_ = true;
  uint32_t feature_;
  ComPtr<ID3D11Texture2D> textures_[DSF_DLSS5_SLOT_COUNT];
  ComPtr<ID3D11Texture2D> staging_;
  ComPtr<ID3D11Fence> fenceIn_, fenceOut_;
  std::vector<uint8_t> colorBytes_;
  std::vector<uint16_t> colorHalves_;
  std::vector<float> depth_;
  std::vector<uint16_t> motionHalves_;
};

bool Expect(bool condition, const char* what) {
  Say("%s: %s", condition ? "PASS" : "FAIL", what);
  return condition;
}

float HalfLuma(const uint16_t* h) {
  using DirectX::PackedVector::XMConvertHalfToFloat;
  return 0.2126f * XMConvertHalfToFloat(h[0]) + 0.7152f * XMConvertHalfToFloat(h[1]) + 0.0722f * XMConvertHalfToFloat(h[2]);
}

// --postfx, after the frames: see the comment at the top. *last is the last frame number
// sent, before and after.
bool PostFxChecks(const Options& o, Client& client, uint64_t* last) {
  const uint32_t w = o.width;
  const uint32_t h = o.height;
  // A still camera: the drive's first frame, no jitter, no motion, its camera its own previous one; the
  // reference AO marks where post-FX must darken.
  synthetic::Extras truth;
  truth.aoRays = 32;
  synthetic::Frame s;
  synthetic::Render(w, h, 0, 0.0f, 0.0f, &s, synthetic::Path::kDrive, truth);
  std::fill(s.motion.begin(), s.motion.end(), 0.0f);
  synthetic::CameraParams cam;
  synthetic::CameraParamsAt(w, h, 0, 0, synthetic::Path::kDrive, &cam);
  client.Prepare(s);
  const std::vector<uint16_t>& input = client.LastColorHalves();
  const uint32_t kBypassPostFx = DSF_DLSS5_FRAME_BYPASS | DSF_DLSS5_FRAME_POSTFX;
  const uint32_t fsr = client.Feature();
  uint64_t& n = *last;
  uint32_t effects = DSF_DLSS5_FX_AO;
  // Frame n + 1, after FRAME_PARAMS for frame n + 1 + paramsOffset of paramsFeature (none without
  // sendParams). Output into *out; false unless the ACK says OK.
  auto run = [&](bool sendParams, uint64_t paramsOffset, uint32_t paramsFeature, uint32_t flags, std::vector<uint16_t>* out) {
    ++n;
    client.Upload(n, true);
    if (sendParams && !client.Params(n + paramsOffset, cam, effects, paramsFeature)) return false;
    DsfDlss5FrameAck ack;
    if (!client.Frame(n, flags, 0.0f, 0.0f, &ack)) return false;
    if (ack.status != DSF_DLSS5_OK || ack.frame != n) {
      Say("  frame %llu: status %d", static_cast<unsigned long long>(n), ack.status);
      return false;
    }
    return client.ReadOutputRaw(n, out);
  };
  auto sameAsInput = [&](const std::vector<uint16_t>& out) { return out.size() == input.size() && out == input; };

  bool checks = true;
  std::vector<uint16_t> out;
  // Post-FX into Output, without FSR; eight frames so the AO history settles.
  bool ok = true;
  for (int f = 0; f < 8 && ok; ++f) ok = run(true, 0, fsr, kBypassPostFx | (f == 0 ? DSF_DLSS5_FRAME_RESET : 0), &out);
  checks &= Expect(ok, "8 frames with BYPASS + POSTFX");
  if (ok) {
    size_t sky = 0, skyChanged = 0, dark = 0, darker = 0, nonFinite = 0, changed = 0;
    double ratio = 0.0;
    for (size_t i = 0; i < static_cast<size_t>(w) * h; ++i) {
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(DirectX::PackedVector::XMConvertHalfToFloat(out[i * 4 + k]));
      const bool differs = std::memcmp(&out[i * 4], &input[i * 4], 8) != 0;
      changed += differs;
      if (s.depth[i] >= 1.0f) {
        ++sky;
        skyChanged += differs;
      } else if (s.ao[i] < 0.5f) {
        const float in = HalfLuma(&input[i * 4]);
        const float lit = HalfLuma(&out[i * 4]);
        if (in > 1e-4f) {
          ++dark;
          darker += lit < in * 0.99f;
          ratio += lit / in;
        }
      }
    }
    ratio /= std::max<size_t>(dark, 1);
    Say("  BYPASS + POSTFX: %zu pixels changed; sky %zu pixels, %zu changed; where the reference AO is below 0.5: %zu pixels, "
        "%.1f%% darker, mean luminance ratio %.3f; NaN/Inf %zu",
        changed, sky, skyChanged, dark, 100.0 * darker / std::max<size_t>(dark, 1), ratio, nonFinite);
    checks &= Expect(sky > 0 && skyChanged == 0, "the sky is bit for bit the input");
    checks &= Expect(dark > 0 && darker >= dark * 3 / 4 && ratio < 0.9, "darker where the reference AO is dark (3/4 of them, mean below 0.9)");
    checks &= Expect(nonFinite == 0, "no NaN or Inf in Output");
  }
  // GI alone, on the same frame: it adds light on surfaces and nothing in the sky.
  effects = DSF_DLSS5_FX_GI;
  ok = true;
  for (int f = 0; f < 8 && ok; ++f) ok = run(true, 0, fsr, kBypassPostFx | (f == 0 ? DSF_DLSS5_FRAME_RESET : 0), &out);
  checks &= Expect(ok, "8 frames with BYPASS + POSTFX, GI alone");
  if (ok) {
    size_t skyChanged = 0, brighter = 0, darker = 0, nonFinite = 0;
    for (size_t i = 0; i < static_cast<size_t>(w) * h; ++i) {
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(DirectX::PackedVector::XMConvertHalfToFloat(out[i * 4 + k]));
      skyChanged += s.depth[i] >= 1.0f && std::memcmp(&out[i * 4], &input[i * 4], 8) != 0;
      const float in = HalfLuma(&input[i * 4]);
      const float lit = HalfLuma(&out[i * 4]);
      brighter += lit > in * 1.01f;
      darker += lit < in * 0.998f - 1e-4f;
    }
    Say("  GI alone: %zu pixels brighter (%.1f%%), %zu darker, sky changed %zu, NaN/Inf %zu", brighter, 100.0 * brighter / (static_cast<double>(w) * h),
        darker, skyChanged, nonFinite);
    checks &= Expect(brighter > static_cast<size_t>(w) * h / 50 && darker == 0 && skyChanged == 0 && nonFinite == 0,
                     "GI adds light, not in the sky; no NaN or Inf");
  }
  // SSR alone, on the same frame with every surface marked as reflecting (alpha below 0): nothing in the sky changes.
  effects = DSF_DLSS5_FX_SSR;
  synthetic::Frame mirrors = s;
  for (size_t i = 3; i < mirrors.linear.size(); i += 4) mirrors.linear[i] = -1.0f;
  client.Prepare(mirrors);
  ok = true;
  for (int f = 0; f < 8 && ok; ++f) ok = run(true, 0, fsr, kBypassPostFx | (f == 0 ? DSF_DLSS5_FRAME_RESET : 0), &out);
  checks &= Expect(ok, "8 frames with BYPASS + POSTFX, SSR alone");
  if (ok) {
    size_t skyChanged = 0, changed = 0, nonFinite = 0;
    for (size_t i = 0; i < static_cast<size_t>(w) * h; ++i) {
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(DirectX::PackedVector::XMConvertHalfToFloat(out[i * 4 + k]));
      const bool differs = std::memcmp(&out[i * 4], &input[i * 4], 6) != 0;
      changed += differs;
      skyChanged += differs && s.depth[i] >= 1.0f;
    }
    Say("  SSR alone: %zu pixels changed (%.1f%%), sky %zu, NaN/Inf %zu", changed, 100.0 * changed / (static_cast<double>(w) * h), skyChanged, nonFinite);
    checks &= Expect(changed > static_cast<size_t>(w) * h / 20 && skyChanged == 0 && nonFinite == 0, "SSR changes what reflects, not the sky; no NaN or Inf");
  }
  client.Prepare(s);
  // The sun's effects: shafts (the sun ahead) only add, contact shadows only take away, and FRAME_PARAMS of
  // the size without the sun's fields are taken and give neither.
  for (const bool shafts : {true, false}) {
    synthetic::Frame sunFrame;
    if (shafts) synthetic::SetSunDirection(0.12f, 0.24f, 1.0f);
    synthetic::Render(w, h, 0, 0.0f, 0.0f, &sunFrame);
    synthetic::CameraParamsAt(w, h, 0, 0, synthetic::Path::kDrive, &cam);
    client.Prepare(sunFrame);
    effects = shafts ? DSF_DLSS5_FX_SHAFTS : DSF_DLSS5_FX_CONTACT;
    ok = run(true, 0, fsr, kBypassPostFx | DSF_DLSS5_FRAME_RESET, &out);
    size_t skyChanged = 0, changed = 0, wrongWay = 0, nonFinite = 0;
    for (size_t i = 0; ok && i < static_cast<size_t>(w) * h; ++i) {
      for (int k = 0; k < 4; ++k) nonFinite += !std::isfinite(DirectX::PackedVector::XMConvertHalfToFloat(out[i * 4 + k]));
      const bool differs = std::memcmp(&out[i * 4], &input[i * 4], 8) != 0;
      skyChanged += differs && sunFrame.depth[i] >= 1.0f;
      const float in = HalfLuma(&input[i * 4]);
      const float lit = HalfLuma(&out[i * 4]);
      changed += std::fabs(lit - in) > in * 0.01f;
      wrongWay += shafts ? lit < in * 0.998f - 1e-4f : lit > in * 1.002f + 1e-4f;
    }
    Say("  %s alone: %zu pixels changed, %zu the wrong way, sky %zu, NaN/Inf %zu", shafts ? "shafts" : "contact shadows", changed, wrongWay, skyChanged,
        nonFinite);
    checks &= Expect(ok && changed > (shafts ? static_cast<size_t>(w) * h / 50 : 100) && wrongWay == 0 && skyChanged == 0 && nonFinite == 0,
                     shafts ? "shafts add light, not in the sky; no NaN or Inf" : "contact shadows darken, not the sky; no NaN or Inf");
    client.SetSunCap(false);
    checks &= Expect(run(true, 0, fsr, kBypassPostFx, &out) && sameAsInput(out), "FRAME_PARAMS without the sun's fields: taken, Output = Color");
    client.SetSunCap(true);
    synthetic::SetSunDirection();
  }
  client.Prepare(s);
  synthetic::CameraParamsAt(w, h, 0, 0, synthetic::Path::kDrive, &cam);
  effects = DSF_DLSS5_FX_AO;
  // FRAME_PARAMS that do not belong to the FRAME: no post-FX, no error.
  checks &= Expect(run(true, 5, fsr, kBypassPostFx, &out) && sameAsInput(out), "FRAME_PARAMS for another frame: Output = Color, status OK");
  checks &= Expect(run(true, 0, DSF_DLSS5_FEATURE_NR, kBypassPostFx, &out) && sameAsInput(out),
                   "FRAME_PARAMS for another feature: Output = Color, status OK");
  checks &= Expect(run(false, 0, fsr, kBypassPostFx, &out) && sameAsInput(out), "POSTFX without FRAME_PARAMS: Output = Color, status OK");
  // FSR frames: POSTFX with the wrong FRAME_PARAMS (litColor gets a plain copy), and FRAME_PARAMS for
  // the camera only (no POSTFX).
  checks &= Expect(run(true, 5, fsr, DSF_DLSS5_FRAME_POSTFX, &out), "FSR with POSTFX and FRAME_PARAMS for another frame: status OK");
  checks &= Expect(run(true, 0, fsr, 0, &out), "FSR with FRAME_PARAMS and without POSTFX (camera only): status OK");
  // The capture: the frame's inputs in a file next to the helper's log, the frame itself as always.
  std::vector<uint16_t> captured;
  checks &= Expect(run(true, 0, fsr, kBypassPostFx | DSF_DLSS5_FRAME_CAPTURE, &captured), "a FRAME with CAPTURE: status OK");
  {
    const std::wstring dir = o.outDir + L"\\dsf_enhanced\\captures\\";
    wchar_t pattern[32];
    swprintf_s(pattern, L"*-%llu.dsfcap", static_cast<unsigned long long>(n));
    WIN32_FIND_DATAW found = {};
    const HANDLE search = FindFirstFileW((dir + pattern).c_str(), &found);
    Capture c;
    const bool read = search != INVALID_HANDLE_VALUE && LoadCapture(dir + found.cFileName, &c);
    if (search != INVALID_HANDLE_VALUE) FindClose(search);
    checks &= Expect(read && c.header.width == w && c.header.height == h && c.header.hasParams == 1 && c.params.frame == n &&
                         std::memcmp(c.params.view_proj, cam.viewProj, sizeof(cam.viewProj)) == 0,
                     "the capture has the frame's size and camera");
    checks &= Expect(read && c.slots[0].size() == input.size() * 2 && std::memcmp(c.slots[0].data(), input.data(), c.slots[0].size()) == 0 &&
                         std::memcmp(c.slots[1].data(), s.depth.data(), c.slots[1].size()) == 0,
                     "the capture's colour and depth are the game's, bit for bit");
  }
  // And post-FX come back with matching FRAME_PARAMS.
  checks &= Expect(run(true, 0, fsr, kBypassPostFx, &out) && !sameAsInput(out), "matching FRAME_PARAMS again: post-FX change Output");
  return checks;
}

}  // namespace

int wmain(int argc, wchar_t** argv) {
  // Same DLL search policy as the helper: System32 only for loads by name.
  SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS);
  Options o;
  for (int i = 1; i < argc; ++i) {
    const std::wstring a = argv[i];
    auto next = [&]() -> const wchar_t* { return i + 1 < argc ? argv[++i] : L""; };
    if (a == L"--helper") o.helper = next();
    else if (a == L"--runtime") o.runtime = next();
    else if (a == L"--out") o.outDir = next();
    else if (a == L"--frames") o.frames = _wtoi(next());
    else if (a == L"--width") o.width = static_cast<uint32_t>(_wtoi(next()));
    else if (a == L"--height") o.height = static_cast<uint32_t>(_wtoi(next()));
    else if (a == L"--host-creates") o.hostCreates = true;
    else if (a == L"--bypass") o.bypass = true;
    else if (a == L"--robustness") o.robustness = true;
    else if (a == L"--postfx") o.postFx = true;
    else if (a == L"--preset") o.preset = _wtoi(next());
    else if (a == L"--style") o.style = static_cast<uint32_t>(_wtoi(next()));
    else if (a == L"--feature") {
      const std::wstring f = next();
      o.features[DSF_DLSS5_FEATURE_NR] = f == L"nr" || f == L"both";
      o.features[DSF_DLSS5_FEATURE_DLAA] = f == L"dlaa" || f == L"both";
      o.features[DSF_DLSS5_FEATURE_FSR] = f == L"fsr";
    }
    else {
      Say("unknown argument: %ls", a.c_str());
      return 2;
    }
  }
  if (o.frames < 1) o.frames = 1;
  if (o.postFx) {
    // Post-FX run with the FSR feature only.
    for (bool& f : o.features) f = false;
    o.features[DSF_DLSS5_FEATURE_FSR] = true;
  }
  o.helper = FullPath(o.helper);
  o.runtime = FullPath(o.runtime);
  o.outDir = FullPath(o.outDir);
  CreateDirectoryW(o.outDir.c_str(), nullptr);
  Say("client: %u-bit process, %ux%u, %d frames, %s-created textures%s%s%s", static_cast<unsigned>(sizeof(void*) * 8), o.width,
      o.height, o.frames, o.hostCreates ? "helper" : "client", o.bypass ? ", bypass" : "", o.robustness ? ", robustness checks" : "",
      o.postFx ? ", post-FX" : "");

  // D3D11 on the NVIDIA adapter, as the game's DXVK/dgVoodoo device would be. FSR alone also runs
  // on the fastest other one.
  ComPtr<IDXGIFactory6> factory;
  CreateDXGIFactory1(IID_PPV_ARGS(&factory));
  ComPtr<IDXGIAdapter1> adapter;
  DXGI_ADAPTER_DESC1 adapterDesc = {};
  for (UINT i = 0; factory->EnumAdapters1(i, &adapter) != DXGI_ERROR_NOT_FOUND; ++i) {
    adapter->GetDesc1(&adapterDesc);
    if (adapterDesc.VendorId == 0x10DE) break;
    adapter.Reset();
  }
  const bool fsrOnly = o.features[DSF_DLSS5_FEATURE_FSR];
  // Without NVIDIA: the hardware adapter with the most dedicated memory, the discrete GPU on a machine
  // that also has an integrated one (whatever order the system lists them in).
  SIZE_T bestMemory = 0;
  ComPtr<IDXGIAdapter1> candidate;
  for (UINT i = 0; !adapter && fsrOnly && factory->EnumAdapters1(i, &candidate) != DXGI_ERROR_NOT_FOUND; ++i) {
    DXGI_ADAPTER_DESC1 desc = {};
    candidate->GetDesc1(&desc);
    if ((desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE) == 0 && desc.DedicatedVideoMemory > bestMemory) {
      bestMemory = desc.DedicatedVideoMemory;
      adapterDesc = desc;
    }
    candidate.Reset();
  }
  for (UINT i = 0; !adapter && bestMemory != 0 && factory->EnumAdapters1(i, &candidate) != DXGI_ERROR_NOT_FOUND; ++i) {
    DXGI_ADAPTER_DESC1 desc = {};
    candidate->GetDesc1(&desc);
    if (desc.AdapterLuid.LowPart == adapterDesc.AdapterLuid.LowPart && desc.AdapterLuid.HighPart == adapterDesc.AdapterLuid.HighPart) {
      adapter = candidate;
    }
    candidate.Reset();
  }
  if (!adapter) {
    Say(fsrOnly ? "no hardware adapter" : "no NVIDIA adapter");
    return 3;
  }
  Say("adapter %ls", adapterDesc.Description);
  ComPtr<ID3D11Device> device0;
  ComPtr<ID3D11DeviceContext> context0;
  const D3D_FEATURE_LEVEL level = D3D_FEATURE_LEVEL_11_1;
  if (FAILED(D3D11CreateDevice(adapter.Get(), D3D_DRIVER_TYPE_UNKNOWN, nullptr, 0, &level, 1, D3D11_SDK_VERSION, &device0, nullptr,
                               &context0))) {
    Say("D3D11CreateDevice failed");
    return 3;
  }
  ComPtr<ID3D11Device5> device;
  ComPtr<ID3D11DeviceContext4> context;
  device0.As(&device);
  context0.As(&context);
  if (!device || !context) {
    Say("D3D11.4 fences are not available");
    return 3;
  }

  PROCESS_INFORMATION pi = {};
  HANDLE pipe = StartHelper(o, &pi);
  if (pipe == INVALID_HANDLE_VALUE) return 4;

  DsfDlss5Hello hello = {GetCurrentProcessId(), DSF_DLSS5_API_D3D11, adapterDesc.AdapterLuid.LowPart, adapterDesc.AdapterLuid.HighPart};
  DsfDlss5HelloAck helloAck;
  if (!PipeSend(pipe, DSF_DLSS5_MSG_HELLO, hello, kHelloTimeoutMs) ||
      !PipeReceive(pipe, DSF_DLSS5_MSG_HELLO_ACK, &helloAck, kHelloTimeoutMs)) {
    Say("HELLO failed on the pipe");
    return 5;
  }
  Say("helper pid %u: status %d, %s; features 0x%X; DLSS 5 runtime %u.%u.%u.%u, DLAA runtime %u.%u.%u.%u", helloAck.helper_pid,
      helloAck.status, helloAck.message, helloAck.features, helloAck.runtime_version[0], helloAck.runtime_version[1],
      helloAck.runtime_version[2], helloAck.runtime_version[3], helloAck.dlaa_runtime_version[0], helloAck.dlaa_runtime_version[1],
      helloAck.dlaa_runtime_version[2], helloAck.dlaa_runtime_version[3]);
  if (helloAck.status != DSF_DLSS5_OK) return 5;
  bool checks = true;
  if (o.postFx) {
    Say("helper capabilities 0x%X", helloAck.capabilities);
    // Without the bit the game must not send FRAME_PARAMS (an older helper would drop the pipe).
    if (!Expect((helloAck.capabilities & DSF_DLSS5_CAP_FRAME_PARAMS) != 0, "HELLO_ACK announces DSF_DLSS5_CAP_FRAME_PARAMS")) return 5;
    if (!Expect((helloAck.capabilities & DSF_DLSS5_CAP_SUN) != 0, "HELLO_ACK announces DSF_DLSS5_CAP_SUN")) return 5;
  }

  // One client per feature, over the one pipe.
  std::vector<std::unique_ptr<Client>> clients;
  for (uint32_t f = 0; f < DSF_DLSS5_FEATURE_COUNT; ++f) {
    if (!o.features[f]) continue;
    if ((helloAck.features & DSF_DLSS5_FEATURE_BIT(f)) == 0) {
      Say("%s is not available", FeatureName(f));
      return 5;
    }
    clients.push_back(std::make_unique<Client>(o, device.Get(), context.Get(), pipe, f));
    if (!clients.back()->Configure()) return 6;
  }

  const uint32_t w = o.width;
  const uint32_t h = o.height;
  double totalMs[DSF_DLSS5_FEATURE_COUNT] = {}, maxMs[DSF_DLSS5_FEATURE_COUNT] = {}, gpuMsSum[DSF_DLSS5_FEATURE_COUNT] = {};
  int failures = 0;
  for (int f = 0; f < o.frames; ++f) {
    float jx = 0.0f, jy = 0.0f;
    synthetic::HaltonJitter(f % 32, &jx, &jy);
    synthetic::Frame s;
    synthetic::Render(w, h, f, jx, jy, &s);

    for (const auto& c : clients) {
      Client& client = *c;
      const uint32_t feature = client.Feature();
      client.Prepare(s);
      const auto start = std::chrono::steady_clock::now();
      const uint64_t n = static_cast<uint64_t>(f) + 1;
      client.Upload(n, true);
      if (o.postFx) {
        // The game sends FRAME_PARAMS right before the FRAME they describe.
        synthetic::CameraParams cam;
        synthetic::CameraParamsAt(w, h, f, f - 1, synthetic::Path::kDrive, &cam);
        if (!client.Params(n, cam, DSF_DLSS5_FX_AO | DSF_DLSS5_FX_GI | DSF_DLSS5_FX_SSR | DSF_DLSS5_FX_SHAFTS | DSF_DLSS5_FX_CONTACT, feature)) return 7;
      }
      DsfDlss5FrameAck ack;
      if (!client.Frame(n, (f == 0 ? DSF_DLSS5_FRAME_RESET : 0) | (o.postFx ? DSF_DLSS5_FRAME_POSTFX : 0), jx, jy, &ack)) return 7;
      // Check the ACK before queueing the GPU wait on fence_out (protocol rule).
      if (ack.status != DSF_DLSS5_OK || ack.frame != n || ack.feature != feature) {
        ++failures;
        Say("%s frame %llu: status %d, feature %u", FeatureName(feature), static_cast<unsigned long long>(n), ack.status, ack.feature);
        continue;
      }
      const bool last = f == o.frames - 1;
      Rgba8Image out;
      if (!client.ReadOutput(n, last ? &out : nullptr)) {
        Say("Map failed at frame %llu (device removed reason 0x%08lX; %llu MB of address space free)", static_cast<unsigned long long>(n),
            static_cast<unsigned long>(device->GetDeviceRemovedReason()), FreeAddressSpaceMb());
        return 7;
      }
      const double ms = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - start).count();
      totalMs[feature] += ms;
      maxMs[feature] = std::max(maxMs[feature], ms);
      gpuMsSum[feature] += ack.gpu_ms;
      if (last) {
        const wchar_t* const suffixes[DSF_DLSS5_FEATURE_COUNT] = {L"", L"_dlaa", L"_fsr"};
        const std::wstring suffix = suffixes[feature];
        Rgba8Image input{w, h, client.LastColor()};
        std::string error;
        SavePngRgba8(o.outDir + L"\\input_last.png", input, &error);
        SavePngRgba8(o.outDir + L"\\output_last" + suffix + L".png", out, &error);
        double sum = 0.0;
        for (size_t i = 0; i < out.pixels.size(); i += 4) {
          int d = 0;
          for (int k = 0; k < 3; ++k) d = std::max(d, std::abs(int(out.pixels[i + k]) - int(input.pixels[i + k])));
          sum += d;
        }
        Say("%s last frame: mean max-channel difference input vs output %.2f/255", FeatureName(feature), sum / (static_cast<double>(w) * h));
        Say("wrote %ls\\output_last%ls.png", o.outDir.c_str(), suffix.c_str());
      }
    }
  }
  for (const auto& c : clients) {
    const uint32_t feature = c->Feature();
    Say("%s round trip (upload + helper + copy back) per frame: mean %.2f ms, max %.2f ms; helper GPU time mean %.2f ms",
        FeatureName(feature), totalMs[feature] / o.frames, maxMs[feature], gpuMsSum[feature] / o.frames);
  }
  Say("%llu MB of address space free", FreeAddressSpaceMb());
  Say("%d/%d frames OK", o.frames * static_cast<int>(clients.size()) - failures, o.frames * static_cast<int>(clients.size()));

  uint64_t last = static_cast<uint64_t>(o.frames);
  if (o.postFx) checks &= PostFxChecks(o, *clients.front(), &last);
  if (o.robustness) {
    Client& client = *clients.front();
    synthetic::Frame s;
    synthetic::Render(w, h, 0, 0.0f, 0.0f, &s);
    client.Prepare(s);
    DsfDlss5FrameAck ack;

    // A repeated frame number must be refused without touching the fences.
    checks &= client.Frame(last, 0, 0, 0, &ack) && Expect(ack.status == DSF_DLSS5_ERR_PROTOCOL, "repeated frame number -> ERR_PROTOCOL");
    checks &= client.Frame(0, 0, 0, 0, &ack) && Expect(ack.status == DSF_DLSS5_ERR_PROTOCOL, "frame number 0 -> ERR_PROTOCOL");

    // A frame whose fence_in never arrives: the helper must time out, reach fence_out = n
    // itself and drop the configuration.
    const uint64_t stalled = last + 1;
    client.Upload(stalled, false);
    const auto start = std::chrono::steady_clock::now();
    checks &= client.Frame(stalled, 0, 0, 0, &ack) && Expect(ack.status == DSF_DLSS5_ERR_TIMEOUT, "missing fence_in -> ERR_TIMEOUT");
    const double waited = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - start).count();
    Say("  (ACK after %.0f ms; fence_out is now %llu)", waited, static_cast<unsigned long long>(client.FenceOutValue()));
    checks &= Expect(client.FenceOutValue() >= stalled, "fence_out reached the stalled frame, so a queued GPU wait would not hang");

    // Unconfigured now: the frame is refused but fence_out still advances.
    checks &= client.Frame(stalled + 1, 0, 0, 0, &ack) &&
              Expect(ack.status == DSF_DLSS5_ERR_NOT_CONFIGURED, "frame after the timeout -> ERR_NOT_CONFIGURED");
    checks &= Expect(client.FenceOutValue() >= stalled + 1, "fence_out reached the refused frame");

    // A fresh CONFIGURE restarts the numbering at 1 and works again.
    checks &= Expect(client.Configure(), "CONFIGURE after the timeout");
    for (uint64_t n = 1; n <= 3 && checks; ++n) {
      client.Upload(n, true);
      checks &= client.Frame(n, n == 1 ? DSF_DLSS5_FRAME_RESET : 0, 0, 0, &ack) && ack.status == DSF_DLSS5_OK && client.ReadOutput(n, nullptr);
    }
    checks &= Expect(checks, "three frames after reconfiguring");

    // Protocol version 2: an unknown feature is refused in FRAME and in CONFIGURE.
    DsfDlss5Frame unknown = {};
    unknown.frame = 100;
    unknown.feature = DSF_DLSS5_FEATURE_COUNT;
    checks &= PipeSend(pipe, DSF_DLSS5_MSG_FRAME, unknown, kFrameTimeoutMs) &&
              PipeReceive(pipe, DSF_DLSS5_MSG_FRAME_ACK, &ack, kFrameTimeoutMs) &&
              Expect(ack.status == DSF_DLSS5_ERR_PROTOCOL && ack.feature == unknown.feature, "FRAME for an unknown feature -> ERR_PROTOCOL");
    DsfDlss5Configure unknownConfigure = {};
    unknownConfigure.width = w;
    unknownConfigure.height = h;
    unknownConfigure.feature = DSF_DLSS5_FEATURE_COUNT;
    DsfDlss5ConfigureAck configureAck;
    checks &= PipeSend(pipe, DSF_DLSS5_MSG_CONFIGURE, unknownConfigure, kConfigureTimeoutMs) &&
              PipeReceive(pipe, DSF_DLSS5_MSG_CONFIGURE_ACK, &configureAck, kConfigureTimeoutMs) &&
              Expect(configureAck.status == DSF_DLSS5_ERR_PROTOCOL, "CONFIGURE for an unknown feature -> ERR_PROTOCOL");
    // The other feature has its own state: never configured here, so its frames are refused.
    if (clients.size() == 1) {
      DsfDlss5Frame other = {};
      other.frame = 1;
      other.feature = client.Feature() == DSF_DLSS5_FEATURE_NR ? DSF_DLSS5_FEATURE_DLAA : DSF_DLSS5_FEATURE_NR;
      checks &= PipeSend(pipe, DSF_DLSS5_MSG_FRAME, other, kFrameTimeoutMs) &&
                PipeReceive(pipe, DSF_DLSS5_MSG_FRAME_ACK, &ack, kFrameTimeoutMs) &&
                Expect(ack.status == DSF_DLSS5_ERR_NOT_CONFIGURED && ack.feature == other.feature,
                       "FRAME for the other, unconfigured feature -> ERR_NOT_CONFIGURED");
    }
    // ... and the configured one still runs.
    client.Upload(4, true);
    checks &= client.Frame(4, 0, 0, 0, &ack) && Expect(ack.status == DSF_DLSS5_OK && client.ReadOutput(4, nullptr),
                                                       "the configured feature still runs after them");

    // A version 1 header is answered with MSG_ERROR, then the helper exits.
    DsfDlss5Header bad = MakeHeader(DSF_DLSS5_MSG_FRAME, 0);
    bad.version = 1;
    DsfDlss5Header reply = {};
    DsfDlss5Error error = {};
    const bool answered = PipeWriteAll(pipe, &bad, sizeof(bad), kFrameTimeoutMs) && PipeReadHeader(pipe, &reply, kFrameTimeoutMs) &&
                          reply.type == DSF_DLSS5_MSG_ERROR && PipeReadPayload(pipe, reply, &error, kFrameTimeoutMs);
    checks &= Expect(answered && error.status == DSF_DLSS5_ERR_PROTOCOL, "protocol version 1 header -> MSG_ERROR(ERR_PROTOCOL)");
  } else {
    PipeSendEmpty(pipe, DSF_DLSS5_MSG_SHUTDOWN, kFrameTimeoutMs);
  }
  CloseHandle(pipe);
  WaitForSingleObject(pi.hProcess, 10000);
  DWORD helperExit = 0;
  GetExitCodeProcess(pi.hProcess, &helperExit);
  Say("helper exit code %lu", helperExit);
  if (o.robustness) Say("robustness checks %s", checks ? "passed" : "FAILED");
  return failures == 0 && checks ? 0 : 8;
}
