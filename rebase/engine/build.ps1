# Builds the engine on Windows: target\release\ReDSF.exe (the game) and check.exe (tests). -Arm: the same for Windows on ARM64, in target\aarch64-pc-windows-msvc\release.
# -Public: the program to give away, in target\public\release (with -Arm: target\public\aarch64-pc-windows-msvc\release): without the paths of this computer, which messages of other people's libraries carry.
# Needs Rust, the C++ tools of Visual Studio with the Windows SDK (the linker and libraries; Rust finds them itself) and the Vulkan SDK (shaders, compiled by build.rs). The first build downloads winit and what it needs from crates.io, exactly the versions of Cargo.lock.
# On Linux and macOS this script is not needed: cargo build --release --locked
param([switch]$Arm, [switch]$Public, [Parameter(ValueFromRemainingArguments)]$rest)
$ErrorActionPreference = "Stop"
# A running program cannot be overwritten, but it can be renamed. An open window notices the new ReDSF.exe by itself and starts it at the same place.
$out = Join-Path $PSScriptRoot "target\release"; $exe = "$out\ReDSF.exe"
if (Test-Path $exe) {
    Get-ChildItem $out -Recurse -Filter "ReDSF-old-*.exe" | Remove-Item -ErrorAction SilentlyContinue
    $new = (Get-ChildItem "$PSScriptRoot\src", "$PSScriptRoot\Cargo.toml", "$PSScriptRoot\Cargo.lock" -Recurse -File | Measure-Object LastWriteTime -Maximum).Maximum
    if ($new -gt (Get-Item $exe).LastWriteTime) { foreach ($f in Get-ChildItem $out -Recurse -Filter ReDSF.exe) { try { [IO.File]::Open($f.FullName, "Open", "ReadWrite", "None").Close() } catch { Rename-Item $f.FullName "ReDSF-old-$((Get-Date).Ticks).exe" } } }
}
# The icon and the version of the program, for build.rs
$ico = Join-Path $PSScriptRoot "..\..\docs\icon.ico"; $res = Join-Path $PSScriptRoot "target\dsf.res"; $toml = Join-Path $PSScriptRoot "Cargo.toml"
if (-not (Test-Path $res) -or (Get-Item $res).LastWriteTime -lt ((Get-Item $ico, $toml | Measure-Object LastWriteTime -Maximum).Maximum)) {
    $rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if ($rc) {
        New-Item -ItemType Directory -Force (Split-Path $res) | Out-Null  # not there in a fresh copy of the repository
        $v = [regex]::Match((Get-Content $toml -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value; $n = ($v -replace "-.*") -replace "\.", ","; $n += ",0"; $of = $res -replace "res$", "rc"
        @("1 ICON `"$($ico -replace '\\', '\\')`"", "1 VERSIONINFO FILEVERSION $n PRODUCTVERSION $n FILEOS 0x40004 FILETYPE 1", "BEGIN", 'BLOCK "StringFileInfo" BEGIN BLOCK "040904B0" BEGIN',
            'VALUE "FileDescription", "ReDSF"', 'VALUE "ProductName", "ReDriver San Francisco"', "VALUE `"FileVersion`", `"$v`"", "VALUE `"ProductVersion`", `"$v`"", 'END END', 'BLOCK "VarFileInfo" BEGIN VALUE "Translation", 0x409, 1200 END', "END") | Set-Content $of -Encoding ascii
        & $rc.FullName /nologo /fo $res $of; if ($LASTEXITCODE) { throw "The icon: rc.exe, code $LASTEXITCODE" }
    } else { Write-Warning "No rc.exe from the Windows SDK: the program will have no icon" }
}
if ($Arm -or $Public) { $env:CARGO_INCREMENTAL = "0" }  # to give away: the fastest program, not the fastest build (.cargo\config.toml)
Push-Location $PSScriptRoot   # .cargo\config.toml works only from this folder
if ($Arm) {
    # The library of Rust wants dbghelp.lib, which some Windows SDKs lack for ARM64: made here from the names in the one for x64
    $kit = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\Lib\*\um" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if ($kit -and -not (Test-Path "$kit\arm64\dbghelp.lib")) {
        $vs = Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Tools\MSVC\*\bin\Hostx64\x64" -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1; $made = Join-Path $PSScriptRoot "target\arm64"; New-Item -ItemType Directory -Force $made | Out-Null
        $names = & "$vs\dumpbin.exe" /nologo /exports "$kit\x64\dbghelp.lib" | ForEach-Object { if ($_ -match '^\s+(\d+\s+)?([A-Za-z]\w+)\s*$') { $Matches[2] } } | Where-Object { $_ -notin "ordinal", "Summary" }
        @("LIBRARY dbghelp.dll", "EXPORTS") + $names | Set-Content "$made\dbghelp.def" -Encoding ascii; & "$vs\lib.exe" /nologo "/def:$made\dbghelp.def" /machine:arm64 "/out:$made\dbghelp.lib" | Out-Null; if ($LASTEXITCODE) { throw "dbghelp.lib for ARM64: lib.exe, code $LASTEXITCODE" }
        $env:CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_RUSTFLAGS = "-Ctarget-feature=+crt-static -Lnative=$made"
    }
    $rest = @("--target", "aarch64-pc-windows-msvc") + @($rest | Where-Object { $_ })
}
if ($Public) {
    $cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
    $env:CXXFLAGS_x86_64_pc_windows_msvc = $env:CXXFLAGS_aarch64_pc_windows_msvc = "/d1trimfile:$env:USERPROFILE\"  # Luau is C++, and its checks carry the whole path of each file
    $hide = " --remap-path-prefix=$cargo=cargo --remap-path-prefix=$env:USERPROFILE=home"; $plain = "-Ctarget-feature=+crt-static"; $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $plain + $hide
    $linked = $env:CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_RUSTFLAGS; $env:CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_RUSTFLAGS = $(if ($made) { $linked } else { $plain }) + $hide; $rest = @("--target-dir", "target\public") + @($rest | Where-Object { $_ })
}
try { cargo build --release --locked @rest; if ($LASTEXITCODE) { throw "cargo: code $LASTEXITCODE" } } finally { Pop-Location }
