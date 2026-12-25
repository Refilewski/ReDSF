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
| `share/` | podgląd po angielsku w jednym pliku HTML, bez danych z gry | odbiorca wskazuje folder gry i jedzie, bez instalowania czegokolwiek; działa z dysku w Brave; tekst na Driver Madness w `post.md`, wysyła użytkownik |

**Następny krok:** `m5/README.md`, „Dalej”, punkt 1: ocena użytkownika i wysłanie `share/dist/dsf-remaster.html`.
Podgląd: `python m1/serwer.py 8138`, http://localhost:8138/drive.html.
`lib/`: używane kopie cudzego kodu (driversf-forza, worldlod z dsf-enhanced, Lua 5.1.2; wszystkie MIT).

## Narzędzia: zadanie w toku (stan 2026-12-25)

Zadanie użytkownika w 5 punktach, tylko narzędzia i workflow. Po każdym punkcie zatrzymać się i napisać: co działa, czego nie sprawdzono, co dalej.
Granice: bez zmian fizyki, grafiki, silnika, kodu loggera i plików gry; nie włączać gry; pobranie (plik, źródło, rozmiar), commit i push za zgodą; wpisy `rea` i `dsf-fizyka` w `.mcp.json` bez zmian.

- [x] 1. `python rebase/sprawdz.py [jazda|lua|logger] [--zapisz]`: wszystkie testy jedną komendą, punkt odniesienia w `sprawdz.json`.
- [x] 4. x32dbg z własnym MCP (`m5/x32dbg`, opis w skillu `driver-sf`). Test na programie zastępczym przechodzi. **Z grą niesprawdzone**: czy da się podłączyć i czy zniesie to razem z modem i loggerem.
- [ ] 2. Nagrywanie jednym kliknięciem, skrypt uruchamia użytkownik: kopia zapisów, start gry, `attach.exe`; gdy log przestaje rosnąć, a gra działa (`Driver.exe` startuje dwa razy), sam podłącza logger ponownie; na końcu nazwa sesji i podsumowanie. Logikę przetestować bez gry.
- [ ] 3. Ghidra MCP: github.com/bethington/ghidra-mcp, wydanie dokładnie pod Ghidrę 12.2. Java 26 zamiast 25 z dokumentacji: sprawdzić, w razie problemu JDK 25 obok, bez zmiany systemowej. Najpierw kopia projektu `dsf` (`%USERPROFILE%\ghidra\dsf`). Wpis `ghidra` w `.mcp.json`, tylko 127.0.0.1. Sprawdzić `m5/ghidra/dekompiluj.ps1` przy otwartej Ghidrze (blokada projektu). Test: odczyt 0x8C0DF0 bez ponownej analizy.
- [ ] 5. Skill i dokumenty: lista testów → `sprawdz.py`, ręczne kroki loggera → skrypt z punktu 2, wybór narzędzia (Ghidra MCP: czytanie i nazywanie kodu; REA: inne pliki; x32dbg: „kto to zapisuje”; logger: pomiary), jedno miejsce na każdą informację, `.gitignore`. Bez dziennika.

Znalezione przy okazji, nienaprawione:
- `node check_drive.js 62 miasto 1` w `m4` pada (ziarna 1, 2, 4): `m1/viewer/vehicle.js:339`, `w.ground` jest null przy `w.touch` ≠ 0. Przez to `sprawdz.py` kończy się kodem 1.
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
- Windows SDK nie ma na dysku: C++ buduj clangiem z Windhawk (`m5/build.ps1`, `m3/build_lua.sh`).
- `Install/san_francisco.dngc` jest zmieniony modem. Oryginał: `_backup/oryginal-mapy/`.
- Dokumentacja formatów: `lib/driversf-forza/research/` (dngvehicles, handling, lua-api).
- Otwarte: Rust + wgpu to propozycja, nie decyzja.
