// SPDX-License-Identifier: MIT
//
// A small CPU ray-traced street scene with exact guides: colour, hardware depth and
// screen-space motion vectors for a moving camera, so the DLSS 5 pass can be fed a real
// temporal sequence without a game. Conventions match what the helper expects from the
// game (research/dlss5-helper.md, "Inputs"):
//  - colour is display-encoded (sRGB) SDR in [0,1];
//  - depth is z/w of a D3D-style left-handed projection, 0 at the near plane, 1 at far;
//  - motion is previous minus current position, in pixels, +x right, +y down, without
//    jitter;
//  - the sample of pixel (x, y) is taken at (x + 0.5 - jitterX, y + 0.5 - jitterY).

#pragma once

#include <cstdint>
#include <vector>

namespace synthetic {

struct Frame {
  uint32_t width = 0;
  uint32_t height = 0;
  std::vector<float> color;   // RGBA
  std::vector<float> depth;   // 1 channel
  std::vector<float> motion;  // RG
  std::vector<float> linear;  // RGBA, the scene's linear values before ToneMap (DLAA's HDR input)
  // Ground truth for the post-FX, only with Extras asking for it (empty otherwise):
  std::vector<float> normal;  // XYZ: view-space normal (x right, y up, z into the screen), 0 on the sky
  std::vector<float> ao;      // 1 channel: ray-traced ambient visibility, 1 = open, 1 on the sky
  std::vector<float> reflection;  // RGBA: what a mirror in place of an upward-facing surface (normal y > 0.9) shows,
                                  // a = 1 when that point is also visible to the camera (screen space can find
                                  // it), 0.5 when it is hidden or off screen, 0 when the ray meets nothing
                                  // within reflectionDistance or the surface does not face up
  std::vector<float> sun;     // RG: distance (m) along the ray towards the sun to what blocks it, 1e30 when nothing does within
                              // sunDistance; 1 when the camera sees that blocking point (screen space can find it), else 0
  std::vector<float> gi;      // RGBA, only at even x and y (the half-res GI's pixels): the mean radiance that reaches
                              // the surface from points within giDistance which the camera also sees (screen
                              // space can find them), cosine-weighted; a = 1 on a surface
};

// What Render can add for the post-FX tests. Both cost: AO traces aoRays more rays per pixel.
struct Extras {
  bool normals = false;
  // Ambient visibility as GTAO defines it: the cosine-weighted fraction of the hemisphere around the
  // normal that is open within aoRadius (what is farther does not occlude). Deterministic: the same
  // Hammersley set of aoRays directions in every pixel, rotated by a hash of the pixel.
  int aoRays = 0;
  float aoRadius = 1.5f;
  float reflectionDistance = 0.0f;  // m, 0 = no reflection
  int giRays = 0;                   // per even pixel, as aoRays
  float giDistance = 5.4f;          // m
  float sunDistance = 0.0f;         // m, 0 = no sun rays
};

enum class Path {
  kDrive,  // down the street, swaying: every pixel moves its own way
  kPan,    // turning slowly right and down on the spot: the whole image moves left and up, about
           // 1.3 and 0.9 pixels a frame at 360 lines, and nothing is uncovered
};

// The direction towards the sun (world, any length), for every Render and CameraParamsAt from now on. Not
// while a Render runs. The default, SetSunDirection(), is high and off screen on both paths.
void SetSunDirection(float x = -0.45f, float y = 0.75f, float z = 0.35f);

// The projection, for upscalers that want it.
constexpr float kCameraNear = 0.1f;
constexpr float kCameraFar = 400.0f;
constexpr float kCameraFovY = 1.0471976f;  // 60 degrees

// frame is the index along the camera path; jitter is in pixels.
void Render(uint32_t width, uint32_t height, int frame, float jitterX, float jitterY, Frame* out, Path path = Path::kDrive,
            const Extras& extras = Extras());

// The camera as DSF_DLSS5_MSG_FRAME_PARAMS carries it (include/dsf_dlss5_protocol.h): float[16]
// row-major matrices for column vectors, over camera-relative world positions in metres, unjittered.
struct CameraParams {
  float view[16];          // rows right, up, forward, (0, 0, 0, 1)
  float proj[4];           // near, far, tan(fovX / 2), tan(fovY / 2)
  float viewProj[16];
  float invViewProj[16];
  float prevViewProj[16];  // prevFrame's camera, applied to frame's camera-relative positions
  float sunDir[3];         // world, towards the sun
};
// prevFrame is the camera the motion vectors came from: frame - 1 along a path, frame itself for a
// still camera (whose motion is zero).
void CameraParamsAt(uint32_t width, uint32_t height, int frame, int prevFrame, Path path, CameraParams* out);

// Halton (2, 3) sample minus 0.5, the jitter sequence Remix and the DLSS samples use.
void HaltonJitter(int index, float* x, float* y);

// The tone map from linear to colour (ACES fit, then sRGB encoding).
float ToneMapValue(float linear);

}  // namespace synthetic
