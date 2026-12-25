# Start 6: a short display mode list from DXVK, so the game accepts 2560x1440.
$ErrorActionPreference = 'Stop'
$work = Split-Path $PSScriptRoot
$game = Join-Path (Split-Path $work) 'Driver San Francisco'
$backup = Join-Path $game '_backup\opennr-2026-12-07'
$docs = "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco"
if (Get-Process -Name 'Driver', 'dsf-dlss5-helper' -ErrorAction Ignore) { throw 'The game or the helper is running.' }

# The logs of start 5 and the saves as they are now.
$logs = Join-Path $backup 'logs-start-5'
New-Item -ItemType Directory -Path $logs | Out-Null
foreach ($name in 'Driver.log', 'Driver_d3d9.log', 'dsf_enhanced.log') { Copy-Item -LiteralPath (Join-Path $game $name) -Destination $logs }
$saves = Join-Path $backup 'saves-start-6'
if (Test-Path -LiteralPath $saves) { throw "$saves already exists." }
Copy-Item -LiteralPath $docs -Destination $saves -Recurse

# dxvk.conf: the original goes to the backup, two lines are added.
$conf = Join-Path $game 'dxvk.conf'
$text = [IO.File]::ReadAllText($conf)
if ($text -match 'modeCountCompatibility|forceAspectRatio') { throw 'dxvk.conf already has the options.' }
Write-Host "dxvk.conf before: $((Get-FileHash -LiteralPath $conf).Hash.ToLower())"
Copy-Item -LiteralPath $conf -Destination (Join-Path $backup 'dxvk.conf')
$text = $text.TrimEnd() + "`r`nd3d9.modeCountCompatibility = True`r`nd3d9.forceAspectRatio = `"16:9`"`r`n"
[IO.File]::WriteAllText($conf, $text)

$gfx = Join-Path $docs 'graphics.ini'
$text = [IO.File]::ReadAllText($gfx)
foreach ($pair in @(@('Fullscreen', 0), @('Width', 2560), @('Height', 1440), @('AntiAliasing', 0))) {
  $pattern = "(?m)^$($pair[0]) = \d+"
  if ([regex]::Matches($text, $pattern).Count -ne 1) { throw "$($pair[0]) not found once in graphics.ini" }
  $text = [regex]::Replace($text, $pattern, "$($pair[0]) = $($pair[1])")
}
[IO.File]::WriteAllText($gfx, $text)

$lines = (Get-Content -LiteralPath (Join-Path $game 'dsf_enhanced.log')).Count
Set-Content -LiteralPath (Join-Path $backup 'log-lines-before-start-6.txt') -Value $lines
Write-Host "log lines before start 6: $lines"
Start-Process -FilePath (Join-Path $game 'Driver.exe') -WorkingDirectory $game
Write-Host 'started'
