// SPDX-License-Identifier: MIT

#include "fsr_d3d12.h"

#include <cstdio>
#include <vector>

#include "api/include/dx12/ffx_api_dx12.h"
#include "upscalers/include/ffx_upscale.h"
#include "log.h"
#include "ngx_trust.h"

namespace dsf_dlss5 {

// The FSR API's entry points in the loader DLL.
struct FsrD3D12::Api {
  HMODULE upscaler = nullptr;
  HMODULE loader = nullptr;
  PfnFfxCreateContext CreateContext = nullptr;
  PfnFfxDestroyContext DestroyContext = nullptr;
  PfnFfxQuery Query = nullptr;
  PfnFfxDispatch Dispatch = nullptr;

  struct Version {
    uint64_t id;
    std::string name;
  };
  std::vector<Version> versions;  // what this device can run, in the API's order
};

namespace {

void FsrMessage(uint32_t type, const wchar_t* message) {
  Log("FSR %s: %s", type == FFX_API_MESSAGE_TYPE_ERROR ? "error" : "warning", Narrow(message != nullptr ? message : L"").c_str());
}

const char* ReturnCodeName(uint32_t result) {
  switch (result) {
    case FFX_API_RETURN_OK: return "OK";
    case FFX_API_RETURN_ERROR: return "ERROR";
    case FFX_API_RETURN_ERROR_UNKNOWN_DESCTYPE: return "ERROR_UNKNOWN_DESCTYPE";
    case FFX_API_RETURN_ERROR_RUNTIME_ERROR: return "ERROR_RUNTIME_ERROR";
    case FFX_API_RETURN_NO_PROVIDER: return "NO_PROVIDER";
    case FFX_API_RETURN_ERROR_MEMORY: return "ERROR_MEMORY";
    case FFX_API_RETURN_ERROR_PARAMETER: return "ERROR_PARAMETER";
    case FFX_API_RETURN_PROVIDER_NO_SUPPORT_NEW_DESCTYPE: return "PROVIDER_NO_SUPPORT_NEW_DESCTYPE";
    default: return "unknown";
  }
}

// The numbers of a version name: "4.1.2", "FSR 4.1.2", and "4.1.2 *" for one the driver provides.
struct VersionNumber {
  int major = 0, minor = 0, patch = 0;
  explicit VersionNumber(const std::string& name) {
    const size_t digit = name.find_first_of("0123456789");
    if (digit != std::string::npos) std::sscanf(name.c_str() + digit, "%d.%d.%d", &major, &minor, &patch);
  }
  bool Newer(const VersionNumber& other) const {
    return major != other.major ? major > other.major : minor != other.minor ? minor > other.minor : patch > other.patch;
  }
};

std::wstring ModulePath(HMODULE module) {
  wchar_t path[MAX_PATH] = {};
  GetModuleFileNameW(module, path, MAX_PATH);
  return path;
}

}  // namespace

FsrD3D12::~FsrD3D12() { Shutdown(); }

bool FsrD3D12::Fail(const std::string& what) {
  error_ = what;
  Log("%s", error_.c_str());
  return false;
}

bool FsrD3D12::Fail(const char* what, uint32_t result) {
  return Fail(std::string(what) + " failed: " + ReturnCodeName(result) + " (" + std::to_string(result) + ")");
}

bool FsrD3D12::Initialize(ID3D12Device* device, const VerifiedRuntime& loader, const VerifiedRuntime& upscaler) {
  Shutdown();
  device_ = device;
  api_ = new Api;
  // The upscaler first: the loader reuses a module of that name that is already in the process, and
  // would otherwise look beside the executable before its own folder.
  const DWORD flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
  api_->upscaler = LoadLibraryExW(upscaler.Path().c_str(), nullptr, flags);
  if (api_->upscaler == nullptr) {
    return Fail("could not load " + Narrow(upscaler.Path()) + " (error " + std::to_string(GetLastError()) + ")");
  }
  api_->loader = LoadLibraryExW(loader.Path().c_str(), nullptr, flags);
  if (api_->loader == nullptr) {
    return Fail("could not load " + Narrow(loader.Path()) + " (error " + std::to_string(GetLastError()) + ")");
  }
  // As for NGX (nr_d3d12.cpp): only the verified files are acceptable.
  if (!upscaler.IsSameFile(ModulePath(api_->upscaler)) || !loader.IsSameFile(ModulePath(api_->loader))) {
    return Fail("another copy of the FidelityFX DLLs is loaded: " + Narrow(ModulePath(api_->upscaler)) + ", " +
                Narrow(ModulePath(api_->loader)));
  }
  api_->CreateContext = reinterpret_cast<PfnFfxCreateContext>(GetProcAddress(api_->loader, "ffxCreateContext"));
  api_->DestroyContext = reinterpret_cast<PfnFfxDestroyContext>(GetProcAddress(api_->loader, "ffxDestroyContext"));
  api_->Query = reinterpret_cast<PfnFfxQuery>(GetProcAddress(api_->loader, "ffxQuery"));
  api_->Dispatch = reinterpret_cast<PfnFfxDispatch>(GetProcAddress(api_->loader, "ffxDispatch"));
  if (!api_->CreateContext || !api_->DestroyContext || !api_->Query || !api_->Dispatch) {
    return Fail("the FidelityFX loader does not export the FSR API");
  }

  // The versions for this device: the count first, then ids and names.
  uint64_t count = 0;
  ffxQueryDescGetVersions query = {};
  query.header.type = FFX_API_QUERY_DESC_TYPE_GET_VERSIONS;
  query.createDescType = FFX_API_CREATE_CONTEXT_DESC_TYPE_UPSCALE;
  query.device = device;
  query.outputCount = &count;
  ffxReturnCode_t result = api_->Query(nullptr, &query.header);
  if (result != FFX_API_RETURN_OK) return Fail("the FSR version query", result);
  if (count == 0) return Fail("the FSR API offers no upscaler for this GPU and driver");
  std::vector<uint64_t> ids(static_cast<size_t>(count));
  std::vector<const char*> names(static_cast<size_t>(count));
  query.versionIds = ids.data();
  query.versionNames = names.data();
  result = api_->Query(nullptr, &query.header);
  if (result != FFX_API_RETURN_OK) return Fail("the FSR version query", result);
  std::string list;
  for (size_t i = 0; i < count && i < ids.size(); ++i) {
    const std::string name = names[i] != nullptr ? names[i] : "";
    api_->versions.push_back({ids[i], name});
    list += (list.empty() ? "" : ", ") + name;
  }
  Log("FSR is available; versions for this GPU: %s", list.c_str());
  return true;
}

// The id for CreateFeature's override. 0 leaves the choice to the FSR API.
bool FsrD3D12::PickVersion(int version, uint64_t* id) {
  *id = 0;
  if (version == kVersionAuto) return true;
  if (version != kVersion3 && version != kVersion4) return Fail("unknown FSR version " + std::to_string(version));
  const Api::Version* best = nullptr;
  for (const Api::Version& v : api_->versions) {
    const VersionNumber number(v.name);
    if (number.major == version && (best == nullptr || number.Newer(VersionNumber(best->name)))) best = &v;
  }
  if (best == nullptr) return Fail("FSR " + std::to_string(version) + ".x is not available on this GPU and driver");
  *id = best->id;
  return true;
}

bool FsrD3D12::CreateFeature(uint32_t renderWidth, uint32_t renderHeight, uint32_t outputWidth, uint32_t outputHeight, int version,
                             bool depthInverted) {
  ReleaseFeature();
  if (api_ == nullptr || api_->versions.empty()) return Fail("CreateFeature before Initialize");
  uint64_t versionId = 0;
  if (!PickVersion(version, &versionId)) return false;

  ffxOverrideVersion overrideVersion = {};
  overrideVersion.header.type = FFX_API_DESC_TYPE_OVERRIDE_VERSION;
  overrideVersion.versionId = versionId;
  ffxCreateBackendDX12Desc backend = {};
  backend.header.type = FFX_API_CREATE_CONTEXT_DESC_TYPE_BACKEND_DX12;
  backend.header.pNext = versionId != 0 ? &overrideVersion.header : nullptr;
  backend.device = device_;
  // Required since SDK 2.1: the API version this was built against.
  ffxCreateContextDescUpscaleVersion apiVersion = {};
  apiVersion.header.type = FFX_API_CREATE_CONTEXT_DESC_TYPE_UPSCALE_VERSION;
  apiVersion.header.pNext = &backend.header;
  apiVersion.version = FFX_UPSCALER_VERSION;
  ffxCreateContextDescUpscale create = {};
  create.header.type = FFX_API_CREATE_CONTEXT_DESC_TYPE_UPSCALE;
  create.header.pNext = &apiVersion.header;
  create.flags = FFX_UPSCALE_ENABLE_HIGH_DYNAMIC_RANGE | FFX_UPSCALE_ENABLE_AUTO_EXPOSURE;
  if (depthInverted) create.flags |= FFX_UPSCALE_ENABLE_DEPTH_INVERTED;
  if (debugChecking_) create.flags |= FFX_UPSCALE_ENABLE_DEBUG_CHECKING;
  create.maxRenderSize = {renderWidth, renderHeight};
  create.maxUpscaleSize = {outputWidth, outputHeight};
  create.fpMessage = &FsrMessage;
  ffxContext context = nullptr;
  ffxReturnCode_t result = api_->CreateContext(&context, &create.header, nullptr);
  if (result != FFX_API_RETURN_OK || context == nullptr) return Fail("ffxCreateContext (FSR)", result);
  context_ = context;
  renderWidth_ = renderWidth;
  renderHeight_ = renderHeight;
  outputWidth_ = outputWidth;
  outputHeight_ = outputHeight;

  ffxQueryGetProviderVersion provider = {};
  provider.header.type = FFX_API_QUERY_DESC_TYPE_GET_PROVIDER_VERSION;
  result = api_->Query(&context_, &provider.header);
  version_ = result == FFX_API_RETURN_OK && provider.versionName != nullptr ? provider.versionName : "unknown";
  const int major = VersionNumber(version_).major;
  Log("FSR %s context created, %ux%u to %ux%u: %s", version_.c_str(), renderWidth, renderHeight, outputWidth, outputHeight,
      major >= 4 ? "FSR 4 (machine learning)" : major > 0 ? "the fallback, not FSR 4" : "the runtime did not say which version");
  return true;
}

bool FsrD3D12::Evaluate(ID3D12GraphicsCommandList* list, const FsrResources& r, const FsrSettings& s) {
  if (context_ == nullptr) return Fail("Evaluate without a context");
  ffxDispatchDescUpscale d = {};
  d.header.type = FFX_API_DISPATCH_DESC_TYPE_UPSCALE;
  d.commandList = list;
  d.color = ffxApiGetResourceDX12(r.color, FFX_API_RESOURCE_STATE_COMPUTE_READ);
  d.depth = ffxApiGetResourceDX12(r.depth, FFX_API_RESOURCE_STATE_COMPUTE_READ);
  d.motionVectors = ffxApiGetResourceDX12(r.motionVectors, FFX_API_RESOURCE_STATE_COMPUTE_READ);
  d.output = ffxApiGetResourceDX12(r.output, FFX_API_RESOURCE_STATE_UNORDERED_ACCESS);
  d.jitterOffset = {s.jitter[0], s.jitter[1]};
  d.motionVectorScale = {s.mvScale[0], s.mvScale[1]};
  d.renderSize = {renderWidth_, renderHeight_};
  d.upscaleSize = {outputWidth_, outputHeight_};
  d.enableSharpening = false;
  d.frameTimeDelta = s.frameMs;
  d.preExposure = 1.0f;
  d.reset = s.reset;
  d.cameraNear = s.cameraNear;
  d.cameraFar = s.cameraFar;
  d.cameraFovAngleVertical = s.fovY;
  d.viewSpaceToMetersFactor = 1.0f;  // the game's units are metres
  const ffxReturnCode_t result = api_->Dispatch(&context_, &d.header);
  if (result != FFX_API_RETURN_OK) return Fail("ffxDispatch (FSR)", result);
  return true;
}

int FsrD3D12::JitterPhaseCount() {
  if (context_ == nullptr) return 0;
  int32_t count = 0;
  ffxQueryDescUpscaleGetJitterPhaseCount query = {};
  query.header.type = FFX_API_QUERY_DESC_TYPE_UPSCALE_GETJITTERPHASECOUNT;
  query.renderWidth = renderWidth_;
  query.displayWidth = outputWidth_;
  query.pOutPhaseCount = &count;
  return api_->Query(&context_, &query.header) == FFX_API_RETURN_OK ? count : 0;
}

bool FsrD3D12::JitterOffset(int index, int phaseCount, float* x, float* y) {
  if (context_ == nullptr) return false;
  ffxQueryDescUpscaleGetJitterOffset query = {};
  query.header.type = FFX_API_QUERY_DESC_TYPE_UPSCALE_GETJITTEROFFSET;
  query.index = index;
  query.phaseCount = phaseCount;
  query.pOutX = x;
  query.pOutY = y;
  return api_->Query(&context_, &query.header) == FFX_API_RETURN_OK;
}

void FsrD3D12::ReleaseFeature() {
  if (context_ != nullptr) {
    api_->DestroyContext(&context_, nullptr);
    context_ = nullptr;
  }
  version_.clear();
}

void FsrD3D12::Shutdown() {
  ReleaseFeature();
  // The DLLs stay mapped until the process ends: the driver's part of FSR 4 keeps threads and
  // pointers into them.
  delete api_;
  api_ = nullptr;
  device_ = nullptr;
}

}  // namespace dsf_dlss5
