# Builds the engine: target\release\ReDSF.exe (the game) and check.exe (tests). Nothing is downloaded.
# Needs Rust, the C++ tools of Visual Studio with the Windows SDK (the linker and libraries; Rust finds them itself) and the Vulkan SDK (shaders).
$ErrorActionPreference = "Stop"
# Shaders: src\shaders -> target\spv, with the compiler from the Vulkan SDK (vulkan.lunarg.com). Some files are built in a few versions (FORWARD, TRACE, NEAR, MAP).
$sdk = Get-ChildItem "$env:USERPROFILE\VulkanSDK\*\Bin\glslc.exe", "C:\VulkanSDK\*\Bin\glslc.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
if (-not $sdk) { throw "No Vulkan SDK (glslc.exe) in $env:USERPROFILE\VulkanSDK" }
$from = Join-Path $PSScriptRoot "src\shaders"; $to = Join-Path $PSScriptRoot "target\spv"; New-Item -ItemType Directory -Force $to | Out-Null
$shared = (Get-ChildItem "$from\*.glsl" | Measure-Object LastWriteTime -Maximum).Maximum
$jobs = foreach ($f in Get-ChildItem "$from\*.vert", "$from\*.frag", "$from\*.comp") {
    $kinds = @(@($f.Name)); if ($f.Name -in "city.frag", "car.frag") { $kinds += , @("$($f.Name).forward", "-DFORWARD"); if ($f.Name -eq "car.frag") { $kinds += , @("$($f.Name).rays", "-DFORWARD", "-DTRACE") } } elseif ($f.Name -eq "light.comp") { $kinds += , @("$($f.Name).trace", "-DTRACE"); $kinds += , @("$($f.Name).near", "-DNEAR") } elseif ($f.Name -eq "rain.vert") { $kinds += , @("$($f.Name).flat", "-DFLAT") } elseif ($f.Name -eq "sprite.frag") { $kinds += , @("$($f.Name).map", "-DMAP") }
    foreach ($k in $kinds) {
        $k = @($k); $out = "$to\$($k[0]).spv"; if ((Test-Path $out) -and (Get-Item $out).LastWriteTime -gt $f.LastWriteTime -and (Get-Item $out).LastWriteTime -gt $shared) { continue }
        Start-Process $sdk.FullName -ArgumentList (@("--target-env=vulkan1.3", "-O") + @($k | Select-Object -Skip 1) + @("`"$($f.FullName)`"", "-o", "`"$out`"")) -NoNewWindow -PassThru | ForEach-Object { $null = $_.Handle; $_ }
    }
}
foreach ($j in $jobs) { $j.WaitForExit(); if ($j.ExitCode) { $bad = $true } }
if ($bad) { throw "A mistake in the shaders" }
# A running program cannot be overwritten, but it can be renamed. An open window notices the new ReDSF.exe by itself and starts it at the same place.
$out = Join-Path $PSScriptRoot "target\release"; $exe = "$out\ReDSF.exe"
if (Test-Path $exe) {
    Get-ChildItem $out -Recurse -Filter "ReDSF-old-*.exe" | Remove-Item -ErrorAction SilentlyContinue
    $new = (Get-ChildItem "$PSScriptRoot\src", $to, "$PSScriptRoot\Cargo.toml" -Recurse -File | Measure-Object LastWriteTime -Maximum).Maximum
    if ($new -gt (Get-Item $exe).LastWriteTime) { foreach ($f in Get-ChildItem $out -Recurse -Filter ReDSF.exe) { try { [IO.File]::Open($f.FullName, "Open", "ReadWrite", "None").Close() } catch { Rename-Item $f.FullName "ReDSF-old-$((Get-Date).Ticks).exe" } } }
}
# The icon and the version of the program, for build.rs
$ico = Join-Path $PSScriptRoot "..\..\docs\icon.ico"; $res = Join-Path $PSScriptRoot "target\dsf.res"; $toml = Join-Path $PSScriptRoot "Cargo.toml"
if (-not (Test-Path $res) -or (Get-Item $res).LastWriteTime -lt ((Get-Item $ico, $toml | Measure-Object LastWriteTime -Maximum).Maximum)) {
    $rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if ($rc) {
        $v = [regex]::Match((Get-Content $toml -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value; $n = ($v -replace "\.", ",") + ",0"; $of = $res -replace "res$", "rc"
        @("1 ICON `"$($ico -replace '\\', '\\')`"", "1 VERSIONINFO FILEVERSION $n PRODUCTVERSION $n FILEOS 0x40004 FILETYPE 1", "BEGIN", 'BLOCK "StringFileInfo" BEGIN BLOCK "040904B0" BEGIN',
            'VALUE "FileDescription", "ReDSF"', 'VALUE "ProductName", "ReDriver San Francisco"', "VALUE `"FileVersion`", `"$v`"", "VALUE `"ProductVersion`", `"$v`"", 'END END', 'BLOCK "VarFileInfo" BEGIN VALUE "Translation", 0x409, 1200 END', "END") | Set-Content $of -Encoding ascii
        & $rc.FullName /nologo /fo $res $of; if ($LASTEXITCODE) { throw "The icon: rc.exe, code $LASTEXITCODE" }
    } else { Write-Warning "No rc.exe from the Windows SDK: the program will have no icon" }
}
Push-Location $PSScriptRoot   # .cargo\config.toml works only from this folder
try { cargo build --release --offline @args; if ($LASTEXITCODE) { throw "cargo: code $LASTEXITCODE" } } finally { Pop-Location }
