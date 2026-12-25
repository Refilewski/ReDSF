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
| Ziarno | `src\film_grain.inl`, test `film_grain_test.cpp`, `[Grain]` |
| Tekstury HD | podmiana 2x lub 4x `src\texture_replace.inl`, zrzut `texture_survey.inl` i `texture_dump.h`, testy `tests\texture_*_test.cpp`, ustawienia `[Textures]`; powiększanie `tools\tekstury-hd.py` (Real-ESRGAN w `%USERPROFILE%\realesrgan`); pliki `GAME\dsf_enhanced\textures` |
| Wypukłe fasady, odbudowa rozciągniętych ścian i znacznik odbić | `src\window_parallax.{h,inl}`, test `window_parallax_test.cpp` (też `--gpu`), `[Windows]`; mapa wysokości: `tools\wypuklosci.py` |
| Helper | `dlss5\src\postfx_d3d12.cpp`, `fsr_d3d12.cpp`, `helper_main.cpp`, shadery `dlss5\shaders\`, protokół `dlss5\include\dsf_dlss5_protocol.h` |
| Helper używany w grze | `opennr-test\dsf-dlss5-helper.exe` (wariant `-AppLocalDlls`), wskazany w `GAME\dsf_enhanced.ini`: `HelperPath`, `HelperRuntime` |
| Helper bez NR | `GAME\dlss5\` |
| Skrypty | `tools\` (`klatki-z-mapy.py`: klatki testowe z mapy rebase w przeglądarce, opis w pliku; `install-postfx-test.ps1` wgrywa z kopią i `undo.ps1`; `start-gra.ps1` to `START-GRA.bat`) |
| Analizy kodu gry i SDK | `backups\postfx-reports\` (tylko na dysku, poza repo) |
| Pełna historia | `backups\md-2026-12-25\` (`REPORT.md`, `POSTFX-STATUS.md`, `PLAN-DSF-AMD.md`), czytaj tylko w razie potrzeby |

Nowsza wersja autora: `git subtree pull --prefix=mod/dsf-enhanced https://github.com/xob0t/dsf-enhanced main`. Do jego repo nic nie wysyłaj bez zgody.

## Budowanie i testy

- **Mod x86: `tools\build-mod.ps1`** (ok. 5 s, z 13 testami, wynik w `mod\build`). Kompilator z Visual Studio 18, nagłówki Windows z `%USERPROFILE%\winsdk` (paczki NuGet, bez instalacji w systemie).
  Wgranie: `tools\install-postfx-test.ps1 -AsiOnly -Asi <pełna ścieżka mod\build\dsf_enhanced.asi>`.
- **Helper x64: `tools\build-helper.ps1`** (ok. 5 s, shadery i oba warianty, wynik w `mod\build\helper`, dla `opennr-test` podfolder `applocal`).
  Wgranie wszystkiego: `install-postfx-test.ps1 -Asi … -Helper build\helper\dsf-dlss5-helper.exe -HelperNr build\helper\applocal\dsf-dlss5-helper.exe` (pełne ścieżki).
- Skrypty autora (`dsf-enhanced\build.ps1`, `dlss5\build.ps1`) szukają SDK w systemie, więc bez przeróbki nie ruszą.
  Nie usuwaj `dsf-enhanced\build`, `dist`, `dlss5\build` ani `dlss5\external`: nie ma ich w repo. `build.ps1` autora sam kasuje `build` i `dist`.
- Bez gry (programy z `mod\build\helper`): `dsf-dlss5-offscreen.exe --postfx --relief 1.2` (samo AO: `--ao-only`; klatka z gry: `--replay`) oraz
  `dsf-dlss5-client-test.exe --helper opennr-test\dsf-dlss5-helper.exe --runtime opennr-test\OptiScaler --feature fsr --postfx --width 2560 --height 1440 --out <istniejący folder>` (pełne ścieżki; ok. 20-65 s).
  Bez istniejącego `--out` test pada na `HELLO failed`, bo helper nie może otworzyć logu.
- Gotowe testy moda: `dsf-enhanced\build\*_test.exe`.
- Logi w `GAME`: `dsf_enhanced.log`, `dsf-dlss5-helper.log`, `Driver_d3d9.log`, `Driver.log`. NR: `opennr-test\OptiScaler.log`, `mochizuki_nr.log`.

## Zasady projektu

- Shiny Roads i DriverNGToolkit (źródła w `src\`) usunięto 2026-12-25, a mapa w grze jest znów oryginalna. `install-klimat.ps1` i `build-drivernghook.ps1` wymagają ich ponownego pobrania.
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
- Alfa sceny to znacznik dla helpera: < 0 odbija, 0 szyba auta, > 0 reszta. Jezdnia i chodnik mają nie odbijać: użytkownik nie chce mokrej, „plastikowej" podłogi.
- FSR FG, sprzętowy RT i wyjście HDR: nie robić. POM tylko na fasadach (`[Windows] Relief`). Generator klatek to AFMF 2 w Adrenalinie, bez kodu.
