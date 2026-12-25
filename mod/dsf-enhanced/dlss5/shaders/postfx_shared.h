// SPDX-License-Identifier: MIT
//
// The constants the post-FX passes share, one definition for C++ (src/postfx_d3d12.cpp) and HLSL
// (postfx_common.hlsli). Only 4-component rows, so the C++ struct and the HLSL constant buffer have
// the same layout without packing rules. Bound as a root CBV at b0 for every pass; b1 holds four
// per-dispatch dwords (PostFxPassConstants).
//
// Conventions (include/dsf_dlss5_protocol.h): view space x right, y up, z forward (into the screen), in
// metres; pixel (px, py) was sampled at (px + 0.5 - jitter_x, py + 0.5 - jitter_y); hardware depth z/w
// with 0 = near and 1 = far (reversed Z is not supported here). The projection is taken as symmetric:
// view x = ndc x * tan(fovX / 2) * view z, view y = ndc y * tan(fovY / 2) * view z.

#ifndef DSF_DLSS5_POSTFX_SHARED_H_
#define DSF_DLSS5_POSTFX_SHARED_H_

#ifdef __cplusplus
#include <cstdint>
namespace dsf_dlss5 {
struct PfxFloat4 {
  float x, y, z, w;
};
struct PfxUint4 {
  uint32_t x, y, z, w;
};
#define PFX_FLOAT4 PfxFloat4
#define PFX_UINT4 PfxUint4
#else
#define PFX_FLOAT4 float4
#define PFX_UINT4 uint4
#endif

// PostFxConstants::frame.y: the effects that run this frame (the protocol's DSF_DLSS5_FX_* bits).
#define PFX_FX_AO 0x1u
#define PFX_FX_GI 0x2u
#define PFX_FX_SSR 0x4u
#define PFX_FX_SHAFTS 0x8u
#define PFX_FX_CONTACT 0x10u

// PostFxConstants::frame.z: the protocol's DsfDlss5DebugView.
#define PFX_DEBUG_OFF 0u
#define PFX_DEBUG_AO 1u
#define PFX_DEBUG_GI 2u
#define PFX_DEBUG_SSR 3u
#define PFX_DEBUG_NORMALS 4u
#define PFX_DEBUG_DEPTH 5u
#define PFX_DEBUG_SHAFTS 6u
#define PFX_DEBUG_CONTACT 7u

// PostFxConstants::frame.w
#define PFX_FLAG_RESET_HISTORY 0x1u  // camera cut, new configuration, or AO did not run last frame
#define PFX_FLAG_RESET_SSR 0x2u      // the same for SSR
#define PFX_FLAG_RESET_GI 0x4u       // and for GI

// Rows of 4. Units in the comments; "px" are full-resolution pixels.
struct PostFxConstants {
  PFX_FLOAT4 size;      // full resolution: width, height, 1 / width, 1 / height
  PFX_FLOAT4 aoSize;    // AO resolution: width, height, full-res pixels per AO texel (2 = half, 1 = full), 0
  PFX_FLOAT4 jitter;    // xy: this frame's jitter (px), zw: motion vector scale (FRAME::mv_scale)
  PFX_FLOAT4 proj;      // near (m), far (m), tan(fovX / 2), tan(fovY / 2)
  PFX_FLOAT4 depth;     // near * far, far - near, far, px per metre at a view depth of 1 m
  PFX_FLOAT4 prevW;     // dot(prevW, (view position, 1)) = the point's view depth in the previous frame
                        // (static world: prev_view_proj * inverse(view), row 3)
  PFX_FLOAT4 sunView;   // for AO and relief, xyz: direction towards the sun in view space, w: 1 = known and to be used there
  PFX_FLOAT4 upView;    // xyz: world up in view space, w: 1 = known
  PFX_FLOAT4 ao;        // strength 0..2, radius (m), sunlit protection 0..1, 1 = full resolution
  PFX_FLOAT4 aoTune;    // falloff width (fraction of the radius), thickness blend, max radius (px), min radius (px)
  PFX_FLOAT4 temporal;  // history weight 0..0.98, max history length (frames), depth tolerance (relative),
                        // spatial filter plane tolerance (relative)
  PFX_UINT4 frame;      // frame number (noise), effects that run (PFX_FX_*), debug view (PFX_DEBUG_*), flags (PFX_FLAG_*)
  PFX_FLOAT4 gi;        // strength 0..4, ray length (m), saturation 0..2, full-res pixels per GI texel (2 = half, 1 = full)
  PFX_FLOAT4 ssr;       // strength 0..1, max distance (m), F0, unused; defaults and range applied
  PFX_FLOAT4 relief;    // surface relief: strength 0..2, feature size (m), share of it on the ground, 0
  PFX_FLOAT4 ssrTune;   // Fresnel at 90 degrees, lobe width (slope), view depth (m) where SSR starts to fade, and is gone
  PFX_FLOAT4 prevX;     // like prevW: dot(prevX, (view position, 1)) / dot(prevW, ...) = the point's NDC x last frame
  PFX_FLOAT4 prevY;     // ... and NDC y
  PFX_FLOAT4 giTune;    // view depth (m) where GI starts to fade, and is gone, brightest hit (times the local average),
                        // radius of the spatial filter (m)
  PFX_FLOAT4 sunRay;    // for the shafts and contact shadows, as sunView: w 1 = known
  PFX_FLOAT4 sunScreen; // xy: the sun's place (px, may be off screen), z: the shafts' fade with it 0..1, w: how far from it they reach (px)
  PFX_FLOAT4 shafts;    // strength times the fade, haze distance (m), 0, 0
  PFX_FLOAT4 shaftsTune;  // sharpness of the lobe around the sun, most light added (times the local average), 0, 0
  PFX_FLOAT4 shaftsTint;  // rgb the shafts are multiplied with, luma 1
  PFX_FLOAT4 contact;   // strength 0..1, ray length (m), thickness (m), 0
  PFX_FLOAT4 contactTune;  // view depth (m) where contact shadows start to fade, and are gone, longest ray (px), 0
};

struct PostFxPassConstants {
  PFX_UINT4 pass;  // per dispatch, the pass's own meaning (x: postfx_shafts_blur.hlsl)
};

#ifdef __cplusplus
static_assert(sizeof(PostFxConstants) == 26 * 16, "PostFxConstants: 26 rows of 16 bytes");
static_assert(sizeof(PostFxPassConstants) == 16, "PostFxPassConstants: one row");
}  // namespace dsf_dlss5
#endif

#endif  // DSF_DLSS5_POSTFX_SHARED_H_
