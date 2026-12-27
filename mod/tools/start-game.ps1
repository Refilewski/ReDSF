# Starts the game with a choice of the "DLSS" strength (NR in opennr-test\OptiScaler.ini). START-GAME.bat runs it.
# Copies the saves before the start, and OptiScaler.ini before a change of the strength (backups\nr-strength\).
# For tests: -Choice 2 -NoStart -Ini <copy of the ini>. This file is ASCII only (Windows PowerShell 5.1 reads it).
param(
  [string]$Choice,
  [string]$Ini,
  [double[]]$Own,      # details, light, colour, passes (in place of the questions after O)
  [switch]$NoStart
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$game = Join-Path (Split-Path $root) 'Driver San Francisco'
$saves = "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco"
if (-not $Ini) { $Ini = Join-Path $root 'opennr-test\OptiScaler.ini' }

# Tone = light and shadows of large areas, Colour and Hue = colours: small values keep the mood of the game.
function New-Level($name, $enabled, $strength, $detail, $tone, $colour, $passes) {
  [ordered]@{ Name = $name; Enabled = $enabled; Strength = $strength; Detail = $detail; Tone = $tone; Colour = $colour; Passes = $passes }
}
$levels = [ordered]@{
  '0' = New-Level 'NO DLSS         (only FSR, most FPS)'                          $false 1   1   1    1   1
  '1' = New-Level 'MOOD LIGHT      (gentle details)'                              $true  1   0.9 0.15 0.1 1
  '2' = New-Level 'MOOD            (recommended, as it was so far)'               $true  1   1.3 0.25 0.2 1
  '3' = New-Level 'MOOD STRONG     (many details, colours of the game)'           $true  1   1.8 0.35 0.2 1
  '4' = New-Level 'MOOD x2         (two passes, far fewer FPS)'                   $true  1   1.3 0.25 0.2 2
  '5' = New-Level 'STRONG          (changes light and colours)'                   $true  2   1   1    1   1
  '6' = New-Level 'VERY STRONG     (cold, dark; about 48 FPS, spoils the mood)'   $true  1.5 0.5 1    1   2
}
$names = 'Enabled', 'MochizukiRenoLookMode', 'MochizukiRenoLookStrength', 'MochizukiRenoLookDetail', 'MochizukiRenoLookTone',
  'MochizukiRenoLookColour', 'MochizukiRenoLookHue', 'MochizukiRenoPasses'

function Format-Number([double]$v) { $v.ToString('0.##', [Globalization.CultureInfo]::InvariantCulture) }
function Get-KeyRegex([string]$key) { "(?ms)(^\[DlssNr\][^\r\n]*\r?\n(?:(?!^\[).)*?^$key=)([^\r\n]*)" }
function Get-Current([string]$text) {
  $now = @{}
  foreach ($n in $names) {
    $m = [regex]::Match($text, (Get-KeyRegex $n))
    if (-not $m.Success) { throw "[DlssNr] in $Ini has no key $n." }
    $now[$n] = $m.Groups[2].Value.Trim()
  }
  $now
}
function Get-Values($l) {
  $v = @{ Enabled = "$($l.Enabled)".ToLowerInvariant() }
  if ($l.Enabled) {
    $v.MochizukiRenoLookMode = 'true'
    $v.MochizukiRenoLookStrength = Format-Number $l.Strength
    $v.MochizukiRenoLookDetail = Format-Number $l.Detail
    $v.MochizukiRenoLookTone = Format-Number $l.Tone
    $v.MochizukiRenoLookColour = Format-Number $l.Colour
    $v.MochizukiRenoLookHue = Format-Number $l.Colour
    $v.MochizukiRenoPasses = Format-Number $l.Passes
  }
  $v
}
function Test-Same($values, $now) {
  foreach ($k in $values.Keys) { if ($values[$k] -ne $now[$k]) { return $false } }
  $true
}
function Read-Number([string]$label, [string]$current, [double]$low, [double]$high) {
  while ($true) {
    $t = (Read-Host "  $label ($low-$high), now $current, Enter = no change").Trim().Replace(',', '.')
    if ($t -eq '') { $t = $current }
    $v = 0.0
    if ([double]::TryParse($t, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$v) -and $v -ge $low -and $v -le $high) { return $v }
    Write-Host "  Type a number from $low to $high." -ForegroundColor Yellow
  }
}

if (-not $NoStart -and (Get-Process Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue)) { throw 'The game is already running. Close it and start this file once more.' }
$text = [IO.File]::ReadAllText($Ini)
$now = Get-Current $text

if (-not $PSBoundParameters.ContainsKey('Choice')) {
  Write-Host ''
  Write-Host '  DRIVER SAN FRANCISCO - strength of DLSS (NR)' -ForegroundColor Cyan
  Write-Host ''
  foreach ($k in $levels.Keys) {
    $here = Test-Same (Get-Values $levels[$k]) $now
    Write-Host ("  {0}  {1}{2}" -f $k, $levels[$k].Name, $(if ($here) { '   <- NOW' })) -ForegroundColor $(if ($here) { 'Green' } else { 'Gray' })
  }
  Write-Host '  O  OWN             (set details, light and colour yourself)'
  Write-Host ''
  Write-Host ("  Now: {0}, details {1}, light {2}, colour {3}, passes {4}" -f $(if ($now.Enabled -eq 'true') { 'on' } else { 'off' }),
    $now.MochizukiRenoLookDetail, $now.MochizukiRenoLookTone, $now.MochizukiRenoLookColour, $now.MochizukiRenoPasses)
  Write-Host ''
  do { $Choice = (Read-Host '  Choose 0-6 or O, Enter alone = play without a change').Trim().ToUpperInvariant() } until ($Choice -eq '' -or $Choice -eq 'O' -or $levels.Contains($Choice))
}

$level = $null
if ($Choice -eq 'O') {
  if (-not $Own) {
    Write-Host '  Light and colour near 0 keep the mood of the game, near 1 and above they change it.'
    $Own = @((Read-Number 'Details' $now.MochizukiRenoLookDetail 0 2), (Read-Number 'Light  ' $now.MochizukiRenoLookTone 0 2),
      (Read-Number 'Colour ' $now.MochizukiRenoLookColour 0 2), (Read-Number 'Passes (each one more takes many FPS)' $now.MochizukiRenoPasses 1 3))
  }
  if ($Own.Count -ne 4) { throw '-Own: details, light, colour, passes' }
  $level = New-Level 'OWN' $true 1 $Own[0] $Own[1] $Own[2] ([math]::Round($Own[3]))
} elseif ($Choice -ne '') {
  if (-not $levels.Contains($Choice)) { throw "There is no level $Choice." }
  $level = $levels[$Choice]
}

if ($level) {
  $values = Get-Values $level
  if (Test-Same $values $now) {
    Write-Host '  This strength is already set.'
  } else {
    $dir = Join-Path $root 'backups\nr-strength'
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item -LiteralPath $Ini -Destination (Join-Path $dir "OptiScaler-$(Get-Date -Format yyyyMMdd-HHmmss).ini")
    foreach ($k in $values.Keys) { $text = [regex]::Replace($text, (Get-KeyRegex $k), ('${1}' + $values[$k])) }
    [IO.File]::WriteAllText($Ini, $text)
    Write-Host "  Set: $($level.Name)" -ForegroundColor Green
  }
}

if ($NoStart) { return }
$copy = Join-Path $game "_backup\saves-start-$(Get-Date -Format yyyy-MM-dd-HHmmss)"
Copy-Item -LiteralPath $saves -Destination $copy -Recurse
Write-Host "  Copy of the saves: $copy"
Write-Host '  Starting the game...'
Start-Process -FilePath (Join-Path $game 'Driver.exe') -WorkingDirectory $game
