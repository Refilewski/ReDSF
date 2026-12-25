# Mod na grafikę: Driver San Francisco na Radeonie

Zasady wspólne: `../CLAUDE.md`. Stan prac i następne zadanie: `STATUS.md`. Nie analizuj od nowa tego, co jest tu opisane.

## Cel (przy każdej zmianie)

1. **Zachować styl gry**: ciepłe, zamglone, żółto-brązowe światło San Francisco.
2. **Ma wyglądać lepiej i nowocześniej**: więcej szczegółów, głębi i lepsze światło, w tym samym stylu.

Gdy efekt zmienia kolory albo nastrój, wybierz słabszą wersję. Nowe efekty zaczynaj od małej siły.
Zły wzór to stary mocny NR: obraz szary, zimny i ciemny, ludzie jak czarne sylwetki, mgła znika.

## Jak to działa

Gra PC 1.04, 32-bit D3D9. Karta RX 9070, **tylko AMD**: DLSS i NGX nie działają (init `0xBAD00001`).

`Driver.exe` → `winmm.dll` (loader ASI) → `dsf_enhanced.asi` + `plugins\DriverNGHook.asi` → DXVK 3.1.1 `d3d9.dll` → Vulkan

- Mod wysyła kolor HDR, głębię i wektory ruchu do 64-bitowego helpera D3D12 `dsf-dlss5-helper.exe`: post-FX i FSR 4.1.2.
- OpenNR (OptiScaler jako `dxgi.dll` w `opennr-test`) przejmuje wywołanie FSR i dodaje NR, odpowiednik „DLSS 5".

## Gdzie co jest (`GAME` = `..\Driver San Francisco`)

| Co | Gdzie |
|---|---|
| Kod moda | `dsf-enhanced\`: git subtree z https://github.com/xob0t/dsf-enhanced (MIT), baza `47316b2`, nasze zmiany od commita `6e5d6c5` |
| Post-FX w modzie | `src\postfx*.{inl,h}`, `menu.inl`, `menu_model.h`, `window_parallax.*`, `dlss5_bridge.inl`, `dlss5_feed.inl` |
| Helper | `dlss5\src\postfx_d3d12.cpp`, `fsr_d3d12.cpp`, `helper_main.cpp`, shadery `dlss5\shaders\`, protokół `dlss5\include\dsf_dlss5_protocol.h` |
| Helper używany w grze | `opennr-test\dsf-dlss5-helper.exe` (wariant `-AppLocalDlls`), wskazany w `GAME\dsf_enhanced.ini`: `HelperPath`, `HelperRuntime` |
| Helper bez NR | `GAME\dlss5\` |
| Skrypty | `tools\` (`install-postfx-test.ps1` wgrywa z kopią i `undo.ps1`; `start-gra.ps1` to `START-GRA.bat`) |
| Analizy kodu gry i SDK | `backups\postfx-reports\` (tylko na dysku, poza repo) |
| Pełna historia | `backups\md-2026-12-25\` (`REPORT.md`, `POSTFX-STATUS.md`, `PLAN-DSF-AMD.md`), czytaj tylko w razie potrzeby |

Nowsza wersja autora: `git subtree pull --prefix=mod/dsf-enhanced https://github.com/xob0t/dsf-enhanced main`. Do jego repo nic nie wysyłaj bez zgody.

## Budowanie i testy

- Mod x86: `dsf-enhanced\build.ps1` (z testami). Helper x64: `dlss5\build.ps1` i `dlss5\build.ps1 -AppLocalDlls`.
- **Uwaga (2026-12-25): na dysku nie ma Windows SDK 10.0.26100**, więc te buildy najpewniej staną na `windows.h`. Trzeba go doinstalować (za zgodą).
  Do tego czasu nie usuwaj `dsf-enhanced\build`, `dist`, `dlss5\build` ani `dlss5\external`: nie ma ich w repo i nie da się ich odtworzyć.
- Bez gry: `dlss5\build\x64\dsf-dlss5-offscreen.exe --postfx --relief 1.2` oraz
  `dlss5\build\x86\dsf-dlss5-client-test.exe --helper opennr-test\dsf-dlss5-helper.exe --runtime opennr-test\OptiScaler --feature fsr --postfx --width 2560 --height 1440 --out <istniejący folder>` (pełne ścieżki; ok. 20-65 s).
  Bez istniejącego `--out` test pada na `HELLO failed`, bo helper nie może otworzyć logu.
- Gotowe testy moda: `dsf-enhanced\build\*_test.exe`.
- Logi w `GAME`: `dsf_enhanced.log`, `dsf-dlss5-helper.log`, `Driver_d3d9.log`, `Driver.log`. NR: `opennr-test\OptiScaler.log`, `mochizuki_nr.log`.

## Zasady projektu

- Shiny Roads i DriverNGToolkit (źródła w `src\`) usunięto 2026-12-25. `install-klimat.ps1` i `build-drivernghook.ps1` wymagają ich ponownego pobrania.
- Kod moda jest na licencji MIT: nie kopiuj kodu GPL z OpenNR i OptiScalera. DLL-i NVIDII nie dodawaj.
- Globalnych warstw Vulkan nie ruszaj (ReShade używają inne gry). `dxvk.conf` zmieniaj tylko za zgodą, z kopią.

## Pułapki

- Pod OpenNR w helperze: tylko bariery TRANSITION, PSO tworzone raz, bez BeginQuery, bundle, render passów i QueryInterface listy poleceń. Tekstury UAV ≤256x256 w R32F, R16F, RG32F NR bierze za ekspozycję: używaj RGBA16F i R8_UNORM. W logu ma być `exposure texture none`.
- Rozdzielczości węższe niż 16:9: mod nie widzi głębi, FSR, NR i post-FX się nie włączają.
- Skalowanie Windows 125%: bez wpisu `HIGHDPIAWARE` (HKCU AppCompatFlags, ustawiony dla obecnej ścieżki gry) gra spada do 800x600. Po przeniesieniu gry wpis trzeba powtórzyć.
- Tone map rozpoznawaj po tabeli stałych, nie po hashu. Teraz to PS `2F0359F4` (Post Enabled 1.5), w wanilii `85C8C224`.
- Kierunek „world up" po wczytaniu przeskakuje na kilka sekund z +Y na -X. Helper to ignoruje (`TrackUp`).
- Start przez launcher uruchamia `Driver.exe` dwa razy; zniknięcie pierwszego procesu to nie awaria.
- `Map failed` w kliencie testowym 1440p oznaczało zapełnione 2 GB; pomaga `/LARGEADDRESSAWARE` w `build.ps1`.
- FSR FG, sprzętowy RT, POM i wyjście HDR: nie robić. Generator klatek to AFMF 2 w Adrenalinie, bez kodu.
