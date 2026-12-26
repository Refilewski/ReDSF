# Rebase (dawniej remaster): nowy silnik dla Driver: San Francisco (projekt fanowski)

Zasady wspólne: `../CLAUDE.md`. Użytkownik na razie sprawdza, **czy to się opłaca**: tanie próby zamiast architektury.

Cel: silnik czytający pliki gry PC 1.04 z własnej kopii użytkownika, z oryginalnymi misjami w Lua. Wzór: BL2_ReBased.

## Stan

| Etap | Co jest | Wynik |
|---|---|---|
| `m1/` | auta w przeglądarce 3D | 450 siatek czyta się bez błędu |
| `m2/` | fragment miasta | 9 komórek z pełnym detalem |
| `m3/` | oryginalne Lua na atrapach silnika | misja 1 przechodzi do końca |
| `m4/` | jazda, kolizje z plików, własna fizyka | „jest o wiele lepiej"; z oryginałem nieporównana |
| `m5/` | logger fizyki z oryginału i serwer MCP `dsf-fizyka` | fizyka liczona w takcie gry i sprawdzona takt po takcie z nagraniami; HUD, kamera i efekty obrazu jak w grze; tej wersji użytkownik jeszcze nie ocenił |
| `m6/` | silnik w Ruście i Vulkanie, zwykły program (`JEDZ.bat`), czyta wprost pliki gry | całe miasto i 150 aut; światło, cienie i odbicia z promieni, niebo z gry i chmury przestrzenne z cieniem, ok. 150 kl./s w 1440p; dwa wyglądy do wyboru, jak w czystej grze na PC i nowoczesny (F2); obraz jak z PS3 albo jak na PC i 19 nastrojów gry (F6-F9); tekstury 4x, własne generowanie klatek i dlss5 przez OpenNR (F3-F5). Użytkownik o wersji w OpenGL: „jest lepiej niz na stronie”; dwóch wyglądów, nieba, chmur i F3-F5 jeszcze nie ocenił |
| `porownaj/` | prawdziwa gra i nasz silnik obok siebie: teleport, to samo auto, 11 widoków, ta sama jazda, MCP `dsf-para` | działa na żywej grze; obraz Original różni się średnio o 0,003-0,018 (na początku 0,05) w 21 miejscach, 4 autach i 19 nastrojach, jazda 1-2 m po 6 s, także po uderzeniu w ścianę; spis reszty różnic w `porownaj/README.md` |
| `share/` | podgląd po angielsku w jednym pliku HTML, bez danych z gry | odbiorca wskazuje folder gry i jedzie, bez instalowania czegokolwiek; działa z dysku w Brave; tekst na Driver Madness w `post.md`, wysyła użytkownik |

**Wznowione 2026-12-26 na prośbę użytkownika.** **Następny krok:** `porownaj/README.md`, „Dalej”: jazda: ruch wzdłuż ściany po uderzeniu i przewracane słupki i budki (na zdjęciach też je widać). Obraz skończony, z zasięgiem cieni i obrazem z konsoli włącznie; czeka na ocenę użytkownika. **Teraz: Modern „ulepszony w chuj”** (prośba użytkownika 2026-12-26), „na grę która wygląda jak na 2026 przystało”. Reszta planów: `m6/README.md`, „Dalej” (tam też opinie z Discorda o wyglądzie). **Od 2026-12-26 tylko Rust (`m6/`)**: wersja web i JS w `m1/`, `m4/` i `m5/` porzucone decyzją użytkownika, nie rozwijać ich i nie naprawiać. Osobno czeka wysłanie `share/dist/dsf-remaster.html` (`m5/README.md`, „Dalej”, punkt 1).
Stara wersja web, z której powstaje `share/`: `python m1/serwer.py 8138`, http://localhost:8138/drive.html.
`lib/`: używane kopie cudzego kodu (driversf-forza, worldlod z dsf-enhanced, Lua 5.1.2; wszystkie MIT).

## Narzędzia: zadanie w toku (stan 2026-12-25)

Zadanie użytkownika w 5 punktach, tylko narzędzia i workflow. Po każdym punkcie zatrzymać się i napisać: co działa, czego nie sprawdzono, co dalej.
Granice: bez zmian fizyki, grafiki, silnika, kodu loggera i plików gry; nie włączać gry; pobranie (plik, źródło, rozmiar), commit i push za zgodą; wpisy `rea` i `dsf-fizyka` w `.mcp.json` bez zmian.

- [x] 1. `python rebase/sprawdz.py [rust|lua|logger] [--zapisz]`: wszystkie testy jedną komendą, punkt odniesienia w `sprawdz.json`.
- [x] 4. x32dbg z własnym MCP (`m5/x32dbg`, opis w skillu `driver-sf`). Test na programie zastępczym przechodzi. **Z grą niesprawdzone**: czy da się podłączyć i czy zniesie to razem z modem i loggerem.
- [x] 2. Nagrywanie jednym kliknięciem: `NAGRAJ.bat` (`m5/nagraj.py`), uruchamia użytkownik. Kopia zapisów, start gry, logger, na końcu nazwa sesji i podsumowanie; do gry już włączonej tylko się podłącza.
  Pilnuje najnowszego procesu `Driver.exe`, a nie samego przyrostu logu (w menu głównym log stoi). Test na programach zastępczych przechodzi (`m5/check_nagraj.py`). **Z grą niesprawdzone.**
- [x] 3. Ghidra MCP 7.2.0 (bethington/ghidra-mcp, Apache-2.0) na projekcie `dsf`, Java 26 wystarcza. Najpierw `m5/ghidra/serwer.ps1` (ok. 5 s, bez okna, tylko 127.0.0.1), potem MCP `ghidra`: `connect_instance project=dsf`,
  kod: `get_functions function=0x… fields=decompiled_code,callers`. Koniec: `serwer.ps1 -Stop` (zapisuje) albo `-Stop -BezZapisu`. Dopóki działa, `dekompiluj.ps1` nie wejdzie do projektu.
  **Nie używać `--expose facade`**: nieznaną nazwę narzędzia zamienia na podobną i tak `decompile_function` usunęło funkcję (`delete_function`). Kopia projektu sprzed MCP: `%USERPROFILE%\ghidra\dsf-kopia-2026-12-25`.
- [ ] 5. Skill i dokumenty: lista testów → `sprawdz.py`, ręczne kroki loggera → skrypt z punktu 2, wybór narzędzia (Ghidra MCP: czytanie i nazywanie kodu; REA: inne pliki; x32dbg: „kto to zapisuje”; logger: pomiary), jedno miejsce na każdą informację, `.gitignore`. Bez dziennika.

Znalezione przy okazji, nienaprawione:
- `m5/README.md` podaje 0-100 km/h 4,67 s i hamowanie 20,6 m, a test daje 4,40 s i 20,8 m. Przyczyna nieznana.

## Zasady projektu

- Folder gry tylko do odczytu. Dane z gry są w `.gitignore` i nigdy nie trafiają do repo.
- Nie publikuj zdekompilowanego kodu ani skryptów Ubisoftu. Nie używaj prototypów z devkitów X360 ani ich symboli.
- Przed użyciem cudzego kodu sprawdź licencję i zapisz źródło.
- Każde ustalenie o formacie oznacz: potwierdzone na plikach / z cudzej dokumentacji / hipoteza.

## Wiadomo już

- Wersje konsolowe (opisy i kod repozytoriów przejrzane 2026-12-25, nic nie uruchamiano): BallisticOK/DriverSFRecomp i YottaImoto/DRVSF-NX to
  rekompilacja X360 (kod maszynowy przepisany na C++, bez nazw), nie czytelne źródła. Wymagają własnej kopii X360.
  DRVSF-NX (GPL-3.0, nie kopiować kodu) ma w `app/src/cpu/dsf_native_hooks.cpp` opisane funkcje drogi/kolizji (BSP) i planowania jazdy AI.
  Do odczytu fizyki pierwszy wybór to PC-towy `Driver.exe` w Ghidrze: na nim działa logger i mamy już adresy.
- dsf-linux nie nadaje się na fork: brak licencji, silnik tylko w binariach (sprawdzone 2026-12-25).
- Windows SDK nie ma na dysku: C++ buduj clangiem z Windhawk (`m5/build.ps1`, `m3/build_lua.sh`), Rust przez `m6/build.ps1` (rust-lld).
- `Install/san_francisco.dngc` jest od 2026-12-25 znów oryginalny (kopia w `_backup/oryginal-mapy/`); wcześniej miał podmieniony połysk 5 tekstur dróg.
- Dokumentacja formatów: `lib/driversf-forza/research/` (dngvehicles, handling, lua-api).
- **Własne miasto obok oryginalnego** (trop z Discorda „driver-chat” od FenderBender, 2026-12-26). Potwierdzone w `Media/ScriptsLuaScripts.fchunk` (`configuration/configs.lua`, `configselector.lua`): konfiguracja startowa podaje pliki
  po nazwie: `City` (`Install\san_francisco.dngc`), `CityAIData` (`Media\san_franciscoAI.fchunk`, 4,4 MB, dane AI dróg), `CityLockingPackage` (`Install\citylocking.sp`), `SpooledVehicles` (`Install\dngvehicles.sp`), `SkyPackage`, `Challenges` i inne.
  Jest też wpis „City Art Dev” z osobnym miastem, AI i blokadami (tych plików w wydanej grze nie ma). Hipoteza: nowy `configEntry` wystarczy, żeby gra wczytała własne miasto bez podmiany oryginału; w grze niesprawdzone. Dla rebase: `san_franciscoAI.fchunk` to miejsce na drogi dla ruchu ulicznego.
- **Nowe ustalenia z xob0t/driversf-forza** (MIT, wydanie v1.0.2 z 2026-12-25; nasza kopia w `lib/` jest z 6 grudnia). Przejrzane 2026-12-26 na GitHubie, nic nie pobrano. Opisy z cudzej dokumentacji, liczby aut policzone na naszych plikach gry (150 aut):
  - `research/handling.md`: brakujące części fizyki są już w `m6` (opis w `m6/README.md`, „Fizyka”). Sprostowanie: moment silnika (p512) działa we wszystkich autach, nie w 23; parametr mówi tylko, w którą stronę kręci się wał.
  - `research/damage.md`, `pdl.md`, `panel-playback.md`: zniszczenia, zawiasy, bryły zderzeń części. `research/traffic.md` i `game/traffic_ai.py`: które auta jeżdżą po której drodze (`san_franciscoAI.fchunk`, sekcja AIEX); samego przebiegu dróg nie opisują.
  - Forki Somemustangidunno: `driversf-forza-custom` (MIT) ma `research/panel-state.md` (część auta: naruszona od 0,19 uszkodzeń, wisi od 0,50, odpada od 0,54-0,80; jeden pomiar autora). Wydanie v1.0.6b (2026-12-26) to tylko poprawka awarii auta SWAT w modzie do gry, silnikowi niepotrzebna. `driversf-felony-scanner` (MIT) to odtwarzacz radia policji; nagrania są z NFS, nie brać.
- Decyzja (2026-12-26): silnik w Ruście i Vulkanie 1.3, bez cudzych bibliotek (`m6/README.md`). Do budowania shaderów potrzebny Vulkan SDK (`%USERPROFILE%\VulkanSDK`, zainstalowany bez wpisów w rejestrze).
- **Nastroje gry** (`moods.lua`, potwierdzone na plikach i filmach): fabuła to „Coma” (ciepła sepia), czas sprzed wypadku to „ClearDay”, wyzwania filmowe mają własne. Każdy podaje światło, niebo, mgłę, ekspozycję i numer tabeli barw; spis 32 tabel jest w `Driver.exe` (0x9E42F0 w pliku). Wersja web i `share/` mają nadal tylko „ClearDay”.
- Mapa światła ulic (528 × 528) obejmuje **600 m**: komórkę 512 m i po 44 m z każdej strony. Potwierdzone na plikach: cienie z promieni zgadzają się z wypalonymi w 97-99 %. Wcześniej cienie leżały nawet 30 m obok. Estakady gra oświetla bez tej mapy.
