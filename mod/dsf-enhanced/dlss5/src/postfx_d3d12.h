// SPDX-License-Identifier: MIT
//
// Post-FX: screen-space effects on the game's linear HDR scene, in the helper's command list right
// before FSR (or, with FRAME BYPASS, instead of it). The protocol side is DSF_DLSS5_MSG_FRAME_PARAMS
// and DSF_DLSS5_FRAME_POSTFX (include/dsf_dlss5_protocol.h). Built in are ambient occlusion, one
// bounce of indirect light (GI), reflections (SSR), sun shafts, contact shadows and the composite.
//
// One frame (inputs in NON_PIXEL_SHADER_RESOURCE, compute only):
//   prepass      depth slot -> normalDepth (view-space normal, view depth)            shaders/postfx_prepass.hlsl
//                colour slot -> colorHalf (1/2), colorLow (1/16, local brightness)   shaders/postfx_downsample.hlsl
//   gtao         depth slot, normalDepth -> aoRaw (half or full resolution)          shaders/postfx_gtao.hlsl
//   ao-temporal  aoRaw, last frame's aoHistory, motion slot -> this frame's          shaders/postfx_ao_temporal.hlsl
//   ao-filter    aoHistory, normalDepth -> aoFull (bilateral upsample + blur)         shaders/postfx_ao_filter.hlsl
//   gi-trace     depth slot, normalDepth, colorHalf -> giRaw (half or full resolution) shaders/postfx_gi_trace.hlsl
//   gi-temporal  giRaw, last frame's giHistory, motion slot -> this frame's           shaders/postfx_gi_temporal.hlsl
//   gi-blur      giHistory, normalDepth -> giBlur (along the surface)                 shaders/postfx_gi_blur.hlsl
//   gi-filter    giBlur, normalDepth, colour slot -> giFull (upsample, albedo)        shaders/postfx_gi_filter.hlsl
//   ssr-trace    depth slot, normalDepth, colorHalf -> ssrRaw, ssrHit (half res)      shaders/postfx_ssr_trace.hlsl
//   ssr-temporal ssrRaw, ssrHit, last frame's ssrHistory, motion slot -> this frame's shaders/postfx_ssr_temporal.hlsl
//   ssr-filter   ssrHistory, normalDepth -> ssrFull (bilateral upsample, Fresnel)     shaders/postfx_ssr_filter.hlsl
//   shafts       depth slot, colour slot -> shafts0 (the sky around the sun, 1/4 res)  shaders/postfx_shafts_mask.hlsl
//                shafts0 -> shafts1 -> shafts0 (blurred towards the sun)               shaders/postfx_shafts_blur.hlsl
//   contact      depth slot, normalDepth -> contactRaw (rays towards the sun)          shaders/postfx_contact_trace.hlsl
//                contactRaw, normalDepth -> contactFull                                shaders/postfx_contact_filter.hlsl
//   composite    all of these, colour slot, colorLow -> litColor (FSR's   shaders/postfx_composite.hlsl
//                colour input, the same texture every frame) or the Output slot
// The colour slot cannot be written (it is not UAV-capable on either side), hence litColor.
//
// D3D12 objects. Created once (Initialize, after FSR on HELLO): one root signature, one compute PSO
// per pass, a CPU descriptor heap with every SRV/UAV at a fixed index, a shader-visible heap used as a
// ring of per-dispatch tables, and a small upload buffer for the per-frame constants (a ring of 512-byte
// slots). Per CONFIGURE (Configure, FSR feature): the intermediates and the slot descriptors; released
// with the feature. Every frame is waited for by the helper before the next starts, which is what makes
// rewriting the rings safe.
//
// Root signature: [0] root CBV b0 = PostFxConstants (shaders/postfx_shared.h), [1] 4 root constants b1
// = PostFxPassConstants, [2] table t0..t11, [3] table u0..u3, static samplers s0 point clamp and s1
// linear clamp. 12 of the 64 root dwords.
//
// What keeps OpenNR (OptiScaler in the helper, splitting the list at FSR) working:
//   - only TRANSITION barriers, no QueryInterface on the list, no bundles, render passes or split
//     barriers, timestamps with EndQuery only (Gpu::Mark);
//   - SetDescriptorHeaps, SetComputeRootSignature and SetPipelineState before every own dispatch;
//   - PSOs and root signature created once, never per frame;
//   - no UAV texture in R32_FLOAT, R16_FLOAT or R32G32_FLOAT (OpenNR's exposure scan adopts small ones
//     as the scene exposure; Configure refuses them) and no UAV buffers at all;
//   - recorded between the helper's input barriers and FSR, so it runs after the queue's wait for the
//     game's fence_in, in the same list and on the same queue.
//
// How to add a pass:
//   1. Write shaders/postfx_<name>.hlsl: #include "postfx_common.hlsli", one entry point, its SRVs at
//      t0.. and UAVs at u0.. in the order the C++ side will list them (up to 12 and 4).
//   2. Add { File, Entry } to the $postFxShaders list in build.ps1; it is compiled to
//      build/x64/shaders/<Entry>.h with the bytecode as g_<Entry>.
//   3. In postfx_d3d12.cpp: #include "<Entry>.h", add a Pass value and its kShaders entry.
//   4. New textures: a PostFxTexture value here and its format and size in kTextureSpecs. They get an
//      SRV and a UAV automatically (Srv(t), Uav(t)) and rest in NON_PIXEL_SHADER_RESOURCE.
//   5. In Record, before the composite: Use(t, UNORDERED_ACCESS) for what the pass writes,
//      Dispatch(list, pass, constants, {srvs}, {uavs}, groups), Use(t, NON_PIXEL_SHADER_RESOURCE), then
//      gpu.Mark("<name>").
//   6. Add the effect's bit to kImplementedEffects in postfx_d3d12.cpp: only then does Wants()
//      count the bit. Record passes the bits of what ran to the composite (PostFxConstants::frame.y).
//   Histories that must survive a frame need ping-pong (two textures, swapped each frame as
//   kAoHistory0/1 are) and a reset on PostFxFrame::reset and after frames where the effect was off.

#pragma once

#include <d3d12.h>
#include <wrl/client.h>

#include <cstdint>
#include <initializer_list>
#include <string>
#include <vector>

#include "dsf_dlss5_protocol.h"
#include "../shaders/postfx_shared.h"

namespace dsf_dlss5 {

class Gpu;

// The shared slots of the configuration the post-FX run on (the helper: the FSR feature's).
struct PostFxSlots {
  ID3D12Resource* color = nullptr;   // linear HDR, read as float4
  ID3D12Resource* depth = nullptr;   // hardware z/w, 0 = near
  ID3D12Resource* motion = nullptr;  // previous minus current position, pixels, without jitter
  ID3D12Resource* output = nullptr;  // allows UAV access: the composite target with FRAME BYPASS
};

// One FRAME's inputs.
struct PostFxFrame {
  const DsfDlss5FrameParams* params = nullptr;  // the FRAME's own; PostFx::ParamsUsable must hold
  uint64_t frame = 0;                           // the FRAME's number, which animates the noise
  float jitter[2] = {0.0f, 0.0f};               // FRAME::jitter (pixels)
  float mvScale[2] = {1.0f, 1.0f};              // FRAME::mv_scale
  bool reset = false;                           // camera cut or first frame: the histories start over
};

enum class PostFxTarget {
  kLitColor,  // the helper's own texture (LitColor()), then FSR's colour input
  kOutput,    // the Output slot (FRAME BYPASS: post-FX without FSR); the caller keeps it in UNORDERED_ACCESS
};

// The intermediates, for later passes and for tests. Between Records every one is in
// NON_PIXEL_SHADER_RESOURCE.
enum class PostFxTexture : uint32_t {
  kNormalDepth,  // full res, RGBA16F: view-space normal (xyz), view depth in metres (w); 0 on the sky
  kAoRaw,        // AO res, RG16F: GTAO visibility (may exceed 1 before filtering), view depth
  kAoHistory0,   // AO res, RGBA16F: accumulated AO, view depth, frames accumulated; ping-pong with 1
  kAoHistory1,
  kAoFull,       // full res, R16_UNORM: the filtered AO visibility, 1 = open
  kColorHalf,    // half res, RGBA16F: 2x2 average of the colour slot
  kColorLow,     // 1/16 res, RGBA16F: Karis average of 16x16 pixels of the colour slot
  kLitColor,     // full res, RGBA16F: the composite target in front of FSR
  kGiFull,       // full res, RGBA16F: the bounced light, rgb to add at strength 1, a weight
  kSsrFull,      // full res, RGBA16F: the reflections, rgb colour, a weight
  kSsrRaw,       // half res, RGBA16F: this frame's rays, rgb colour times confidence, a confidence
  kSsrHit,       // half res, RG16F: view depth of the reflecting surface (0 = none), distance to the hit (m)
  kSsrHistory0,  // half res, RGBA16F: accumulated ssrRaw; ping-pong with 1
  kSsrHistory1,
  kSsrInfo0,     // half res, RG16F: the history's view depth and frames accumulated; ping-pong with 1
  kSsrInfo1,
  kGiRaw,        // GI res, RGBA16F: this frame's rays, rgb radiance (0 = nothing hit), a view depth (0 = no GI)
  kGiHistory0,   // GI res, RGBA16F: accumulated giRaw; ping-pong with 1
  kGiHistory1,
  kGiFrames0,    // GI res, R8_UNORM: frames accumulated / 32; ping-pong with 1
  kGiFrames1,
  kGiBlur,       // GI res, RGBA16F: the history after the spatial filter
  kShafts0,      // 1/4 res, RGBA16F: the sun shafts' light, a the sky's share (the source first, then the result)
  kShafts1,      // 1/4 res, RGBA16F: between the two blur passes
  kContactRaw,   // full res, R8_UNORM: the sun's visibility along the short rays, dithered
  kContactFull,  // full res, R8_UNORM: the same filtered, 1 = open
  kCount,
};
// AO res is half (ceil(width / 2) x ceil(height / 2), in the top-left of full-size textures so that
// FRAME_PARAMS::ao[3] can switch without reallocating) or full; AO texel t stands for pixel t * scale.
// GI res likewise, with FRAME_PARAMS::gi[3].

class PostFx {
 public:
  PostFx() = default;
  ~PostFx();
  PostFx(const PostFx&) = delete;
  PostFx& operator=(const PostFx&) = delete;

  // Creates the root signature, the PSOs, the descriptor heaps and the constant ring. False when the
  // device lacks shader model 6.6 or anything fails (logged, once per call): post-FX then stay off and
  // nothing else here may be called. FSR is not affected.
  bool Initialize(ID3D12Device* device);
  bool Ready() const { return ready_; }

  // Creates the intermediates for one size and the slots' descriptors. The slots change on every
  // CONFIGURE, so this runs on every CONFIGURE. False (LastError) leaves post-FX off for it.
  bool Configure(Gpu& gpu, uint32_t width, uint32_t height, const PostFxSlots& slots, bool depthInverted);
  bool Configured() const { return configured_; }
  // Drops what Configure created. The GPU must be done with it.
  void Release();
  void Shutdown();

  // Whether FRAME_PARAMS ask for anything that runs: an implemented effect or a debug view.
  static bool Wants(const DsfDlss5FrameParams& params);
  // Whether the numbers can be used at all (finite, a sane projection and view); why not in *why.
  static bool ParamsUsable(const DsfDlss5FrameParams& params, std::string* why);
  // "AO half res, radius 1.50 m, strength 1.00, sunlit protection 0.50, history 0.90", for the log.
  static std::string Describe(const DsfDlss5FrameParams& params);

  // Records the passes FRAME_PARAMS ask for and the composite into target. Needs Configured() and
  // frame.params; the colour, depth and motion slots in NON_PIXEL_SHADER_RESOURCE. Leaves litColor and
  // every intermediate in NON_PIXEL_SHADER_RESOURCE. Marks each pass's GPU time (Gpu::Mark). One
  // Record per submitted list.
  void Record(ID3D12GraphicsCommandList* list, Gpu& gpu, const PostFxFrame& frame, PostFxTarget target);
  // The colour slot unchanged into litColor, for frames that ask for post-FX but cannot have them
  // (FRAME_PARAMS missing or wrong): FSR's colour input stays the same texture. Drops the histories.
  void RecordCopy(ID3D12GraphicsCommandList* list, Gpu& gpu);

  ID3D12Resource* LitColor() const { return Texture(PostFxTexture::kLitColor); }
  ID3D12Resource* Texture(PostFxTexture which) const;
  const std::string& LastError() const { return error_; }

 private:
  enum Pass : uint32_t {
    kPrepass,
    kDownsample,
    kGtao,
    kAoTemporal,
    kAoFilter,
    kGiTrace,
    kGiTemporal,
    kGiBlurPass,
    kGiFilter,
    kSsrTrace,
    kSsrTemporal,
    kSsrFilter,
    kShaftsMask,
    kShaftsBlur,
    kContactTrace,
    kContactFilter,
    kComposite,
    kPassCount
  };
  struct Tex {
    Microsoft::WRL::ComPtr<ID3D12Resource> resource;
    D3D12_RESOURCE_STATES state = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
  };

  bool Fail(const std::string& what);
  // flags: PFX_FLAG_*.
  PostFxConstants MakeConstants(const PostFxFrame& frame, uint32_t effects, uint32_t debugView, bool fullRes, uint32_t flags) const;
  // The world up SSR uses, w = 1 when known (see the comment in the .cpp).
  void TrackUp(const DsfDlss5FrameParams& params);
  D3D12_GPU_VIRTUAL_ADDRESS PushConstants(const PostFxConstants& constants);
  void Use(PostFxTexture which, D3D12_RESOURCE_STATES state);
  void FlushBarriers(ID3D12GraphicsCommandList* list);
  void Dispatch(ID3D12GraphicsCommandList* list, Pass pass, D3D12_GPU_VIRTUAL_ADDRESS constants, std::initializer_list<uint32_t> srvs,
                std::initializer_list<uint32_t> uavs, uint32_t threadsX, uint32_t threadsY, uint32_t passValue = 0);
  bool CreateSrv(ID3D12Resource* resource, uint32_t index);
  bool CreateUav(ID3D12Resource* resource, uint32_t index);
  D3D12_CPU_DESCRIPTOR_HANDLE Staging(uint32_t index) const;

  ID3D12Device* device_ = nullptr;
  Microsoft::WRL::ComPtr<ID3D12RootSignature> rootSignature_;
  Microsoft::WRL::ComPtr<ID3D12PipelineState> pipelines_[kPassCount];
  Microsoft::WRL::ComPtr<ID3D12DescriptorHeap> staging_;  // CPU only: every view at a fixed index
  Microsoft::WRL::ComPtr<ID3D12DescriptorHeap> tables_;   // shader-visible: a ring of per-dispatch tables
  Microsoft::WRL::ComPtr<ID3D12Resource> constants_;      // upload heap, mapped: a ring of constant slots
  uint8_t* constantsMapped_ = nullptr;
  UINT descriptorSize_ = 0;
  uint32_t nextTable_ = 0;
  uint32_t nextConstants_ = 0;
  bool ready_ = false;

  Tex textures_[static_cast<uint32_t>(PostFxTexture::kCount)];
  std::vector<D3D12_RESOURCE_BARRIER> barriers_;
  uint32_t width_ = 0, height_ = 0;
  uint32_t historyParity_ = 0;   // the AO history written this frame: kAoHistory0 + parity
  bool historyValid_ = false;    // AO ran last frame, so this frame may reproject it
  bool historyFullRes_ = false;  // ... at this resolution
  uint32_t ssrParity_ = 0;       // the same for SSR: kSsrHistory0 and kSsrInfo0 + parity
  bool ssrHistoryValid_ = false;
  uint32_t giParity_ = 0;        // and for GI: kGiHistory0 and kGiFrames0 + parity
  bool giHistoryValid_ = false;
  bool giHistoryFullRes_ = false;
  float worldUp_[4] = {};        // TrackUp
  bool configured_ = false;
  std::string error_;
};

}  // namespace dsf_dlss5
