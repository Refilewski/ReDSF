// SPDX-License-Identifier: MIT
//
// One frame as the game sent it: the colour, depth and motion slots with the FRAME and FRAME_PARAMS that
// came with them. The helper writes one for a FRAME with DSF_DLSS5_FRAME_CAPTURE, dsf-dlss5-offscreen
// --replay runs the post-FX on it, so that they can be tuned without the game.
//
// File: CaptureHeader, DsfDlss5FrameParams, then the slots without row padding (RGBA16F, R32F, RG16F).

#pragma once

#include <windows.h>

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include "dsf_dlss5_protocol.h"

namespace dsf_dlss5 {

constexpr char kCaptureMagic[8] = {'D', 'S', 'F', 'C', 'A', 'P', '1', 0};
constexpr uint32_t kCaptureBytesPerPixel[3] = {8, 4, 4};  // colour, depth, motion

struct CaptureHeader {
  char magic[8];
  uint32_t width, height;
  uint32_t configFlags;  // DSF_DLSS5_CONFIG_*
  uint32_t frameFlags;   // DSF_DLSS5_FRAME_*
  float jitter[2];
  float mvScale[2];
  uint32_t hasParams;
  uint32_t paramsSize;   // sizeof(DsfDlss5FrameParams)
};

struct Capture {
  CaptureHeader header = {};
  DsfDlss5FrameParams params = {};
  std::vector<uint8_t> slots[3];
};

inline bool SaveCapture(const std::wstring& path, Capture& c) {
  std::memcpy(c.header.magic, kCaptureMagic, sizeof(kCaptureMagic));
  c.header.paramsSize = sizeof(c.params);
  FILE* file = _wfopen(path.c_str(), L"wb");
  if (file == nullptr) return false;
  bool ok = std::fwrite(&c.header, sizeof(c.header), 1, file) == 1 && std::fwrite(&c.params, sizeof(c.params), 1, file) == 1;
  for (const std::vector<uint8_t>& slot : c.slots) ok = ok && std::fwrite(slot.data(), 1, slot.size(), file) == slot.size();
  ok = std::fclose(file) == 0 && ok;
  if (!ok) DeleteFileW(path.c_str());
  return ok;
}

inline bool LoadCapture(const std::wstring& path, Capture* c) {
  FILE* file = _wfopen(path.c_str(), L"rb");
  if (file == nullptr) return false;
  CaptureHeader& h = c->header;
  bool ok = std::fread(&h, sizeof(h), 1, file) == 1 && std::memcmp(h.magic, kCaptureMagic, sizeof(kCaptureMagic)) == 0 &&
            h.paramsSize == sizeof(c->params) && h.width > 0 && h.width <= 16384 && h.height > 0 && h.height <= 16384 &&
            std::fread(&c->params, sizeof(c->params), 1, file) == 1;
  for (int i = 0; i < 3 && ok; ++i) {
    c->slots[i].resize(static_cast<size_t>(h.width) * h.height * kCaptureBytesPerPixel[i]);
    ok = std::fread(c->slots[i].data(), 1, c->slots[i].size(), file) == c->slots[i].size();
  }
  std::fclose(file);
  return ok;
}

}  // namespace dsf_dlss5
