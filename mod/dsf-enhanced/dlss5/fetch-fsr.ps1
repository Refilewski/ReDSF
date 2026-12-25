param(
  [string]$Destination = (Join-Path $PSScriptRoot "external\fidelityfx"),
  # Also download AMD's two signed runtime DLLs (58 MB). The build needs only the headers.
  [switch]$Runtime
)

# Downloads the parts of AMD's FidelityFX SDK the FSR backend (src\fsr_d3d12.cpp) uses, from a
# fixed commit of https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK (release v2.4.0):
# the FSR API headers (MIT) and, with -Runtime, the signed loader and upscaler DLLs. As with
# fetch-sdk.ps1, everything goes into a gitignored folder and is never committed, and each file
# must match its SHA-256 below. The DLL hashes are the ones src\ngx_trust.h accepts.

$ErrorActionPreference = "Stop"

$commit = "7539ae8b6568ad29ed78a753404351daf3b5cca7"
# The headers include each other by relative path, so they keep the SDK's layout.
$files = [ordered]@{
  "api/include/ffx_api.h"           = "4d9dcf243ef5efbf03340a02f16b51a22053243a22e8a9a0b3ce91c26982b4bf"
  "api/include/ffx_api_types.h"     = "53f07c113a9ba493f297656e4481b6539aed0afc9f3cc8da682aa477d270c46c"
  "api/include/dx12/ffx_api_dx12.h" = "c9afbc3c4c673723e9e5369a666f0ff54560543b5a93537f8ff453bf1c3bf530"
  "upscalers/include/ffx_upscale.h" = "13091e7fe5fd9c82b1fb7c044b9f08f664d9653f599d2ea500738709236fca4d"
}
if ($Runtime) {
  $files["signedbin/amd_fidelityfx_loader_dx12.dll"] = "e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb"
  $files["signedbin/amd_fidelityfx_upscaler_dx12.dll"] = "aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace"
}

function Test-Hash([string]$path, [string]$expected) {
  (Test-Path -LiteralPath $path -PathType Leaf) -and
    ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -eq $expected)
}

$fetched = 0
foreach ($source in $files.Keys) {
  $target = Join-Path $Destination ($source -replace "/", "\")
  $expected = $files[$source]
  if (Test-Hash $target $expected) {
    continue
  }
  New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
  Invoke-WebRequest -UseBasicParsing -OutFile $target `
    -Uri "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/$commit/Kits/FidelityFX/$source"
  if (-not (Test-Hash $target $expected)) {
    Remove-Item -LiteralPath $target -Force
    throw "SHA-256 of $source from FidelityFX-SDK@$commit does not match the pinned value; refusing to use it."
  }
  $fetched++
}
Set-Content -LiteralPath (Join-Path $Destination "COMMIT") -Value $commit -Encoding ascii

if ($fetched -ne 0) {
  Write-Host "Fetched $fetched FidelityFX SDK file(s) from FidelityFX-SDK@$commit into $Destination"
}
