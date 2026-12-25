// SPDX-License-Identifier: MIT
//
// Checks on the user-supplied runtime DLLs (nvngx_dlssnr.dll for DLSS 5, nvngx_dlss.dll for DLAA,
// the two amd_fidelityfx_*_dx12.dll for FSR) before NGX or the FSR API is allowed near them:
//  - the file is opened once, with write and delete sharing denied, and stays open for the
//    lifetime of the VerifiedRuntime, so the checked bytes are the bytes NGX loads;
//  - its SHA-256 is a known public release of that file (RuntimeSpec::known) or one the user
//    allowed explicitly (--allow-runtime-sha256);
//  - it has a valid Authenticode signature from the file's vendor (RuntimeSpec::signer) and is
//    at least the first version this project accepts for that file.
// After NGX creates the feature, IsSameFile confirms the module NGX mapped is this file.
// That check runs after the module is loaded and its DllMain has run: it detects a
// different copy and stops the helper from using it, but cannot prevent the load.

#pragma once

#include <windows.h>

#include <cstdint>
#include <string>
#include <vector>

namespace dsf_dlss5 {

struct KnownRuntime {
  const char* sha256;
  const char* description;
};

// What one runtime DLL must be.
struct RuntimeSpec {
  const wchar_t* file;          // the name it is loaded by
  const wchar_t* signer;        // the organization in its signature
  const KnownRuntime* known;    // public releases this project has tested
  size_t knownCount;
  uint16_t minVersion[4];
  const char* where;            // where users get it, for the error message
};

constexpr wchar_t kNvidiaSigner[] = L"NVIDIA Corporation";
constexpr wchar_t kAmdSigner[] = L"Advanced Micro Devices";

// DLSS 5: nvngx_dlssnr.dll. The first version NVIDIA published openly (RTX Remix 1.6.1,
// October 2026) is also the floor.
constexpr KnownRuntime kKnownDlssnr[] = {
    {"2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f", "310.9.16.0 from RTX Remix 1.6.1"},
};
constexpr RuntimeSpec kDlssnrRuntime = {L"nvngx_dlssnr.dll", kNvidiaSigner, kKnownDlssnr, 1, {310, 9, 16, 0},
                                        "the nvngx_dlssnr.dll from RTX Remix 1.6.1"};

// DLAA: nvngx_dlss.dll (DLSS Super Resolution), research/dlaa.md section 4. The floor is the
// release of the SDK commit the build pins (fetch-sdk.ps1).
constexpr KnownRuntime kKnownDlss[] = {
    {"d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e", "310.9.16.0 from NVIDIA/DLSS v310.9.16"},
};
constexpr RuntimeSpec kDlssRuntime = {L"nvngx_dlss.dll", kNvidiaSigner, kKnownDlss, 1, {310, 9, 16, 0},
                                      "the nvngx_dlss.dll of NVIDIA/DLSS release v310.9.16 (lib/Windows_x86_64/rel)"};

// FSR: AMD's loader, which the helper calls, and the upscaler it dispatches to. Both from the
// release fetch-fsr.ps1 pins; fetch-fsr.ps1 -Runtime downloads them.
constexpr KnownRuntime kKnownFsrLoader[] = {
    {"e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb", "2.3.0 from FidelityFX SDK 2.4.0"},
};
constexpr RuntimeSpec kFsrLoaderRuntime = {L"amd_fidelityfx_loader_dx12.dll", kAmdSigner, kKnownFsrLoader, 1, {2, 3, 0, 0},
                                           "the file from FidelityFX SDK 2.4.0 (Kits/FidelityFX/signedbin)"};
constexpr KnownRuntime kKnownFsrUpscaler[] = {
    {"aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace", "4.1.2 from FidelityFX SDK 2.4.0"},
};
constexpr RuntimeSpec kFsrUpscalerRuntime = {L"amd_fidelityfx_upscaler_dx12.dll", kAmdSigner, kKnownFsrUpscaler, 1, {4, 1, 2, 0},
                                             "the file from FidelityFX SDK 2.4.0 (Kits/FidelityFX/signedbin)"};

class VerifiedRuntime {
 public:
  VerifiedRuntime() = default;
  ~VerifiedRuntime();
  VerifiedRuntime(const VerifiedRuntime&) = delete;
  VerifiedRuntime& operator=(const VerifiedRuntime&) = delete;

  // path names spec.file. extraSha256 lists additional allowed hashes (lowercase hex) for
  // newer runtimes.
  bool Verify(const std::wstring& path, const RuntimeSpec& spec, const std::vector<std::string>& extraSha256,
              std::string* error);
  // True when path names the same file (volume and file id) as the verified one.
  bool IsSameFile(const std::wstring& path) const;

  const std::wstring& Path() const { return path_; }
  std::wstring Directory() const { return path_.substr(0, path_.find_last_of(L"\\/")); }
  const std::wstring& Signer() const { return signer_; }
  const uint16_t* Version() const { return version_; }
  const std::string& Sha256() const { return sha256_; }
  const char* Description() const { return description_.c_str(); }
  uint64_t Size() const { return size_; }

 private:
  HANDLE file_ = INVALID_HANDLE_VALUE;
  std::wstring path_;
  std::wstring signer_;
  uint16_t version_[4] = {};
  std::string sha256_;
  std::string description_;
  uint64_t size_ = 0;
};

std::string Narrow(const std::wstring& text);

}  // namespace dsf_dlss5
