# Puts a test version of post-FX into the game (AO/GI/SSR in the helper, tone mapper and RCAS in the mod).
# Removes nothing: the earlier files go to _backup\postfx-<date>\previous, the saves to saves\.
# Adds the sections [PostFX], [ToneMap] and [Sharpen] to dsf_enhanced.ini from the ini in the repository (when they are missing)
# and sets the values from -Set in them (for example -Set @{ 'PostFX.Enable'='1'; 'ToneMap.Curve'='aces' }).
param(
  [string]$Game = (Join-Path (Split-Path (Split-Path $PSScriptRoot)) "Driver San Francisco"),
  [string]$Repo = (Join-Path (Split-Path $PSScriptRoot) "dsf-enhanced"),
  [string]$NrDir = (Join-Path (Split-Path $PSScriptRoot) "opennr-test"),
  [string]$Saves = "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco",
  [string]$Asi,           # by default $Repo\build\dsf_enhanced.asi
  [string]$Helper,        # by default $Repo\dlss5\build\x64\dsf-dlss5-helper.exe
  [string]$HelperNr,      # by default $Repo\dlss5\build\x64-applocal\dsf-dlss5-helper.exe
  [string]$Label = "postfx",
  [hashtable]$Set = @{},
  [hashtable]$Extra = @{}, # other files of the game: path inside its folder = source (when undone, new ones go to replaced-<time>)
  [switch]$AsiOnly,       # only dsf_enhanced.asi and the ini, helpers stay
  [switch]$HelpersOnly    # only both helpers and the ini, dsf_enhanced.asi stays
)
$ErrorActionPreference = "Stop"
if ($AsiOnly -and $HelpersOnly) { throw "Use AsiOnly or HelpersOnly, not both." }
$running = Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue |
  Where-Object { $_.Path -and ($_.Path.StartsWith($Game, "OrdinalIgnoreCase") -or $_.Path.StartsWith($NrDir, "OrdinalIgnoreCase")) }
if ($running) { throw "The game or its helper is running; close the game first." }
if (-not $Asi) { $Asi = Join-Path $Repo "build\dsf_enhanced.asi" }
if (-not $Helper) { $Helper = Join-Path $Repo "dlss5\build\x64\dsf-dlss5-helper.exe" }
if (-not $HelperNr) { $HelperNr = Join-Path $Repo "dlss5\build\x64-applocal\dsf-dlss5-helper.exe" }
$needed = @(if ($AsiOnly) { $Asi } elseif ($HelpersOnly) { $Helper, $HelperNr } else { $Asi, $Helper, $HelperNr })
$needed += @($Extra.Values)
foreach ($p in $needed) { if (-not (Test-Path -LiteralPath $p)) { throw "no $p" } }

$stamp = Get-Date -Format "yyyy-MM-dd-HHmmss"
$backup = Join-Path $Game "_backup\$Label-$stamp"
New-Item -ItemType Directory -Path (Join-Path $backup "previous") | Out-Null
Copy-Item -LiteralPath $Saves -Destination (Join-Path $backup "saves") -Recurse

# target -> source
$files = [ordered]@{}
if (-not $HelpersOnly) { $files[(Join-Path $Game "dsf_enhanced.asi")] = $Asi }
if (-not $AsiOnly) {
  $files[(Join-Path $Game "dlss5\dsf-dlss5-helper.exe")] = $Helper
  $files[(Join-Path $NrDir "dsf-dlss5-helper.exe")] = $HelperNr
}
foreach ($name in $Extra.Keys) { $files[(Join-Path $Game $name)] = $Extra[$name] }
function Describe([string]$state, [string]$path) {
  $item = Get-Item -LiteralPath $path
  [pscustomobject]@{ state = $state; file = $path; bytes = $item.Length
    sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }
}
$rows = @()
$i = 0
# OptiScaler.ini only for the copy (the menu under Insert changes the strength of NR in it); undo.ps1 brings it back too.
foreach ($target in @($files.Keys) + (Join-Path $Game "dsf_enhanced.ini") + (Join-Path $NrDir "OptiScaler.ini")) {
  if (Test-Path -LiteralPath $target) {
    $rows += Describe "before" $target
    $i++
    $old = Join-Path $backup ("previous\{0:D2}-{1}" -f $i, (Split-Path -Leaf $target))
    Copy-Item -LiteralPath $target -Destination $old
    [IO.File]::AppendAllText((Join-Path $backup "previous\map.txt"), "$old|$target`r`n")
  } else { [IO.File]::AppendAllText((Join-Path $backup "previous\map.txt"), "|$target`r`n") }
}
foreach ($target in $files.Keys) { New-Item -ItemType Directory -Force -Path (Split-Path $target) | Out-Null; Copy-Item -LiteralPath $files[$target] -Destination $target -Force }

# ini: add missing sections from the repository, then set the values.
$ini = Join-Path $Game "dsf_enhanced.ini"
$text = [IO.File]::ReadAllText($ini)
$repoIni = [IO.File]::ReadAllText((Join-Path $Repo "src\dsf_enhanced.ini"))
foreach ($section in "PostFX", "ToneMap", "Grain", "Sharpen", "Windows", "Menu", "Textures") {
  if ($text -notmatch "(?m)^\[$section\]") {
    $m = [regex]::Match($repoIni, "(?ms)^\[$section\]\r?\n.*?(?=^\[|\z)")
    if (-not $m.Success) { throw "the ini in the repository has no section [$section]" }
    $text = $text.TrimEnd() + "`r`n`r`n" + $m.Value.TrimEnd() + "`r`n"
  }
}
foreach ($key in $Set.Keys) {
  $section, $name = $key.Split(".", 2)
  $rx = "(?ms)(^\[$section\]\r?\n(?:(?!^\[).)*?^$name=)[^\r\n]*"
  if ($text -match $rx) { $text = [regex]::Replace($text, $rx, '${1}' + $Set[$key]) }
  else { $text = [regex]::Replace($text, "(?m)^\[$section\]\r?\n", "[$section]`r`n$name=$($Set[$key])`r`n") }
}
[IO.File]::WriteAllText($ini, $text)
foreach ($target in @($files.Keys) + $ini) { $rows += Describe "after" $target }
$rows | Export-Csv -LiteralPath (Join-Path $backup "files.csv") -NoTypeInformation -Encoding utf8

$undo = @'
# Brings back the files from before this installation of post-FX (the present ones go to replaced-<time>, nothing is removed).
$ErrorActionPreference = "Stop"
if (Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw "Close the game first." }
$keep = Join-Path $PSScriptRoot ("replaced-" + (Get-Date -Format "yyyyMMdd-HHmmss"))
New-Item -ItemType Directory -Path $keep | Out-Null
foreach ($line in Get-Content -LiteralPath (Join-Path $PSScriptRoot "previous\map.txt")) {
  $old, $target = $line.Split("|")
  if (-not $old) { if (Test-Path -LiteralPath $target) { Move-Item -LiteralPath $target -Destination $keep }; continue }
  if (Test-Path -LiteralPath $target) { Copy-Item -LiteralPath $target -Destination (Join-Path $keep (Split-Path -Leaf $old)) }
  Copy-Item -LiteralPath $old -Destination $target -Force
}
Write-Host "The files from before post-FX are back. The saves of the game were not touched (a copy is in saves\)."
'@
[IO.File]::WriteAllText((Join-Path $backup "undo.ps1"), $undo)
$rows | Format-Table state, file, bytes, @{ n = "sha"; e = { $_.sha256.Substring(0, 12) } } -AutoSize
Write-Host "Copy: $backup"
