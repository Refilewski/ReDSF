// Diagnostic only: runs the helper's own Gpu::Create and NgxD3D12::Initialize on every
// hardware adapter, chosen by LUID. Loads no DLSS runtime and skips no trust check.
#include <windows.h>
#include <dxgi1_6.h>
#include <string>
#include "../../repos/dsf-enhanced/dlss5/src/d3d12_util.h"
#include "../../repos/dsf-enhanced/dlss5/src/ngx_d3d12.h"
#include "../../repos/dsf-enhanced/dlss5/src/log.h"
using namespace dsf_dlss5;

int wmain(int argc, wchar_t** argv) {
  if (argc != 3) return 2;  // <runtime dir> <out dir>
  SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS);
  OpenLogFile((std::wstring(argv[2]) + L"/ngx_probe.log").c_str());
  {
    Gpu gpu;
    std::string error;
    const bool ok = gpu.Create(LUID{}, &error);
    Log("Gpu::Create without a LUID (as the offscreen test does): %s", ok ? "ok" : error.c_str());
  }
  Microsoft::WRL::ComPtr<IDXGIFactory6> factory;
  if (FAILED(CreateDXGIFactory2(0, IID_PPV_ARGS(&factory)))) return 3;
  for (UINT i = 0;; ++i) {
    Microsoft::WRL::ComPtr<IDXGIAdapter1> adapter;
    if (FAILED(factory->EnumAdapterByGpuPreference(i, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IID_PPV_ARGS(&adapter)))) break;
    DXGI_ADAPTER_DESC1 d = {};
    adapter->GetDesc1(&d);
    if (d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE) continue;
    Log("adapter %u: %ls, vendor 0x%04X, device 0x%04X, %llu MB, LUID %08lX:%08lX", i, d.Description, d.VendorId, d.DeviceId,
        static_cast<unsigned long long>(d.DedicatedVideoMemory >> 20), static_cast<unsigned long>(d.AdapterLuid.HighPart),
        d.AdapterLuid.LowPart);
    Gpu gpu;
    std::string error;
    if (!gpu.Create(d.AdapterLuid, &error)) {
      Log("  Gpu::Create by LUID: %s", error.c_str());
      continue;
    }
    Log("  Gpu::Create by LUID: ok");
    NgxD3D12 ngx;
    const bool ok = ngx.Initialize(gpu.Device(), argv[1], argv[2], true);
    Log("  NgxD3D12::Initialize: %s", ok ? "ok" : ngx.LastError().c_str());
  }
  return 0;
}
