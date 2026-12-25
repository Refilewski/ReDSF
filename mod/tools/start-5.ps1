# Start 5: the mod build with the extra log lines, the game at 2560x1440 without its own AA.
$ErrorActionPreference = 'Stop'
$work = Split-Path $PSScriptRoot
$game = Join-Path (Split-Path $work) 'Driver San Francisco'
$backup = Join-Path $game '_backup\opennr-2026-12-07'
$docs = "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco"
$new = Join-Path $work 'dsf-enhanced\dist\dsf_enhanced.asi'
if (Get-Process -Name 'Driver', 'dsf-dlss5-helper' -ErrorAction Ignore) { throw 'The game or the helper is running.' }

# The saves, graphics.ini included, as they are now.
$saves = Join-Path $backup 'saves-start-5'
if (Test-Path -LiteralPath $saves) { throw "$saves already exists." }
Copy-Item -LiteralPath $docs -Destination $saves -Recurse
Write-Host "saves: $((Get-ChildItem -LiteralPath $saves -Recurse -File).Count) files"

# The mod: the current file moves to the backup.
$asi = Join-Path $game 'dsf_enhanced.asi'
$old = Join-Path $backup 'asi-start-4'
New-Item -ItemType Directory -Path $old | Out-Null
Write-Host "old asi $((Get-FileHash -LiteralPath $asi).Hash.ToLower())"
Move-Item -LiteralPath $asi -Destination $old
Copy-Item -LiteralPath $new -Destination $asi
Write-Host "new asi $((Get-FileHash -LiteralPath $asi).Hash.ToLower())"

# graphics.ini: the size and the game's AA, and windowed as in the earlier starts.
$gfx = Join-Path $docs 'graphics.ini'
$text = [IO.File]::ReadAllText($gfx)
foreach ($pair in @(@('Fullscreen', 0), @('Width', 2560), @('Height', 1440), @('AntiAliasing', 0))) {
  $pattern = "(?m)^$($pair[0]) = \d+"
  if ([regex]::Matches($text, $pattern).Count -ne 1) { throw "$($pair[0]) not found once in graphics.ini" }
  $text = [regex]::Replace($text, $pattern, "$($pair[0]) = $($pair[1])")
}
[IO.File]::WriteAllText($gfx, $text)
Write-Host $text

$lines = (Get-Content -LiteralPath (Join-Path $game 'dsf_enhanced.log')).Count
Set-Content -LiteralPath (Join-Path $backup 'log-lines-before-start-5.txt') -Value $lines
Write-Host "log lines before start 5: $lines"
Start-Process -FilePath (Join-Path $game 'Driver.exe') -WorkingDirectory $game
Write-Host 'started'
