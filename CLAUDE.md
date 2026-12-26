# redsf: monorepo Driver: San Francisco, dwa osobne projekty

Odpowiadaj po polsku. Użytkownik ma ograniczony limit: czytaj tylko pliki projektu, którego dotyczy prośba.

| Projekt | Folder | Zacznij od |
|---|---|---|
| **Mod** na grafikę: ładniejszy oryginał na Radeonie (FSR, NR, AO/GI/SSR, menu) | `mod/` | `mod/CLAUDE.md`, potem `STATUS.md` |
| **Rebase** (dawniej remaster): nowy silnik czytający pliki gry | `rebase/` | `rebase/CLAUDE.md`, potem README najnowszego `mN` |

Wspólne: `Driver San Francisco/` (gra), `START-GRA.bat` (start gry z wyborem mocy NR), `.mcp.json` (`dsf-fizyka` z `rebase/m5`).
Repo: https://github.com/Refilewski/redsf (prywatne), gałąź `main`. Gra, `opennr-test`, kopie, nagrania i wyniki budowania są tylko na dysku (`.gitignore`).
Ukryte `opennr-test` to dowiązanie do `mod/opennr-test`: potrzebują go starsze skrypty `undo.ps1` w `_backup`. Nie usuwać.

## Zasady wspólne

1. Projekty są rozdzielone: nie dodawaj zależności między nimi. Rebase ma własne kopie parserów w `rebase/lib`.
2. W folderze gry niczego nie usuwaj. Rebase tylko go czyta. Mod zmienia pliki po kopii do `_backup/<etykieta>-<data>/` z `undo.ps1`.
3. Przed każdym startem gry skopiuj zapisy (`Documents\Ubisoft\Driver San Francisco`). Autozapis raz już przepadł.
4. Gra i klawiatura należą do użytkownika. Claude tylko włącza i zamyka grę oraz czyta logi.
5. Pobieranie, commit, push i zmiany w rejestrze tylko za zgodą.
6. Zbędne pliki przenoś do Kosza, nie kasuj na stałe. Pliki tymczasowe trzymaj poza projektem.
7. Zapisuj na bieżąco wszystko, co potrzebne do wznowienia pracy (stan, ustalenia, decyzje użytkownika, następny krok) w dokumentach projektu i w pamięci. Gdy stan jest zapisany i uznasz to za słuszne, np. po serii zadań albo przed nowym tematem, zaproponuj użytkownikowi `/clear`.

Przebieg pracy (wznowienie, test w grze, zakończenie): skill `driver-sf`.
