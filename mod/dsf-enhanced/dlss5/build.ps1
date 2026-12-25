param(
  # Skip the 32-bit protocol test client (needs the x86 toolchain).
  [switch]$SkipClient,
  # Also build the helper that OpenNR runs in game into build\x64-applocal: linked with
  # /DEPENDENTLOADFLAG:0, so its DLL imports may come from its own folder, where OptiScaler's dxgi.dll
  # sits. The default helper (build\x64) takes them from System32 only.
  [switch]$AppLocalDlls
)

# Builds the x64 DLSS 5 helper, its offscreen test and the x86 protocol test client with
# the VS 2022 toolchain into dlss5\build. fetch-sdk.ps1 runs first on every build: it checks
# the pinned DLSS SDK headers and static NGX loader by SHA-256 and downloads any file that
# is missing or does not match. Nothing from NVIDIA is committed.

$ErrorActionPreference = "Stop"

$root = $PSScriptRoot
$build = Join-Path $root "build"
$sdk = Join-Path $root "external\dlss-sdk"
& (Join-Path $root "fetch-sdk.ps1") -Destination $sdk
# The FSR API headers, pinned the same way. AMD's DLLs are loaded at run time and not needed here.
$ffx = Join-Path $root "external\fidelityfx"
& (Join-Path $root "fetch-fsr.ps1") -Destination $ffx
$x64 = Join-Path $build "x64"
$x86 = Join-Path $build "x86"
$x64AppLocal = Join-Path $build "x64-applocal"
$shaderOut = Join-Path $x64 "shaders"
foreach ($dir in @($x64, $x86, $shaderOut)) {
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
}
if ($AppLocalDlls) {
  New-Item -ItemType Directory -Force -Path $x64AppLocal | Out-Null
}

$vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
if (-not (Test-Path -LiteralPath $vswhere)) {
  throw "vswhere.exe is missing; install the Visual Studio 2022 C++ build tools."
}
$installationPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $installationPath) {
  throw "Could not find a Visual Studio installation with the C++ tools."
}
$vcvarsall = Join-Path $installationPath "VC\Auxiliary\Build\vcvarsall.bat"

# vcvarsall runs vswhere by name, so its folder must be on PATH. Set it in this process's
# environment, which cmd inherits, rather than on the cmd line.
$installerDir = Split-Path -Parent $vswhere
if (($env:PATH -split ";") -notcontains $installerDir) {
  $env:PATH = "$env:PATH;$installerDir"
}

# The post-FX compute shaders (src\postfx_d3d12.*), compiled ahead of time so the helper needs no
# shader compiler at run time: dxc from the Windows SDK that vcvarsall selects, shader model 6.6,
# into headers holding the bytecode as g_<Entry>. dxil.dll must sit next to dxc.exe: without it the
# DXIL is not signed and D3D12 refuses to create the pipelines.
$postFxShaders = @(
  @{ File = "postfx_prepass.hlsl"; Entry = "PrepassCS" },
  @{ File = "postfx_downsample.hlsl"; Entry = "DownsampleCS" },
  @{ File = "postfx_gtao.hlsl"; Entry = "GtaoCS" },
  @{ File = "postfx_ao_temporal.hlsl"; Entry = "AoTemporalCS" },
  @{ File = "postfx_ao_filter.hlsl"; Entry = "AoFilterCS" },
  @{ File = "postfx_gi_trace.hlsl"; Entry = "GiTraceCS" },
  @{ File = "postfx_gi_temporal.hlsl"; Entry = "GiTemporalCS" },
  @{ File = "postfx_gi_blur.hlsl"; Entry = "GiBlurCS" },
  @{ File = "postfx_gi_filter.hlsl"; Entry = "GiFilterCS" },
  @{ File = "postfx_ssr_trace.hlsl"; Entry = "SsrTraceCS" },
  @{ File = "postfx_ssr_temporal.hlsl"; Entry = "SsrTemporalCS" },
  @{ File = "postfx_ssr_filter.hlsl"; Entry = "SsrFilterCS" },
  @{ File = "postfx_shafts_mask.hlsl"; Entry = "ShaftsMaskCS" },
  @{ File = "postfx_shafts_blur.hlsl"; Entry = "ShaftsBlurCS" },
  @{ File = "postfx_contact_trace.hlsl"; Entry = "ContactTraceCS" },
  @{ File = "postfx_contact_filter.hlsl"; Entry = "ContactFilterCS" },
  @{ File = "postfx_composite.hlsl"; Entry = "CompositeCS" })
$dxc = (cmd /d /c "call `"$vcvarsall`" x64 >nul && where dxc.exe" | Select-Object -First 1)
if (-not $dxc -or -not (Test-Path -LiteralPath $dxc)) {
  throw "dxc.exe was not found after vcvarsall x64; install a Windows SDK (10.0.26100 was tested)."
}
if (-not (Test-Path -LiteralPath (Join-Path (Split-Path -Parent $dxc) "dxil.dll"))) {
  throw "dxil.dll is missing next to $dxc; without it the shaders would not be signed."
}
foreach ($s in $postFxShaders) {
  $header = Join-Path $shaderOut "$($s.Entry).h"
  & $dxc -T cs_6_6 -E $s.Entry -HV 2021 -O3 -WX -Qstrip_debug -Qstrip_reflect -Fh $header -Vn "g_$($s.Entry)" (Join-Path $root "shaders\$($s.File)")
  if ($LASTEXITCODE -ne 0) {
    throw "Compiling shaders\$($s.File) ($($s.Entry)) failed with exit code $LASTEXITCODE"
  }
}

$common = @("/nologo", "/std:c++17", "/EHsc", "/O2", "/MT", "/W3", "/DUNICODE", "/D_UNICODE", "/DNOMINMAX",
  "/DWIN32_LEAN_AND_MEAN", "/D_CRT_SECURE_NO_WARNINGS", "/I`"$root\include`"")
$ngx = @("/I`"$sdk\include`"", "/I`"$ffx`"", "/I`"$shaderOut`"")
$shared = @("src\nr_d3d12.cpp", "src\sr_d3d12.cpp", "src\fsr_d3d12.cpp", "src\ngx_d3d12.cpp", "src\ngx_trust.cpp", "src\d3d12_util.cpp",
  "src\postfx_d3d12.cpp") | ForEach-Object { "`"$root\$_`"" }
$ngxLibs = @("`"$sdk\lib\nvsdk_ngx_s.lib`"", "d3d12.lib", "dxgi.lib", "advapi32.lib", "user32.lib", "ole32.lib")

# One cl invocation per target, its arguments in a response file so paths need no shell quoting.
# /DEPENDENTLOADFLAG:0x800 (LOAD_LIBRARY_SEARCH_SYSTEM32) makes the loader resolve the
# executables' DLL imports (d3d12, dxgi, wintrust, ...) from System32 only, never from the
# application folder. $loadFlag 0 is the OpenNR variant (-AppLocalDlls).
# /LARGEADDRESSAWARE (the x64 default) gives the x86 client 4 GB: the D3D11 driver's upload copies of
# 1440p frames fill 2 GB within 24 frames.
function Invoke-Cl([string]$arch, [string]$name, [string[]]$arguments, [string]$outDir = (Join-Path $build $arch), [string]$loadFlag = "0x800") {
  $rsp = Join-Path $outDir "$name.rsp"
  $all = $common + $arguments + @("/Fo`"$outDir\\`"", "/Fe`"$outDir\$name.exe`"")
  Set-Content -LiteralPath $rsp -Value ($all -join "`r`n") -Encoding ascii
  $machine = if ($arch -eq "x64") { "X64" } else { "X86" }
  cmd /d /c "call `"$vcvarsall`" $arch >nul && cl @`"$rsp`" /link /MACHINE:$machine /LARGEADDRESSAWARE /DEPENDENTLOADFLAG:$loadFlag"
  if ($LASTEXITCODE -ne 0) {
    throw "Building $name ($arch) failed with exit code $LASTEXITCODE"
  }
}

$offscreen = @("`"$root\tests\offscreen_test.cpp`"", "`"$root\tests\synthetic_scene.cpp`"", "`"$root\src\image_io.cpp`"")
Invoke-Cl "x64" "dsf-dlss5-offscreen" ($ngx + $offscreen + $shared + $ngxLibs)
Invoke-Cl "x64" "dsf-dlss5-helper" ($ngx + @("`"$root\src\helper_main.cpp`"") + $shared + $ngxLibs)
if ($AppLocalDlls) {
  Invoke-Cl "x64" "dsf-dlss5-helper" ($ngx + @("`"$root\src\helper_main.cpp`"") + $shared + $ngxLibs) $x64AppLocal "0"
}
Invoke-Cl "x64" "dsf-dlss5-gpu-wait-test" (@("`"$root\tests\gpu_wait_test.cpp`"", "`"$root\src\d3d12_util.cpp`"", "d3d12.lib", "dxgi.lib"))
if (-not $SkipClient) {
  $client = @("`"$root\tests\client_test.cpp`"", "`"$root\tests\synthetic_scene.cpp`"", "`"$root\src\image_io.cpp`"")
  Invoke-Cl "x86" "dsf-dlss5-client-test" ($client + @("d3d11.lib", "dxgi.lib", "user32.lib", "ole32.lib"))
}

Write-Host "Built the DLSS 5 helper and tests in $build"
if ($AppLocalDlls) {
  Write-Host "Built the OpenNR helper (/DEPENDENTLOADFLAG:0) in $x64AppLocal"
}
