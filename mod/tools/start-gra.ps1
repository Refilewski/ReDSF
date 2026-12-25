# Start gry z wyborem mocy "DLSS" (NR w opennr-test\OptiScaler.ini). Uruchamia go START-GRA.bat.
# Przed startem kopiuje zapisy gry, a przed zmiana mocy takze OptiScaler.ini (backups\nr-strength\).
# Do testow: -Choice 2 -NoStart -Ini <kopia ini>. Plik tylko w ASCII (czyta go Windows PowerShell 5.1).
param(
  [string]$Choice,
  [string]$Ini,
  [double[]]$Own,      # szczegoly, swiatlo, kolor, przebiegi (zamiast pytan przy W)
  [switch]$NoStart
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$game = Join-Path (Split-Path $root) 'Driver San Francisco'
$saves = "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco"
if (-not $Ini) { $Ini = Join-Path $root 'opennr-test\OptiScaler.ini' }

# Tone = swiatlo i cienie duzych obszarow, Colour i Hue = kolory: male wartosci zostawiaja klimat gry.
function New-Level($name, $enabled, $strength, $detail, $tone, $colour, $passes) {
  [ordered]@{ Name = $name; Enabled = $enabled; Strength = $strength; Detail = $detail; Tone = $tone; Colour = $colour; Passes = $passes }
}
$levels = [ordered]@{
  '0' = New-Level 'BEZ DLSS        (sam FSR, najwiecej FPS)'                     $false 1   1   1    1   1
  '1' = New-Level 'KLIMAT LEKKI    (delikatne szczegoly)'                        $true  1   0.9 0.15 0.1 1
  '2' = New-Level 'KLIMAT          (polecane, tak bylo do tej pory)'             $true  1   1.3 0.25 0.2 1
  '3' = New-Level 'KLIMAT MOCNY    (duzo szczegolow, kolory gry)'                $true  1   1.8 0.35 0.2 1
  '4' = New-Level 'KLIMAT x2       (dwa przebiegi, duzo mniej FPS)'              $true  1   1.3 0.25 0.2 2
  '5' = New-Level 'MOCNY           (zmienia swiatlo i kolory)'                   $true  2   1   1    1   1
  '6' = New-Level 'BARDZO MOCNY    (zimny, ciemny; ok. 48 FPS, psuje klimat)'    $true  1.5 0.5 1    1   2
}
$names = 'Enabled', 'MochizukiRenoLookMode', 'MochizukiRenoLookStrength', 'MochizukiRenoLookDetail', 'MochizukiRenoLookTone',
  'MochizukiRenoLookColour', 'MochizukiRenoLookHue', 'MochizukiRenoPasses'

function Format-Number([double]$v) { $v.ToString('0.##', [Globalization.CultureInfo]::InvariantCulture) }
function Get-KeyRegex([string]$key) { "(?ms)(^\[DlssNr\][^\r\n]*\r?\n(?:(?!^\[).)*?^$key=)([^\r\n]*)" }
function Get-Current([string]$text) {
  $now = @{}
  foreach ($n in $names) {
    $m = [regex]::Match($text, (Get-KeyRegex $n))
    if (-not $m.Success) { throw "W [DlssNr] w $Ini nie ma klucza $n." }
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
    $t = (Read-Host "  $label ($low-$high), teraz $current, Enter = bez zmiany").Trim().Replace(',', '.')
    if ($t -eq '') { $t = $current }
    $v = 0.0
    if ([double]::TryParse($t, [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$v) -and $v -ge $low -and $v -le $high) { return $v }
    Write-Host "  Wpisz liczbe od $low do $high." -ForegroundColor Yellow
  }
}

if (-not $NoStart -and (Get-Process Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue)) { throw 'Gra juz dziala. Zamknij ja i uruchom ten plik jeszcze raz.' }
$text = [IO.File]::ReadAllText($Ini)
$now = Get-Current $text

if (-not $PSBoundParameters.ContainsKey('Choice')) {
  Write-Host ''
  Write-Host '  DRIVER SAN FRANCISCO - moc DLSS (NR)' -ForegroundColor Cyan
  Write-Host ''
  foreach ($k in $levels.Keys) {
    $here = Test-Same (Get-Values $levels[$k]) $now
    Write-Host ("  {0}  {1}{2}" -f $k, $levels[$k].Name, $(if ($here) { '   <- TERAZ' })) -ForegroundColor $(if ($here) { 'Green' } else { 'Gray' })
  }
  Write-Host '  W  WLASNE          (ustaw sam szczegoly, swiatlo, kolor)'
  Write-Host ''
  Write-Host ("  Teraz: {0}, szczegoly {1}, swiatlo {2}, kolor {3}, przebiegi {4}" -f $(if ($now.Enabled -eq 'true') { 'wlaczone' } else { 'wylaczone' }),
    $now.MochizukiRenoLookDetail, $now.MochizukiRenoLookTone, $now.MochizukiRenoLookColour, $now.MochizukiRenoPasses)
  Write-Host ''
  do { $Choice = (Read-Host '  Wybierz 0-6 albo W, sam Enter = graj bez zmian').Trim().ToUpperInvariant() } until ($Choice -eq '' -or $Choice -eq 'W' -or $levels.Contains($Choice))
}

$level = $null
if ($Choice -eq 'W') {
  if (-not $Own) {
    Write-Host '  Swiatlo i kolor blisko 0 zostawiaja klimat gry, blisko 1 i wyzej go zmieniaja.'
    $Own = @((Read-Number 'Szczegoly' $now.MochizukiRenoLookDetail 0 2), (Read-Number 'Swiatlo  ' $now.MochizukiRenoLookTone 0 2),
      (Read-Number 'Kolor    ' $now.MochizukiRenoLookColour 0 2), (Read-Number 'Przebiegi (kazdy kolejny mocno obniza FPS)' $now.MochizukiRenoPasses 1 3))
  }
  if ($Own.Count -ne 4) { throw '-Own: szczegoly, swiatlo, kolor, przebiegi' }
  $level = New-Level 'WLASNE' $true 1 $Own[0] $Own[1] $Own[2] ([math]::Round($Own[3]))
} elseif ($Choice -ne '') {
  if (-not $levels.Contains($Choice)) { throw "Nie ma poziomu $Choice." }
  $level = $levels[$Choice]
}

if ($level) {
  $values = Get-Values $level
  if (Test-Same $values $now) {
    Write-Host '  Ta moc jest juz ustawiona.'
  } else {
    $dir = Join-Path $root 'backups\nr-strength'
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item -LiteralPath $Ini -Destination (Join-Path $dir "OptiScaler-$(Get-Date -Format yyyyMMdd-HHmmss).ini")
    foreach ($k in $values.Keys) { $text = [regex]::Replace($text, (Get-KeyRegex $k), ('${1}' + $values[$k])) }
    [IO.File]::WriteAllText($Ini, $text)
    Write-Host "  Ustawione: $($level.Name)" -ForegroundColor Green
  }
}

if ($NoStart) { return }
$copy = Join-Path $game "_backup\saves-start-$(Get-Date -Format yyyy-MM-dd-HHmmss)"
Copy-Item -LiteralPath $saves -Destination $copy -Recurse
Write-Host "  Kopia zapisow: $copy"
Write-Host '  Uruchamiam gre...'
Start-Process -FilePath (Join-Path $game 'Driver.exe') -WorkingDirectory $game
