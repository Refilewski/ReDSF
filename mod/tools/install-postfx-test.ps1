# Wgrywa do gry wersje testowa post-FX (AO/GI/SSR w helperze, tone mapper i RCAS w modzie).
# Nic nie usuwa: poprzednie pliki ida do _backup\postfx-<data>\previous, zapisy do saves\.
# Sekcje [PostFX], [ToneMap] i [Sharpen] dopisuje do dsf_enhanced.ini z ini w repo (jesli ich brak)
# i ustawia w nich wartosci z -Set (np. -Set @{ 'PostFX.Enable'='1'; 'ToneMap.Curve'='aces' }).
param(
  [string]$Game = (Join-Path (Split-Path (Split-Path $PSScriptRoot)) "Driver San Francisco"),
  [string]$Repo = (Join-Path (Split-Path $PSScriptRoot) "dsf-enhanced"),
  [string]$NrDir = (Join-Path (Split-Path $PSScriptRoot) "opennr-test"),
  [string]$Saves = "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco",
  [string]$Asi,           # domyslnie $Repo\build\dsf_enhanced.asi
  [string]$Helper,        # domyslnie $Repo\dlss5\build\x64\dsf-dlss5-helper.exe
  [string]$HelperNr,      # domyslnie $Repo\dlss5\build\x64-applocal\dsf-dlss5-helper.exe
  [string]$Label = "postfx",
  [hashtable]$Set = @{},
  [hashtable]$Extra = @{}, # inne pliki gry: sciezka wzgledem folderu gry = zrodlo (nowe przy cofaniu ida do replaced-<czas>)
  [switch]$AsiOnly,       # tylko dsf_enhanced.asi i ini, helpery bez zmian
  [switch]$HelpersOnly    # tylko oba helpery i ini, dsf_enhanced.asi bez zmian
)
$ErrorActionPreference = "Stop"
if ($AsiOnly -and $HelpersOnly) { throw "AsiOnly i HelpersOnly wykluczaja sie." }
$running = Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue |
  Where-Object { $_.Path -and ($_.Path.StartsWith($Game, "OrdinalIgnoreCase") -or $_.Path.StartsWith($NrDir, "OrdinalIgnoreCase")) }
if ($running) { throw "Gra albo jej helper dziala; najpierw zamknij gre." }
if (-not $Asi) { $Asi = Join-Path $Repo "build\dsf_enhanced.asi" }
if (-not $Helper) { $Helper = Join-Path $Repo "dlss5\build\x64\dsf-dlss5-helper.exe" }
if (-not $HelperNr) { $HelperNr = Join-Path $Repo "dlss5\build\x64-applocal\dsf-dlss5-helper.exe" }
$needed = if ($AsiOnly) { @($Asi) } elseif ($HelpersOnly) { @($Helper, $HelperNr) } else { @($Asi, $Helper, $HelperNr) }
$needed += @($Extra.Values)
foreach ($p in $needed) { if (-not (Test-Path -LiteralPath $p)) { throw "brak $p" } }

$stamp = Get-Date -Format "yyyy-MM-dd-HHmmss"
$backup = Join-Path $Game "_backup\$Label-$stamp"
New-Item -ItemType Directory -Path (Join-Path $backup "previous") | Out-Null
Copy-Item -LiteralPath $Saves -Destination (Join-Path $backup "saves") -Recurse

# cel -> zrodlo
$files = [ordered]@{}
if (-not $HelpersOnly) { $files[(Join-Path $Game "dsf_enhanced.asi")] = $Asi }
if (-not $AsiOnly) {
  $files[(Join-Path $Game "dlss5\dsf-dlss5-helper.exe")] = $Helper
  $files[(Join-Path $NrDir "dsf-dlss5-helper.exe")] = $HelperNr
}
foreach ($name in $Extra.Keys) { $files[(Join-Path $Game $name)] = $Extra[$name] }
function Describe([string]$state, [string]$path) {
  $item = Get-Item -LiteralPath $path
  [pscustomobject]@{ stan = $state; plik = $path; bajty = $item.Length
    sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }
}
$rows = @()
$i = 0
# OptiScaler.ini tylko do kopii (menu pod Insertem zmienia w nim moc NR); undo.ps1 tez go przywraca.
foreach ($target in @($files.Keys) + (Join-Path $Game "dsf_enhanced.ini") + (Join-Path $NrDir "OptiScaler.ini")) {
  if (Test-Path -LiteralPath $target) {
    $rows += Describe "przed" $target
    $i++
    $old = Join-Path $backup ("previous\{0:D2}-{1}" -f $i, (Split-Path -Leaf $target))
    Copy-Item -LiteralPath $target -Destination $old
    [IO.File]::AppendAllText((Join-Path $backup "previous\map.txt"), "$old|$target`r`n")
  } else { [IO.File]::AppendAllText((Join-Path $backup "previous\map.txt"), "|$target`r`n") }
}
foreach ($target in $files.Keys) { New-Item -ItemType Directory -Force -Path (Split-Path $target) | Out-Null; Copy-Item -LiteralPath $files[$target] -Destination $target -Force }

# ini: dopisz brakujace sekcje z repo, potem ustaw wartosci.
$ini = Join-Path $Game "dsf_enhanced.ini"
$text = [IO.File]::ReadAllText($ini)
$repoIni = [IO.File]::ReadAllText((Join-Path $Repo "src\dsf_enhanced.ini"))
foreach ($section in "PostFX", "ToneMap", "Grain", "Sharpen", "Windows", "Menu", "Textures") {
  if ($text -notmatch "(?m)^\[$section\]") {
    $m = [regex]::Match($repoIni, "(?ms)^\[$section\]\r?\n.*?(?=^\[|\z)")
    if (-not $m.Success) { throw "w ini z repo nie ma sekcji [$section]" }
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
foreach ($target in @($files.Keys) + $ini) { $rows += Describe "po" $target }
$rows | Export-Csv -LiteralPath (Join-Path $backup "files.csv") -NoTypeInformation -Encoding utf8

$undo = @'
# Przywraca pliki sprzed tej instalacji post-FX (obecne odklada do replaced-<czas>, nic nie usuwa).
$ErrorActionPreference = "Stop"
if (Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw "Najpierw zamknij gre." }
$keep = Join-Path $PSScriptRoot ("replaced-" + (Get-Date -Format "yyyyMMdd-HHmmss"))
New-Item -ItemType Directory -Path $keep | Out-Null
foreach ($line in Get-Content -LiteralPath (Join-Path $PSScriptRoot "previous\map.txt")) {
  $old, $target = $line.Split("|")
  if (-not $old) { if (Test-Path -LiteralPath $target) { Move-Item -LiteralPath $target -Destination $keep }; continue }
  if (Test-Path -LiteralPath $target) { Copy-Item -LiteralPath $target -Destination (Join-Path $keep (Split-Path -Leaf $old)) }
  Copy-Item -LiteralPath $old -Destination $target -Force
}
Write-Host "Przywrocono pliki sprzed post-FX. Zapisow gry skrypt nie rusza (kopia w saves\)."
'@
[IO.File]::WriteAllText((Join-Path $backup "undo.ps1"), $undo)
$rows | Format-Table stan, plik, bajty, @{ n = "sha"; e = { $_.sha256.Substring(0, 12) } } -AutoSize
Write-Host "Kopia: $backup"
