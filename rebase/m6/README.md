# m6: silnik w Ruście (wznów stąd)

Jazda po mieście z `m1/viewer/drive.html` jako zwykły program na Windows: fizyka, kolizje, kamera, obraz, HUD, dym, nagrywanie.
Czyta te same pliki co wersja web (`m1/viewer/cars`, `city`, `hud`). Tło fizyki, HUD i efektów: `../m5/README.md`.

**Start:** `..\JEDZ.bat` (za pierwszym razem sam buduje). Budowanie: `build.ps1`, kilka sekund.
Klawisze jak w podglądzie (W S A D, spacja, C, R, T, N, Tab, ~), do tego F11 pełny ekran. Auto, miejsce i resztę wybiera się z menu okna.

## Stan (2026-12-25)

| Co | Wynik |
|---|---|
| fizyka i kamera | 2585 odcinków jazdy i 20 000 punktów kolizji: 0 różnic wobec wersji web (największa 9e-12) |
| obraz | 8 ujęć 1280x720, wszystkie 6 aut, 4 miejsca i 3 kamery: średnia różnica 0,05-0,11 na 255, głównie krawędzie liter i mapki |
| dym | porównany na oko (jest losowy), wygląda tak samo |
| szybkość | 240 kl./s w 2560x1440 (tyle ma monitor); sama klatka 0,8 ms na RX 9070; start ok. 1 s |
| okno | menu, F11, zwijanie, zmiana rozmiaru, zmiana aut, nagrywanie: przechodzi |

**Ocena użytkownika (2026-12-25):** „jest lepiej niz na stronie”.

**Niesprawdzone:** rozglądanie się myszą (test wysyłał komunikaty do okna, a użytkownik o tym nie wspomniał); karty NVIDIA i Intel; inny komputer; dłuższa jazda.

Celowe różnice wobec wersji web: poprawiony błąd, przez który `vehicle.js:339` pada przy kole na krawędzi drogi (`w.ground` null), i menu okna zamiast panelu.

## Budowa

- Rust bez żadnych cudzych bibliotek i bez pobierania. OpenGL 3.3 zamiast wgpu: shadery są te same co w wersji web, więc obraz da się porównać piksel w piksel.
- Windows SDK nie ma na dysku. Linkuje `rust-lld`; `build.ps1` bierze biblioteki z Windhawka i Visual Studio (`target/winlib`).
- `vehicle.rs`, `collision.rs`, `camera.rs`: obliczenia, bez grafiki, w tej samej kolejności działań co JS. `screen.rs`: niebo i efekty obrazu. `city.rs`, `carmodel.rs`, `smoke.rs`, `hud.rs`: rysowanie.
  `win.rs`, `gl.rs`: okno i OpenGL. `canvas.rs`: malowanie nieruchomych części HUD. `main.rs`: pętla gry.

## Testy

`python ../sprawdz.py rust`: budowanie, zgodność z wersją web, tor, miasto, zakręty, krawężniki, jeden obraz. Osobno: `target\release\check.exe` (opis w `src/bin/check.rs`).
Zdjęcie bez okna: `target\release\dsf.exe --shot plik.png --car 171 --place 2 --gas 1 --steps 720` (reszta opcji na początku `main.rs`).

Długie jazdy na granicy przyczepności mogą się różnić od JS w ostatniej cyfrze: różnica na 16. miejscu narasta. Sam JS zaburzony o 1e-13 zmienia się tak samo.

## Dalej

1. `m5/krok.py` i `odtworz.py` porównują z nagraniami gry nadal fizykę z JS. Przepiąć je na Rust; do tego czasu zmianę fizyki robić w obu miejscach (`check kroki` pilnuje zgodności).
2. Czytać pliki gry bezpośrednio, bez eksportu Pythonem (`m1/export_*.py`, `m2`). Wtedy program zastąpi też `share/`.
