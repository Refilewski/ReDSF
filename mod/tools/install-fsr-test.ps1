# Wgrywa do gry build z galezi feature/fsr i wlacza [FSR]. Stare pliki przenosi do _backup\fsr-<data>.
param(
  [Parameter(Mandatory)] [string]$Game,
  [Parameter(Mandatory)] [string]$Repo,
  [string]$Saves = ""
)
$ErrorActionPreference = "Stop"
if (Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw "Gra albo helper dziala; najpierw zamknij gre." }
$backup = Join-Path $Game "_backup\fsr-2026-12-07"
if (Test-Path -LiteralPath $backup) { throw "$backup juz istnieje" }
$dist = Join-Path $Repo "dist"
$fsr = Join-Path $Repo "dlss5\external\fidelityfx\signedbin"
$files = [ordered]@{
  "dsf_enhanced.asi"                       = Join-Path $dist "dsf_enhanced.asi"
  "dsf_enhanced.ini"                       = Join-Path $dist "dsf_enhanced.ini"
  "dlss5\dsf-dlss5-helper.exe"             = Join-Path $dist "dlss5\dsf-dlss5-helper.exe"
  "dlss5\README.txt"                       = Join-Path $dist "dlss5\README.txt"
  "dlss5\NVIDIA-RTX-SDKs-LICENSE.txt"      = Join-Path $dist "dlss5\NVIDIA-RTX-SDKs-LICENSE.txt"
  "dlss5\amd_fidelityfx_loader_dx12.dll"   = Join-Path $fsr "amd_fidelityfx_loader_dx12.dll"
  "dlss5\amd_fidelityfx_upscaler_dx12.dll" = Join-Path $fsr "amd_fidelityfx_upscaler_dx12.dll"
}
foreach ($source in $files.Values) { if (-not (Test-Path -LiteralPath $source)) { throw "brak $source" } }
New-Item -ItemType Directory -Path (Join-Path $backup "previous") | Out-Null
if ($Saves) { Copy-Item -LiteralPath $Saves -Destination (Join-Path $backup "saves") -Recurse }

function Describe([string]$state, [string]$name, [string]$path) {
  $item = Get-Item -LiteralPath $path
  [pscustomobject]@{ stan = $state; plik = $name; bajty = $item.Length; wersja = $item.VersionInfo.FileVersion
    sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }
}
$rows = @()
foreach ($name in $files.Keys) {
  $target = Join-Path $Game $name
  if (Test-Path -LiteralPath $target) {
    $rows += Describe "przed" $name $target
    $old = Join-Path $backup "previous\$name"
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $old) | Out-Null
    Move-Item -LiteralPath $target -Destination $old
  }
  New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
  Copy-Item -LiteralPath $files[$name] -Destination $target
}
# Do testu: FSR wlaczony i pomiar czasu klatki w logu.
$ini = Join-Path $Game "dsf_enhanced.ini"
$text = [IO.File]::ReadAllText($ini)
$text = [regex]::Replace($text, '(?m)(^\[FSR\][\s\S]*?^Enable=)0', '${1}1')
$text = [regex]::Replace($text, '(?m)^FrameTimeLog=0', 'FrameTimeLog=1')
[IO.File]::WriteAllText($ini, $text)
foreach ($name in $files.Keys) { $rows += Describe "po" $name (Join-Path $Game $name) }
$rows | Export-Csv -LiteralPath (Join-Path $backup "files.csv") -NoTypeInformation -Encoding utf8
Copy-Item -LiteralPath (Join-Path $PSScriptRoot "undo-fsr-test.ps1") -Destination (Join-Path $backup "undo.ps1")
$rows | Format-Table stan, plik, bajty, wersja, @{ n = "sha"; e = { $_.sha256.Substring(0, 12) } } -AutoSize
