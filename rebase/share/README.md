# Paczka do wysłania

`python build.py` składa `dist/dsf-remaster.html` (ok. 570 kB): cały podgląd po angielsku w jednym pliku. Wysyła się tylko ten plik.
Tekst na serwer Driver Madness: `post.md` (wysyła użytkownik).

- Odbiorca otwiera plik, za pierwszym razem wskazuje folder gry i po ok. minucie jedzie (u nas 33-40 s). Potem wystarcza „Start driving”.
- W środku nie ma danych z gry. Strona pobiera Pyodide 314.0.8 (Python w przeglądarce, MPL-2.0, 10 MB z cdn.jsdelivr.net) i uruchamia w nim nasze narzędzie:
  `extract.py`, eksportery z m1, m2, m4 i parsery MIT z `modules.txt`. Wynik (202 MB modeli i tekstur) zostaje w pamięci przeglądarki. Internet jest potrzebny tylko za pierwszym razem.
- Zapas, gdy przeglądarka nie da rady: to samo narzędzie jako `dsf-extract.pyz` dla zwykłego Pythona. Jego `dsf-data.bin` nie wolno wysyłać.
- Pyodide działa tylko w wątku typu `module`, a strona otwarta z dysku uruchomi taki tylko z adresu `data:` (nie `blob:`).
- Plik gry, który eksporter zacznie czytać, trzeba dopisać do `NEEDED` w `extract.py`: strona podaje Pythonowi tylko te pliki.
- `build.py` przerywa, gdy w paczce znajdzie dane z gry, plik inny niż `.py` i licencja albo ścieżkę z tego komputera.
- Gdy eksportery dają nowe pliki, podnieść numer `DSFDATA2` w `extract.py` i `page.html`: strona każe wtedy zrobić dane od nowa. Dane sprzed 2026-12-25 (HUD, ziarno) już nie pasują.
- Po każdej zmianie w `../m1/viewer` lub eksporterach złożyć od nowa. Nowy import w eksporterze trzeba dopisać do `modules.txt`.
- Sprawdzone 2026-12-25 w Brave, plik otwarty z dysku: folder gry i folder wyżej, zły folder, brak internetu, ponowne otwarcie, `dsf-data.bin` z Pythona, stary plik danych.
  Dane z przeglądarki a z Pythona: 309 z 316 plików identycznych, 7 różni się zaokrągleniem (do 0,24 mm w mieście). Niesprawdzone: Firefox, inny komputer, gra ze Steam/Ubisoft Connect.
