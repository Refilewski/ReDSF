---
name: driver-sf
description: Przebieg pracy nad Driver San Francisco w tym folderze, dla obu projektów - grafika (mod - FSR, NR, AO, GI, SSR, tekstury HD, menu) i rebase, dawniej remaster (nowy silnik, m1-m5, fizyka, logger, Lua). Użyj, gdy użytkownik mówi "kontynuuj", "wznów", "wznów m5", "odpal grę", "włącz logger", "test w grze", "sprawdź logi", "wgraj", "cofnij", "co dalej", "zapisz stan" albo prosi o zmianę w grafice, fizyce lub silniku tej gry.
---

# Praca nad Driver San Francisco

Fakty i ścieżki są w plikach `CLAUDE.md` i `STATUS.md`. Tu jest tylko kolejność działań.
`ROOT` = folder z `START-GRA.bat`, `GAME` = `ROOT\Driver San Francisco`.

## 1. Wybierz projekt

| Prośba dotyczy | Czytaj, po kolei |
|---|---|
| wyglądu gry, FPS, NR, efektów, tekstur | `mod/CLAUDE.md`, `mod/STATUS.md` |
| nowego silnika, jazdy, kolizji, Lua, loggera, `mN` | `rebase/CLAUDE.md`, `rebase/mN/README.md` |

Samo „kontynuuj" bez projektu: weź ten, którego dotyczyła ostatnia rozmowa lub pamięć. Gdy dalej nie wiadomo, zapytaj.
Nie czytaj plików drugiego projektu ani archiwum `mod/backups/md-*` bez potrzeby.

## 2. Zmiana

1. Zrób najmniejszą rzecz, którą da się ocenić w grze lub w teście. Grafika: zacznij od małej siły i chroń ciepły, zamglony klimat.
2. Kod obu projektów jest w repo `redsf`. Przed większą zmianą sprawdź `git status`; commit i push tylko za zgodą użytkownika.
3. Najpierw przejdź testy bez gry:
   - grafika: testy z sekcji „Budowanie i testy" w `CLAUDE.md`,
   - logger i MCP: `rebase/m5/build.ps1`, potem `python rebase/m5/check_mcp.py`,
   - jazda: w `rebase/m4` `node check_drive.js 62 tor`, `node check_turn.js 62 171`, `node check_collision.js`, `node check_kerb.js`; w `rebase/m5` `python krok.py` i `python odtworz.py`,
   - Lua: w `rebase/m3` `python run.py 150 jedzie` (ma ukończyć misję 1) i `python run.py 150 stoi` (ma nie ukończyć).
4. Wgranie do gry (tylko grafika): `mod/tools/install-postfx-test.ps1`. Robi kopię i `undo.ps1` w `GAME\_backup`.

## 3. Test w grze

Steruje użytkownik. Nie wysyłaj klawiszy ani myszy.

1. Upewnij się, że użytkownik jest przy komputerze. Sprawdź, czy nie działa już `Driver` ani `dsf-dlss5-helper`.
2. Skopiuj zapisy i włącz grę:

   ```powershell
   Copy-Item "$env:USERPROFILE\Documents\Ubisoft\Driver San Francisco" "GAME\_backup\saves-przed-<opis>-$(Get-Date -Format yyyy-MM-dd-HHmmss)" -Recurse
   Start-Process "GAME\Driver.exe" -WorkingDirectory "GAME"
   ```

   Użytkownik może też sam włączyć `START-GRA.bat` (wybór mocy NR, kopia zapisów w środku).
3. Powiedz w kilku punktach, co ma sprawdzić i jakim klawiszem. Potem czekaj na jego słowo.
4. Zamknij grę dopiero, gdy o to poprosi. Przeczytaj logi od chwili tego startu i oddziel to, co widać w logach, od jego oceny obrazu.

### Logger fizyki (rebase)

1. Po starcie gry: `rebase\m5\bin\attach.exe` (czeka na grę do 10 min). Ma wypisać „Logger dziala".
2. `Driver.exe` startuje dwa razy: pierwszy proces znika po ok. 20 s. Jeśli najnowszy plik w `rebase\m5\logs` przestał rosnąć, a gra działa, uruchom `attach.exe` jeszcze raz.
3. Użytkownik jeździ Challengerem, F8 stawia znacznik przed każdą próbą. Lista prób jest w `m5/README.md`.
4. Po jeździe: MCP `dsf-fizyka` (`podsumowanie`, `przebieg`, `zdarzenia`) albo `python rebase/m5/dsflog.py <sesja>`.
5. Zanim użyjesz liczb: krok ma mieć ok. 40 ms, pole `zgodnosc` wartość 1, a auto ma być rozpoznane. Role pól z „?" to hipotezy, sprawdź je na przebiegach.

## 4. Gdy coś się zepsuje

Zamknij grę i uruchom `undo.ps1` z najnowszego `GAME\_backup\<etykieta>-<data>\`. Nie naprawiaj na ślepo w folderze gry.

## 5. Zakończenie (zawsze, także przed przerwą)

1. Zaktualizuj stan **w miejscu**: `mod/STATUS.md` albo `rebase/mN/README.md` i tabelę w `rebase/CLAUDE.md`. Popraw nieaktualne zdania, zamiast dopisywać dziennik. `STATUS.md` ma się mieścić w ok. 80 liniach.
2. Zapisz: co działa, co jest niesprawdzone, ocenę użytkownika jego słowami i jeden następny krok.
3. Posprzątaj po sobie: `bin/obj`, wyniki testów, zrzuty robocze. Cudze lub niejasne pliki do Kosza i tylko za zgodą. `_backup` w grze i kopii kodu nie ruszaj.
