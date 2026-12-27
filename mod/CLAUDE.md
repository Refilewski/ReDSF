# Graphics mod: Driver San Francisco on a Radeon

Shared rules: `../CLAUDE.md`. State of the work and the next task: `STATUS.md`. Do not analyse again what is described here.

## Goal (in every change)

1. **Keep the style of the game**: the warm, hazy, yellow-brown light of San Francisco.
2. **It should look better and newer**: more detail, depth and better light, in the same style.

When an effect changes the colours or the mood, choose a weaker version. Start new effects weak.
A bad example is the old strong NR: a grey, cold and dark picture, people like black shapes, no haze.

## How it works

The PC game 1.04, 32-bit D3D9. Card RX 9070, **AMD only**: DLSS and NGX do not work (init `0xBAD00001`).

`Driver.exe` → `winmm.dll` (ASI loader) → `dsf_enhanced.asi` + `plugins\DriverNGHook.asi` → DXVK 3.1.1 `d3d9.dll` → Vulkan

- The mod sends HDR colour, depth and motion vectors to the 64-bit D3D12 helper `dsf-dlss5-helper.exe`: post-FX and FSR 4.1.2.
- OpenNR (OptiScaler as `dxgi.dll` in `opennr-test`) takes over the FSR call and adds NR, its version of "DLSS 5".

## Where things are (`GAME` = `..\Driver San Francisco`)

| What | Where |
|---|---|
| The mod's code | `dsf-enhanced\`: a git subtree of https://github.com/xob0t/dsf-enhanced (MIT), base `47316b2`, our changes from commit `6e5d6c5` |
| Post-FX in the mod | `src\postfx*.{inl,h}`, `menu.inl`, `menu_model.h`, `window_parallax.*`, `dlss5_bridge.inl`, `dlss5_feed.inl` |
| Grain | `src\film_grain.inl`, test `film_grain_test.cpp`, `[Grain]` |
| HD textures | replacing 2x or 4x `src\texture_replace.inl`, dump `texture_survey.inl` and `texture_dump.h`, tests `tests\texture_*_test.cpp`, settings `[Textures]`; enlarging `tools\hd-textures.py` (Real-ESRGAN in `%USERPROFILE%\realesrgan`); files `GAME\dsf_enhanced\textures` |
| Facades with depth, repair of stretched walls, the reflection mark | `src\window_parallax.{h,inl}`, test `window_parallax_test.cpp` (also `--gpu`), `[Windows]`; height map: `tools\facade-relief.py` |
| Helper | `dlss5\src\postfx_d3d12.cpp`, `fsr_d3d12.cpp`, `helper_main.cpp`, shaders `dlss5\shaders\`, protocol `dlss5\include\dsf_dlss5_protocol.h` |
| Helper used in the game | `opennr-test\dsf-dlss5-helper.exe` (variant `-AppLocalDlls`), named in `GAME\dsf_enhanced.ini`: `HelperPath`, `HelperRuntime` |
| Helper without NR | `GAME\dlss5\` |
| Scripts | `tools\`: `install-postfx-test.ps1` installs with a copy and `undo.ps1`; `start-game.ps1` is `START-GAME.bat` |
| Analyses of the game's code and SDKs | `backups\postfx-reports\` (only on the disk) |
| Full history | `backups\md-2026-12-25\` (`REPORT.md`, `POSTFX-STATUS.md`, `PLAN-DSF-AMD.md`), read only when needed |

A newer version by the author: `git subtree pull --prefix=mod/dsf-enhanced https://github.com/xob0t/dsf-enhanced main`. Send nothing to the author's repository without consent.

## Building and tests

- **Mod x86: `tools\build-mod.ps1`** (about 5 s, with 13 tests, result in `mod\build`). Visual Studio 18 and the Windows SDK 10.0.26100 (installed 2026-12-27).
  Installing: `tools\install-postfx-test.ps1 -AsiOnly -Asi <full path mod\build\dsf_enhanced.asi>`.
- **Helper x64: `tools\build-helper.ps1`** (about 5 s, shaders and both variants, result in `mod\build\helper`, for `opennr-test` the subfolder `applocal`).
  Installing everything: `install-postfx-test.ps1 -Asi … -Helper build\helper\dsf-dlss5-helper.exe -HelperNr build\helper\applocal\dsf-dlss5-helper.exe` (full paths).
- The author's scripts (`dsf-enhanced\build.ps1`, `dlss5\build.ps1`) look for an SDK in the system. The Windows SDK is installed since 2026-12-27, but they were not tried with it.
  Do not delete `dsf-enhanced\build`, `dist`, `dlss5\build` or `dlss5\external`: they are not in the repository. The author's `build.ps1` deletes `build` and `dist` itself.
- Without the game (programs from `mod\build\helper`): `dsf-dlss5-offscreen.exe --postfx --relief 1.2` (AO alone: `--ao-only`; a frame from the game: `--replay`) and
  `dsf-dlss5-client-test.exe --helper opennr-test\dsf-dlss5-helper.exe --runtime opennr-test\OptiScaler --feature fsr --postfx --width 2560 --height 1440 --out <existing folder>` (full paths; about 20-65 s).
  Without an existing `--out` the test fails with `HELLO failed`, because the helper cannot open its log.
- Ready tests of the mod: `dsf-enhanced\build\*_test.exe`.
- Logs in `GAME`: `dsf_enhanced.log`, `dsf-dlss5-helper.log`, `Driver_d3d9.log`, `Driver.log`. NR: `opennr-test\OptiScaler.log`, `mochizuki_nr.log`.

## Rules of the project

- The mod's code is under the MIT licence: do not copy GPL code from OpenNR or OptiScaler. Do not add NVIDIA's DLLs.
- Do not touch global Vulkan layers (other games use ReShade). Change `dxvk.conf` only with consent and a copy.
- Shiny Roads and the sources of DriverNGToolkit were removed on 2026-12-25; the map in the game is the original again. Old one-time scripts (FSR, SSR and "klimat" installers, NR strength, start 5 and 6, the build of DriverNGHook, the NGX probe, frames from the map in the browser) were removed on 2026-12-27; they are in the git history before that day.

## Traps

- Under OpenNR in the helper: only TRANSITION barriers, PSOs made once, no BeginQuery, bundles, render passes or QueryInterface on the command list. NR takes UAV textures ≤256x256 in R32F, R16F, RG32F for the exposure: use RGBA16F and R8_UNORM. The log should say `exposure texture none`.
- Resolutions narrower than 16:9: the mod does not see the depth, so FSR, NR and post-FX do not switch on.
- Windows scaling of 125 %: without the `HIGHDPIAWARE` entry (HKCU AppCompatFlags, set for the game's present path) the game falls to 800x600. After moving the game the entry has to be made again.
- Recognise the tone map by its table of constants, not by a hash. Now it is PS `2F0359F4` (Post Enabled 1.5), in the plain game `85C8C224`.
- After loading, the "world up" direction jumps for a few seconds from +Y to -X. The helper ignores it (`TrackUp`).
- Started from the launcher, `Driver.exe` runs twice; the first process going away is not a crash.
- `Map failed` in the test client at 1440p meant that 2 GB were full; `/LARGEADDRESSAWARE` in `build.ps1` helps.
- The scene's alpha is a mark for the helper: < 0 reflects, 0 car glass, > 0 the rest. Roads and pavements must not reflect: the user does not want a wet, "plastic" floor.
- FSR FG, hardware RT and HDR output: not to be done. POM only on facades (`[Windows] Relief`). Frame generation is AFMF 2 in Adrenalin, without code.
