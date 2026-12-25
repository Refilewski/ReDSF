# Milestone 1: spis dngvehicles.sp i auto w przeglądarce 3D

Stan: 25 grudnia 2026.

## Uruchomienie

    python inventory.py                        # out/auta.tsv, out/bloki.tsv
    python export_car.py 62 276 197 148 171 266  # viewer/cars/ (numery z auta.tsv)

    python export_hud.py                       # viewer/hud/ (HUD i dym)
    python serwer.py 8138

Potem otwórz http://localhost:8138. Wersja otwierana z dysku, w jednym pliku: `../share/README.md`.
`viewer/cars/`, `viewer/hud/` i `out/` są w `.gitignore`:
zawierają dane z gry i nie wolno ich publikować.

`gl.js` to kod wspólny dla aut i widoku miasta (`city.html`, dane z `../m2/export_city.py`).

Parser formatów: driversf-forza (MIT, https://github.com/xob0t/driversf-forza), kopia w `../lib/driversf-forza`.
Inne położenie gry lub parsera: zmienne `DSF_GAME_DIR`, `DSF_PARSER_DIR`.

## Ustalenia

Potwierdzone na plikach:
- Gra to 1.04 według `changelog.txt`; sam exe nie ma zasobu z numerem wersji.
  `Driver.exe` różni się od `Driver.exe.Backup` dwoma bajtami: flaga LAA i suma kontrolna.
- `dngvehicles.sp`: 450 VEHC = 150 aut x 3 warianty (pełne, wnętrze, nadwozie), do tego
  SSIC, DMWK, BINF. Wszystkie 450 siatek czyta się bez błędu, indeksy mieszczą się w buforach.
- `GLOBAL_props*` to kolorowy arkusz naklejek z kanałem alfa (`rs_alphablendenable`), a nie
  tekstura jednokanałowa. Tak go bierze `car_render.py` z driversf-forza, dlatego
  `export_car.py` to poprawia.
- `san_francisco.dngc` ma te same bloki siatek i materiałów co auta (533 MDXN, 1020 tekstur).
  Uwaga: ten plik jest zmodyfikowany (mod Shiny Roads, 8 grudnia 2026), więc do
  milestone 2 trzeba oryginału.
- `media/Scripts*.fchunk` zawiera 1598 skompilowanych skryptów Lua 5.1 (`LuaQ`):
  1591 z liczbami 32-bitowymi i 7 (Tutorials) z 64-bitowymi, więc zwykłe Lua 5.1 ich nie wczyta.

Z cudzej dokumentacji (driversf-forza, `research/`): układ bloków, wzory shaderów lakieru,
stałe światła ClearDay, tone mapping i filtr kolorów.

Hipotezy: naklejki mieszane jako SRCALPHA / INVSRCALPHA; przesunięcie głębi wnętrza i
naklejek dobrane na oko.

## Fork dsf-linux czy własny silnik (sprawdzone 25 grudnia 2026)

dsf-linux: brak licencji, a repo zawiera tylko instalator Wine i plugin DSFRemaster.
Natywny silnik jest „built outside this repository” i wydawany wyłącznie jako binaria
dla Linuksa. Nie ma czego forkować. Wniosek: własny kod na bazie driversf-forza (MIT).

## Czego brakuje

- Lampy się nie świecą, brak uszkodzeń, brudu, cieni rzucanych i odbić otoczenia z gry
  (niebo w odbiciach jest zastępcze).
- Z grą porównano jedno auto (276, zrzut `../zrzuty/driver-155625.png`): geometria i naklejki
  zgodne na oko, kolory nie były mierzone.
