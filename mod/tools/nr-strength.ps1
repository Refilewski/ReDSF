# Sila NR ("DLSS 5") w opennr-test\OptiScaler.ini. Uzycie: tools\nr-strength.ps1 1|2|3|5|klimat. Gra musi byc zamknieta.
# 1 = domyslnie; 2 = zmiana modelu x2, ten sam koszt; 3 = dwa przebiegi sieci po x1.5 (ok. +7 ms na klatke w 1440p).
param([Parameter(Mandatory)][ValidateSet('1','2','3','5','klimat')][string]$Level)
$ErrorActionPreference = 'Stop'
if (Get-Process Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw 'Najpierw zamknij gre.' }
$root = Split-Path $PSScriptRoot
$ini = Join-Path $root 'opennr-test\OptiScaler.ini'
$set = @{
  '1' = @{ LookMode='false'; LookStrength='1';   LookDetail='1';   Passes='1'; LookTone='1'; LookColour='1'; LookHue='1' }
  '2' = @{ LookMode='true';  LookStrength='2';   LookDetail='1';   Passes='1'; LookTone='1'; LookColour='1'; LookHue='1' }
  '3' = @{ LookMode='true';  LookStrength='1.5'; LookDetail='0.5'; Passes='2'; LookTone='1'; LookColour='1'; LookHue='1' }
  '5' = @{ LookMode='true';  LookStrength='1.7'; LookDetail='0.5'; Passes='3'; LookTone='1'; LookColour='1'; LookHue='1' } # trzy przebiegi, ok. +14 ms
  # detale z NR, a swiatlo i kolory glownie z gry; jeden przebieg
  'klimat' = @{ LookMode='true'; LookStrength='1'; LookDetail='1.3'; Passes='1'; LookTone='0.25'; LookColour='0.2'; LookHue='0.2' }
}[$Level]
$text = [IO.File]::ReadAllText($ini)
foreach ($k in $set.Keys) {
  $re = "(?m)^MochizukiReno$k=[^\r\n]*"
  if ([regex]::Matches($text, $re).Count -ne 1) { throw "Klucz MochizukiReno$k nie wystepuje dokladnie raz" }
  $text = [regex]::Replace($text, $re, "MochizukiReno$k=$($set[$k])")
}
$bak = Join-Path $root "backups\nr-strength\OptiScaler-$(Get-Date -Format yyyyMMdd-HHmmss).ini"
New-Item -ItemType Directory -Force (Split-Path $bak) | Out-Null
Copy-Item $ini $bak
[IO.File]::WriteAllText($ini, $text)
"NR $Level ustawione. Kopia: $bak"