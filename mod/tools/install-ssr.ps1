# Czeka, az gra i helper sie zamkna, i wgrywa helpery z SSR (biezacy build z dsf-enhanced) przez
# install-postfx-test.ps1: kopia plikow i zapisow plus undo.ps1 w GAME\_backup\ssr-<data>\.
# dsf_enhanced.asi nie jest ruszany (-HelpersOnly).
param([double]$Strength = 0.6, [double]$Wetness = 0.4)
$ErrorActionPreference = "Stop"
$inv = [Globalization.CultureInfo]::InvariantCulture
while (Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { Start-Sleep -Seconds 2 }
Start-Sleep -Seconds 1
& (Join-Path $PSScriptRoot "install-postfx-test.ps1") -Label "ssr" -HelpersOnly `
  -Set @{ 'PostFX.SSR' = '1'; 'PostFX.SSRStrength' = $Strength.ToString($inv); 'PostFX.SSRWetness' = $Wetness.ToString($inv) }
