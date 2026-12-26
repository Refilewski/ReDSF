# Milestone 2: kawałek miasta w przeglądarce 3D

Stan: 25 grudnia 2026. Bez ruchu ulicznego i misji. Jazda i kolizje: `../m4/README.md`.

## Uruchomienie

    python export_city.py                      # okolica startu misji z karetką
    python export_city.py --at 1230 1300       # inne miejsce (x, z w metrach)
    python -m http.server 8137 --bind 127.0.0.1 --directory ../m1/viewer

Potem http://localhost:8137/city.html. Wynik (`m1/viewer/city/`, 156 MB) jest w `.gitignore`:
to dane z gry, nie wolno ich publikować. Potrzebny jest też `m1/viewer/cars/index.js`
(tablica kolorów z `m1/export_car.py`).

Czytana jest oryginalna mapa z `_backup/oryginal-mapy/`, bo ta w `Install/` ma mod Shiny Roads.
Inna mapa lub parser: `DSF_MAP`, `DSF_WORLD_PARSER_DIR`.

Parser formatów: `worldlod` z dsf-enhanced (MIT, https://github.com/xob0t/dsf-enhanced), kopia
w `../lib/worldlod`. Stałe światła: driversf-forza (MIT), `research/paint-re.md`.

## Co jest na ekranie

9 komórek po 512 m z pełnym detalem (1,18 mln trójkątów) i 72 dalsze komórki z samymi bryłami
(0,23 mln). Eksport trwa 2-3 s. Zmierzone 241 kl./s w panelu przeglądarki, 1600 x 900.

## Porównanie z grą

Miejsce „Ulica ze zrzutów z gry" to ulica z `../zrzuty/driver-155546.png` i sąsiednich. Punkt startu
i kierunek jazdy pochodzą ze skryptu misji. Zgadzają się na oko: neon HOTEL, sklep Wonderton
wear, klimatyzator na ścianie, schody przeciwpożarowe, pas trawy, podwójna żółta linia.
Barwy się nie zgadzają: zrzut jest bardziej wyblakły. Prawdopodobnie misja ma własny nastrój
(tu jest ClearDay), a zrzuty są z gry z modami (hipoteza). Pikseli nie porównywano.

## Ustalenia

Potwierdzone na plikach:
- Układ świata jest prawoskrętny, metry, Y w górę. Przy odbiciu napisy wychodzą lustrzane.
- Listy LOD w częściach regionu (maski 2, 4, 8, 16, 6) dopełniają się, a nie zastępują: maska 2
  to pień i kratka drzewa, maska 6 jego korona. `worldlod` bierze jedną (`Part.finest_lod`), przez
  co w tych 9 komórkach gubi 32% trójkątów (789 372 z 1 159 772). Maska 1 to zamiennik na dal.
- Fasady: jedna tekstura 4096 x 4096 z 32 x 32 kafelkami. `POSITION.w` = x * 256 + y kafelka,
  w środku 112 px z ramką 8 px, UV powtarza się wewnątrz kafelka.
- Światło jest wypieczone na trzy sposoby: (1) detale budynków w kolorze wierzchołka, x = niebo,
  y = słońce, z/w = normalna, znak x = znak jej osi Y; (2) bryły budynków w teksturze 512 x 512
  regionu, zielony = niebo, alfa = słońce; (3) ziemia w rzucie z góry 528 x 528 na 600 m
  (44 m zapasu z każdej strony; potwierdzone na plikach: cienie z promieni zgadzają się z mapą w 97-99%), czerwony = niebo, zielony x 2 = słońce z cieniami.
- Jezdnia: tekstura * oznaczenia * 4, na to linie (r = farba, g = połysk, b = krycie).
- Liście to płaskie listki obracane do kamery: POSITION = uv, kąt, rozmiar; NORMAL.yzw = środek.

Z cudzej dokumentacji (worldlod), tu użyte i zgodne z obrazem: rozmieszczenie obiektów w GEBI,
skala pozycji 1/64 m, siatka komórek SCND.

Światło pojedynczych obiektów (`g_vLightMapSingleSample`) ta wersja czyta z mapy z góry w miejscu ich środka. Gra bierze je
z tabeli w GEBI: przesunięcie pod 0x28, 32 bajty na każdy obiekt z bitem 23 w drugim słowie rekordu, +16 otoczenie, +20 słońce
(potwierdzone na plikach i w działającej grze 2026-12-26; tak czyta `m6`).

## Uproszczenia i braki

- Niebo i zasięg mgły są moje. Kolor mgły z ClearDay lekko ocieplony.
- Cienie tylko wypieczone; gra przy kamerze dokłada mapę cieni w czasie rzeczywistym.
- Szyby bez odbić (mapa sześcienna pominięta), sygnalizacja zgaszona, drzewa nie ruszają się.
- Światło liści liczone dla środka listka, bez losowych odchyleń koloru i rozmiaru z gry.
- Daleki teren ma jeden kolor. Brak dalekich drzew. Woda to zwykła tekstura.
- 45 wierzchołków ma w pliku UV = inf; wstawiam 0. 28 siatek bez koloru światła dostaje stałe.
