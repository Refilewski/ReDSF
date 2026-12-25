// SPDX-License-Identifier: MIT
//
// FSR: AMD FSR Upscaling on D3D12 through the FSR API (FidelityFX SDK 2.4.0), by default at render
// size = output size (AMD's "NativeAA", the counterpart of DLAA in sr_d3d12.h). It needs neither
// NVIDIA's runtime nor NGX. The upscaler DLL holds several versions and the FSR API offers those
// the GPU and driver can run: FSR 4.x on the Radeon generations AMD supports it on, FSR 3.1.x (and
// 2.x) on any other GPU. Version() says which one the context uses.
//
// Input conventions: the protocol's, checked against AMD's documentation
// (docs/techniques/super-resolution-ml.md in the SDK) and by "dsf-dlss5-offscreen --feature fsr":
//   motion  FSR wants the motion from the pixel in the current frame to its place in the previous
//           one, in pixels, +x right, +y down, without jitter: previous minus current, exactly the
//           protocol's. motionVectorScale multiplies into pixels: the protocol's mv_scale as it is.
//   jitter  AMD's projection offset (2 jx / width, -2 jy / height) for a reported (jx, jy) moves the
//           image by +j: pixel (x, y) is sampled at (x + 0.5 - jx, y + 0.5 - jy), the protocol's.
//   depth   hardware z/w. 0 = near, finite far plane: neither DEPTH_INVERTED nor DEPTH_INFINITE.
//   colour  linear HDR in and out: HIGH_DYNAMIC_RANGE, and AUTO_EXPOSURE, as the game's exposure
//           is not known at the scene end. preExposure is 1 (the scene target is not pre-exposed).
//   masks   reactive and transparency-and-composition are not given. FSR 4 does not need them; for
//           FSR 3.1 they would help on particles and glass, which have no motion vectors.

#pragma once

#include <windows.h>
#include <d3d12.h>

#include <cstdint>
#include <string>

namespace dsf_dlss5 {

class VerifiedRuntime;

struct FsrSettings {
  bool reset = false;
  float jitter[2] = {0.0f, 0.0f};   // render pixels, -0.5..0.5, the motion vectors' convention
  float mvScale[2] = {1.0f, 1.0f};  // multiplies the motion vectors into render pixels
  float frameMs = 16.6f;            // time since the previous frame, for the auto exposure
  // The camera, for turning depth into distance. The defaults are the game's cockpit camera
  // (research/dlss5-renderer.md).
  float cameraNear = 0.15f;
  float cameraFar = 19000.0f;
  float fovY = 0.8f;                // radians
};

// Inputs in D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE at the render size, output in
// D3D12_RESOURCE_STATE_UNORDERED_ACCESS (and allowing UAV access) at the output size.
struct FsrResources {
  ID3D12Resource* color = nullptr;          // linear HDR
  ID3D12Resource* output = nullptr;
  ID3D12Resource* motionVectors = nullptr;  // RG, previous minus current position, without jitter
  ID3D12Resource* depth = nullptr;          // hardware depth, 0 = near unless depthInverted
};

class FsrD3D12 {
 public:
  // Which version CreateFeature asks for (CONFIGURE::preset).
  static constexpr int kVersionAuto = 0;  // what the FSR API picks: the best one for this GPU
  static constexpr int kVersion3 = 3;     // the newest 3.x, also where 4.x could run
  static constexpr int kVersion4 = 4;     // 4.x or nothing

  FsrD3D12() = default;
  ~FsrD3D12();
  FsrD3D12(const FsrD3D12&) = delete;
  FsrD3D12& operator=(const FsrD3D12&) = delete;

  // Loads the two verified DLLs by full path and asks which versions this device can run. device
  // and the runtimes must stay alive until Shutdown.
  bool Initialize(ID3D12Device* device, const VerifiedRuntime& loader, const VerifiedRuntime& upscaler);
  // Creates the context. The GPU must have finished with the previous one. Needs no command list.
  bool CreateFeature(uint32_t renderWidth, uint32_t renderHeight, uint32_t outputWidth, uint32_t outputHeight, int version,
                     bool depthInverted);
  bool Evaluate(ID3D12GraphicsCommandList* list, const FsrResources& resources, const FsrSettings& settings);
  // The GPU must have finished with the context.
  void ReleaseFeature();
  void Shutdown();

  bool HasFeature() const { return context_ != nullptr; }
  // The context's version as the FSR API names it ("4.1.2"), known after CreateFeature.
  const std::string& Version() const { return version_; }
  // AMD's jitter sequence (a Halton 2,3 cycle) for the context's sizes. 0 or false on failure.
  int JitterPhaseCount();
  bool JitterOffset(int index, int phaseCount, float* x, float* y);
  // Runtime warnings about the inputs, in the log (ENABLE_DEBUG_CHECKING). Before CreateFeature.
  void SetDebugChecking(bool on) { debugChecking_ = on; }
  const std::string& LastError() const { return error_; }

 private:
  struct Api;
  bool Fail(const std::string& what);
  bool Fail(const char* what, uint32_t result);
  bool PickVersion(int version, uint64_t* id);

  ID3D12Device* device_ = nullptr;
  Api* api_ = nullptr;
  void* context_ = nullptr;
  uint32_t renderWidth_ = 0, renderHeight_ = 0;
  uint32_t outputWidth_ = 0, outputHeight_ = 0;
  bool debugChecking_ = false;
  std::string version_;
  std::string error_;
};

}  // namespace dsf_dlss5
