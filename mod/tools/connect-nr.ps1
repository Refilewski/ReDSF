# Moves the OpenNR install out of the game folder, puts DXVK back and points dsf_enhanced.ini at the
# helper in opennr-test. Nothing is deleted. Writes undo.ps1 (the state before this script).
$ErrorActionPreference = 'Stop'
$work = Split-Path $PSScriptRoot
$game = Join-Path (Split-Path $work) 'Driver San Francisco'
$test = Join-Path $work 'opennr-test'
$backup = Join-Path $game '_backup\opennr-2026-12-07'
$files = Join-Path $backup 'files'
$dxvkSha = '265888c31ca78dffa290c39cb7e50bfb02762590e41927906e46fb32f01497fa'
$opennrSha = 'b1ad2bd9fab363f2972909cf75964c04fd2d185875607eaa364f721bac390442'

function Get-Sha([string]$path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLower() }

if (Get-Process -Name 'Driver', 'dsf-dlss5-helper' -ErrorAction Ignore) { throw 'The game or the helper is running.' }
if (Test-Path -LiteralPath $files) { throw "$files already exists." }
$dxvk = Get-ChildItem -LiteralPath (Join-Path $game '.amd-nr-x86bridge-backups') -Recurse -Filter 'd3d9.dll' | Select-Object -First 1
if ((Get-Sha $dxvk.FullName) -ne $dxvkSha) { throw 'The DXVK backup does not match.' }
if ((Get-Sha (Join-Path $game 'd3d9.dll')) -ne $opennrSha) { throw 'd3d9.dll is not the OpenNR file.' }

New-Item -ItemType Directory -Force -Path $files | Out-Null
$ini = Join-Path $game 'dsf_enhanced.ini'
Copy-Item -LiteralPath $ini -Destination (Join-Path $backup 'dsf_enhanced.ini')
@('d3d9.dll', 'dsf_enhanced.ini', 'amd-nr-x86bridge.install.json') | ForEach-Object {
  $p = Join-Path $game $_
  [pscustomobject]@{ File = $_; Bytes = (Get-Item -LiteralPath $p).Length; Sha256 = Get-Sha $p }
} | Export-Csv -LiteralPath (Join-Path $backup 'files.csv') -NoTypeInformation

# DXVK is copied first from the installer's backup, which then moves away with the rest.
$dxvkCopy = Join-Path $backup 'd3d9-dxvk-3.1.1.dll'
Copy-Item -LiteralPath $dxvk.FullName -Destination $dxvkCopy
$moved = 'd3d9.dll', 'OptiScaler64', 'amd-nr-x86bridge.install.json', '.amd-nr-x86bridge-backups'
foreach ($name in $moved) { Move-Item -LiteralPath (Join-Path $game $name) -Destination (Join-Path $files $name) -Force }
Copy-Item -LiteralPath $dxvkCopy -Destination (Join-Path $game 'd3d9.dll')
if ((Get-Sha (Join-Path $game 'd3d9.dll')) -ne $dxvkSha) { throw 'DXVK was not restored.' }

# The two helper keys, byte for byte otherwise (the file is ASCII or UTF-8 with CRLF).
$latin = [Text.Encoding]::GetEncoding(28591)
$text = $latin.GetString([IO.File]::ReadAllBytes($ini))
$pairs = @(
  @('HelperPath=dlss5\dsf-dlss5-helper.exe', "HelperPath=$test\dsf-dlss5-helper.exe"),
  @('HelperRuntime=dlss5', "HelperRuntime=$test\OptiScaler")
)
foreach ($pair in $pairs) {
  $hits = [regex]::Matches($text, '(?m)^' + [regex]::Escape($pair[0]) + '(?=\r?$)')
  if ($hits.Count -ne 1) { throw "$($pair[0]): $($hits.Count) matches in the ini." }
  $text = $text.Remove($hits[0].Index, $hits[0].Length).Insert($hits[0].Index, $pair[1])
}
[IO.File]::WriteAllBytes($ini, $latin.GetBytes($text))

# Undo for the ini only: FSR without NR, DXVK stays.
Set-Content -LiteralPath (Join-Path $backup 'undo.ps1') -Encoding utf8 -Value @'
# Turns NR off again: puts back dsf_enhanced.ini with the normal helper (FSR without NR). DXVK stays.
# The OpenNR install that was in the game folder is in files\ beside this script.
$ErrorActionPreference = 'Stop'
if (Get-Process -Name 'Driver', 'dsf-dlss5-helper' -ErrorAction Ignore) { throw 'Close the game first.' }
$game = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$ini = Join-Path $game 'dsf_enhanced.ini'
Move-Item -LiteralPath $ini -Destination (Join-Path $PSScriptRoot ('dsf_enhanced.ini.nr-' + (Get-Date -Format 'yyyyMMdd-HHmmss')))
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'dsf_enhanced.ini') -Destination $ini
Write-Host 'NR is off, FSR uses the normal helper.'
'@
Write-Host 'Done.'
Get-ChildItem -LiteralPath $files -Force | Select-Object Name
