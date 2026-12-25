# Cofa wgranie FSR: nowe pliki przenosi do removed-<czas>, poprzednie wracaja na miejsce. Niczego nie usuwa.
$ErrorActionPreference = "Stop"
if (Get-Process -Name Driver, dsf-dlss5-helper -ErrorAction SilentlyContinue) { throw "Najpierw zamknij gre." }
$game = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$removed = Join-Path $PSScriptRoot ("removed-" + (Get-Date -Format "yyyyMMdd-HHmmss"))
$rows = Import-Csv -LiteralPath (Join-Path $PSScriptRoot "files.csv")
foreach ($row in ($rows | Where-Object stan -eq "po")) {
  $current = Join-Path $game $row.plik
  if (Test-Path -LiteralPath $current) {
    $target = Join-Path $removed $row.plik
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
    Move-Item -LiteralPath $current -Destination $target
  }
  $old = Join-Path $PSScriptRoot ("previous\" + $row.plik)
  if (Test-Path -LiteralPath $old) { Copy-Item -LiteralPath $old -Destination $current }
}
Write-Host "Przywrocono poprzednie pliki. Nowe sa w $removed"
