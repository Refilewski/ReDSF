# Cieply "konsolowy" wyglad: Post Enabled 1.5 (media\SfxMisc.fchunk), nasz tone mapper wylaczony
# i polysk drog z Shiny Roads w wybranej sile. Uzycie: tools\install-klimat.ps1 [-Shine 0.4] (0 = drogi z gry, 1 = pelny mod).
# Nic nie usuwa: poprzednie pliki i zapisy ida do _backup\klimat-<data>, tam tez undo.ps1.
param([ValidateRange(0.0, 1.0)][double]$Shine = 0.4)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
if (-not (Test-Path -LiteralPath (Join-Path $root "src\Shiny-Roads\san_francisco.dngc"))) { throw "Brak mod\src\Shiny-Roads\san_francisco.dngc: pobierz mod Shiny Roads jeszcze raz (usuniety przy sprzataniu 2026-12-25). Nic nie zmieniono." }
$game = Join-Path (Split-Path $root) "Driver San Francisco"
if (Get-Process Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw "Najpierw zamknij gre." }
$sfx = Join-Path $game "media\SfxMisc.fchunk"; $map = Join-Path $game "Install\san_francisco.dngc"; $ini = Join-Path $game "dsf_enhanced.ini"
$ppe = Join-Path $game "PostProcess_Enable_v1.5\media\SfxMisc.fchunk"
if ((Get-FileHash -LiteralPath $ppe).Hash -ne "6F4A8DF613218DD287DFB44D1DC3549DB54DEE5D15A536ABDE9D7CBE864A8F15") { throw "inny plik Post Enabled niz sprawdzony" }

# Oryginalna mapa gry: trzymana raz, zeby kolejne sily liczyc zawsze od niej.
$orig = Join-Path $game "_backup\oryginal-mapy\san_francisco.dngc"
if (-not (Test-Path -LiteralPath $orig)) {
  New-Item -ItemType Directory -Force (Split-Path $orig) | Out-Null
  Copy-Item -LiteralPath $map -Destination $orig
}
$backup = Join-Path $game ("_backup\klimat-" + (Get-Date -Format "yyyy-MM-dd-HHmmss"))
New-Item -ItemType Directory -Path $backup | Out-Null
Copy-Item -LiteralPath "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco" -Destination (Join-Path $backup "saves") -Recurse
$files = @($sfx, $map, $ini)
$before = $files | Get-FileHash -Algorithm SHA256

$new = Join-Path $backup "nowa-mapa.dngc"
$inv = [Globalization.CultureInfo]::InvariantCulture
python -I (Join-Path $PSScriptRoot "shiny-roads-mix.py") $orig (Join-Path $root "src\Shiny-Roads\san_francisco.dngc") $Shine.ToString($inv) $new
if ($LASTEXITCODE -ne 0) { throw "mieszanie polysku nie wyszlo; gra bez zmian" }

Copy-Item -LiteralPath $sfx, $ini -Destination $backup
[IO.File]::WriteAllText((Join-Path $backup "undo.ps1"), @'
# Przywraca pliki sprzed instalacji klimatu; obecne odklada do replaced-<czas>.
$ErrorActionPreference = "Stop"
if (Get-Process Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw "Najpierw zamknij gre." }
$game = Split-Path (Split-Path $PSScriptRoot)
$keep = New-Item -ItemType Directory (Join-Path $PSScriptRoot ("replaced-" + (Get-Date -Format "yyyyMMdd-HHmmss")))
foreach ($p in "media\SfxMisc.fchunk", "Install\san_francisco.dngc", "dsf_enhanced.ini") {
  $old = Join-Path $PSScriptRoot (Split-Path -Leaf $p)
  if (-not (Test-Path -LiteralPath $old)) { throw "brak kopii $old" }
  Move-Item -LiteralPath (Join-Path $game $p) -Destination $keep
  Copy-Item -LiteralPath $old -Destination (Join-Path $game $p)
}
"Przywrocono. Zapisow gry skrypt nie rusza (kopia w saves\)."
'@)
Move-Item -LiteralPath $map -Destination $backup
Move-Item -LiteralPath $new -Destination $map
Copy-Item -LiteralPath $ppe -Destination $sfx -Force

$text = [IO.File]::ReadAllText($ini)
$rx = [regex]"(?ms)(^\[ToneMap\]\r?\n(?:(?!^\[).)*?^Enable=)[^\r\n]*"
if ($rx.Matches($text).Count -ne 1) { throw "brak [ToneMap] Enable w ini" }
[IO.File]::WriteAllText($ini, $rx.Replace($text, '${1}0'))

$after = $files | Get-FileHash -Algorithm SHA256
0..2 | ForEach-Object { [pscustomobject]@{ plik = $files[$_]; przed = $before[$_].Hash; po = $after[$_].Hash } } |
  Tee-Object -Variable rows | Format-List
$rows | Export-Csv -LiteralPath (Join-Path $backup "files.csv") -NoTypeInformation
"Polysk drog: $Shine. Kopia: $backup"
