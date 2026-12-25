# Milestone 4 (próba): jazda po mieście w przeglądarce

Stan: 25 grudnia 2026. Auto, miasto i kolizje z plików gry, prosta własna fizyka. Bez misji,
ruchu ulicznego, dźwięku i uszkodzeń.

## Uruchomienie

    python ../m1/export_car.py 62 276 197 148 171 266   # auta z kołami i parametrami jazdy
    python ../m2/export_city.py                         # miasto
    python export_collision.py                          # kolizje tych samych komórek
    python ../m1/serwer.py 8138

Potem http://localhost:8138/drive.html. W/S/A/D albo strzałki, spacja: hamulec ręczny,
C: kamera, R: na koła, T: na start, N: nagrywanie (`m5/podglad.py`), mysz: rozglądanie. Po `export_city.py --at ...` trzeba
powtórzyć `export_collision.py`, a miejsca startu w `drive.js` przestaną pasować.
Wyniki eksportu są w `.gitignore` (dane z gry).

Sprawdzenia bez przeglądarki (części niezależne, można puścić równolegle):

    node check_collision.js
    node check_drive.js 62 tor
    node check_drive.js 62 miasto 1
    node check_turn.js 62 171                 # zakręty i drift kontra pomiary oryginału

## Pliki

`m1/viewer/`: `collision.js` czyta kolizje, `vehicle.js` liczy fizykę (oba bez DOM), `drive.js`
to strona. `cityworld.js` i `carmodel.js` rysują miasto i auta dla wszystkich trzech stron.

## Wyniki

Kolizje (9 komórek, 1,5 MB):
- 11 834 punkty widocznych jezdni: mediana różnicy wysokości 7,7 mm, 99,95% w granicy 5 cm.
- 6000 prostych z jezdni w losowe strony: 18 (0,3%) kończy się dziurą bez ściany, większość
  koło (232, 18, 1484).
- 60 minut losowej jazdy Challengerem, 55 km, do 191 km/h: środek auta był w ścianie przez
  2 kroki po 1/240 s, 2 razy wpadł w dziurę koło (203, 19, 1485) i wrócił sam.

Jazda (Challenger, id 62):
- Koła w spoczynku stoją 3 mm od miejsca, w którym rysuje je gra (inne auta: do 21 mm).
- 0-100 km/h 4,7 s (w grze 4,28 s, jeden start, `m5/README.md`), maks. 185 km/h przy limicie z gry 191,5.
  Silnik, sprzęgło i biegi mają wzory z gry.

Porównanie z pomiarami oryginału z driversf-forza (`research/handling.md`). To **inne auta**,
pomiary Challengera z gry są w `m5/README.md`:

| | Tu | Oryginał |
| --- | --- | --- |
| Skręt 1 s od 69 km/h bez gazu | 49 st./s | 55-61 na osobowych, 43 pickup |
| To samo na pełnym gazie | 43 st./s | nie wiadomo, czy mierzono na gazie |
| Skręt 0,3 s przy 113 km/h, szczyt obrotu | 26 st./s | 30-36 |
| Ręczny 0,6 s ze skrętem od 74 km/h, obrót | 65 st. | Charger 45, 370Z 52, CTS-V 49, Mito 88 |
| Wyjście z driftu na gazie | 3,4 s | 2,3-5,6 s |
| Hamowanie z 60 mph | 19,2 m | 370Z: 16,7 m |

Napęd, skręt, opony, hamulce i asysta mają wzory z gry (`m5/README.md`), nic nie jest już strojone pod tę tabelę. Na nagraniu samego
Challengera skręt na gazie się zgadza (1,5 s jazdy), ale dłuższe zakręty na gazie jeszcze nie; ważniejszy jest test `m5/odtworz.py`.

Pierwsza wersja miała trzy błędy: skręt sam nakręcał się do 40 st. i hamował auto, pełny gaz
zabierał tylnym kołom przyczepność boczną, a rozkład masy liczył się dwa razy (jest już w p345).

Wydajność: ok. 5 ms obliczeń na sekundę jazdy, 120-240 kl./s w panelu przeglądarki.

## Ustalenia

Potwierdzone na plikach:
- **GEPM** (bryły): nagłówek `{u32 region, u32 0x10, u64 uid}`, potem blok PDL jak w kolizjach
  aut. Model `{u32 rozmiar, u32 n*0x60, f32 promień, u32 flagi}`, bryła 0x60: macierz 4x4,
  `{u32 0x60, u32 typ, 0, 0}`, połowy wymiarów. Pozycje względem środka komórki. Bloki
  9 komórek czytają się co do bajtu.
- **GRTD** (powierzchnia): `{u32 rozmiar, u32 2000, u32 węzły, u32 wiersze, f32 min x, y, z,
  u32 24, 24, f32 21.33, 21.33}`, dalej węzły u16 i liście po 64 B.
  - Siatka 24 x 24 pól po 21,33 m. `0x7fff` = puste. Bit `0x8000`: pole dzielone na pół,
    najpierw w x, potem w z i tak dalej, dzieci pod `i + (v & 0x7fff)` i następnym.
    Inna wartość: numer liścia.
  - Liść: bajt 16 = rozmiar / 64, bajt 17 = liczba warstw (1-6: jezdnia pod estakadą i na
    niej), od bajtu 20 początki warstw (indeksy po 8 B).
  - Węzeł podziału `{i8 dodatnia, i8 ujemna, i16 a, b, c}`: znak `a*u + b*v + c`, gdzie u, v
    to położenie 0-1 w liściu. Dodatni skok prowadzi do węzła, ujemny do płaszczyzny.
  - Płaszczyzna `{u16 a, u16 b, i16 d, u16 typ}`: nx = (a/65535)^2, znak w bicie 0
    (1 = ujemny), tak samo nz; wysokość = (-d/32 + nx*x + nz*z) / ny, x i z od rogu komórki.
    d = 16000: pustka.
  - Typ 5 jezdnia, 21 chodnik, 29 lico krawężnika, 64 ściana budynku (ny = 0,1).
- GEPM i GRTD się uzupełniają. Same bryły GEPM nie wystarczą: wiele prostych pierzei ich nie ma.

Z cudzej dokumentacji (driversf-forza, MIT, `research/handling.md`): znaczenie parametrów
VO3D, krzywa silnika, biegi, siła 25 N na jednostkę, wzór skrętu, spadek tarcia z poślizgiem,
wskazanie prędkościomierza, grawitacja gry 17 m/s².

Hipotezy: tłumik w N*s/m; typ 1 w GEPM to walec (tu liczony jak pudło); nazwy pozostałych typów.

## Uproszczenia i braki

- Moje, nie z gry: krok 1/240 s (gra liczy 1/25 s), zderzenia, układ HUD i ruch dymu,
  cień auta (kamera jest już z gry, `m5/README.md`).
- Latarnie, kosze, przystanki i drzewa nie mają kolizji (blok PROP nieczytany).
- Brzeg 9 wczytanych komórek (1,5 x 1,5 km) jest niewidzialną ścianą. Nie ma doczytywania.
- Użytkownik ocenił wersję sprzed napędu z gry jako zbyt śliską (`m5/README.md`, „Dalej”). Obecnej jeszcze nie oceniał.

## Czy to się opłaca

Dane nie są przeszkodą: auta, miasto, kolizje i parametry jazdy czytają się z plików, a skrypty
misji ruszają na atrapach (m3). Zostaje praca nad silnikiem. Największe niewiadome to wierna
fizyka zderzeń, AI ruchu ulicznego i 243 puste atrapy funkcji Lua.
