# m5: fizyka, kamera, HUD i obraz z oryginału

Ten sam silnik w Ruście i dalszy plan: `../m6/README.md`.

Logger nagrywa fizykę prawdziwej gry, a podgląd (`m1/viewer`) jest dopasowywany do nagrań i wzorów z `Driver.exe`. Do tego serwer MCP i REA.

## Stan (2026-12-25)

- **Logger działa w prawdziwej grze** (sesje: `20261225-013610` 98 s karetki id 276, `20261225-014342` 125 s i `20261225-022952` ponad 200 s Challengera id 62, `20261225-022737` 14 s innego auta; `podglad-20261225-022219` to jazda w podglądzie). `build.ps1` buduje `bin/dsf_logger.dll` i `bin/attach.exe`
  clangiem z Windhawk (Windows SDK nie ma na dysku) i puszcza dwa testy bez gry: na obrazie `Driver.exe` z podstawionym
  ciałem funkcji oraz to samo z biblioteką wstrzykniętą przez `attach.exe`. Oba przechodzą, koszt ok. 7 us na krok auta gracza.
- **Serwer MCP gotowy** (`mcp_server.py`, wpis `dsf-fizyka` w `.mcp.json` w katalogu projektu; widać go po restarcie sesji
  i zatwierdzeniu). Narzędzia: sesje, podsumowanie, pola, przebieg, zdarzenia, parametry, asembler, odwolania.
  Test: `python check_mcp.py` (po `build.ps1`). To samo z konsoli: `python dsflog.py [sesja [pole,pole]]`, `python asm.py 0x8C0DF0`.
- **Ghidra 12.2** w `C:\Users\RefilPC\ghidra` (Java 26 z systemu). Cały `Driver.exe` jest już przeanalizowany (projekt `dsf` tam).
  Pseudo-C funkcji, ok. 6 s: `ghidra\dekompiluj.ps1 0x8BD9B0 0x8C0DF0`, wynik w `C:\Users\RefilPC\ghidra\dsf\c`.
  Przez MCP `ghidra` (czytanie i nazywanie funkcji w projekcie): `ghidra\serwer.ps1`, opis w `../CLAUDE.md`, „Narzędzia”.
  To kod gry: trzymać poza projektem, nie publikować, do silnika pisać własny kod. 16 funkcji fizyki już wypisanych.
- **REA 7.2.0** (MIT, npm `rea-agents`) w `ghidra\rea` tamże, wpis `rea` w `.mcp.json`, zestaw zawężony przez `REA_MCP_TOOL_FAMILIES`.
  Działa: otwiera `Driver.exe` i dekompiluje (sprawdzone na `0x8BE410`), stałe podaje od razu jako liczby. Na Windowsie REA nie używa gotowego projektu Ghidry:
  każda sesja analizuje plik od zera (nam zajęło to ok. 4,5 min), więc do pojedynczych funkcji lepszy jest skrypt.
- **Nagrywanie**: `..\NAGRAJ.bat` (uruchamia użytkownik; `nagraj.py`, test `check_nagraj.py`). Kopia zapisów w `_backup\saves-przed-nagraniem-*`, start gry, logger, po wyjściu z gry podsumowanie.
  Z grą jeszcze niesprawdzone. W folderze gry logger poza tą kopią niczego nie zmienia.

## Dalej (stan 2026-12-25, po przebudowie fizyki na takt gry, HUD i efektach obrazu)

Ocena użytkownika poprzedniej wersji: „dobra hud jest troche inaczej zrob identyczny”, „jak jestem na rogu kraweznika to auto sie buja”, „jazda do tylu
jest jakas dziwna”, „przeanalizuj caly handling i sprobuj odwzorowac 1:1 hud tez i kamere”, „chyba u turny to sie nazywa jest troche inne niz w grze”,
„i efekty post processing chce 1:1 jak w grze”. Wszystko zrobione i zmierzone (niżej), **tej wersji użytkownik jeszcze nie oceniał**.
Wcześniej: „jest mega ale jakos go szarpie jak hamuje” (poprawione).
Na prośbę „1click play” paczka działa bez instalowania Pythona: wskazuje się folder gry i jedzie (`../share/README.md`). Post niewysłany.

1. **Ocena użytkownika**: odświeżyć `drive.html` albo otworzyć `../share/dist/dsf-remaster.html`. Cofanie, zawracanie, krawężniki, HUD, obraz. N nagrywa jazdę (tylko w `drive.html`).
   W pliku z `share` przejść raz całą drogę z wyborem folderu gry, potem użytkownik wysyła plik i `post.md` na Driver Madness. Najbardziej brakuje próby na innym komputerze, w Firefoksie i z grą ze Steam/Ubisoft Connect.
2. Drift w pierwszej jeździe Challengera (014342): mediana błędu obrotu 10,7 st. po 1,5 s (druga jazda 4,5). Przyczyna nieznana; w tych odcinkach są zderzenia.
3. Zderzenia, prostowanie auta w powietrzu i zachowanie po dachowaniu: najsłabiej zgodne, bo mało nagrań. Kształt zderzeń jest mój.
4. Wygląd świata: brak odbić otoczenia, świecących lamp, ruchu ulicznego. To teraz największa różnica w obrazie.

**Fizykę rozwija się tylko w `../m6/src/vehicle.rs`; testem na nagraniach jest `check gra` (`../m6/README.md`).** Poniższe testy i nazwy plików `.js` dotyczą porzuconej wersji web.

**Testy wersji web na nagraniach:**
- `python krok.py`: jeden takt gry (0,04 s) z pełnym stanem z logu, każda wielkość osobno. `python krok.py 62-2 "skret kol"` = kroki z największym błędem. Zacząć od tego.
- `python odtworz.py`: 1,5 s jazdy; `zakret` = zakręty na gazie, `poslizg` = wyjścia z poślizgu, `przebieg 62-2:1804:1912 8` = dowolny odcinek krok po kroku.
- `node ../m4/check_kerb.js`: bujanie na krawężnikach (160 sztucznych ustawień i 124 z miasta). `VEHICLE=plik` testuje inną wersję fizyki.
- `python podglad.py`: porównuje nagranie z podglądu (klawisz N, tylko z `../m1/serwer.py`) z logami gry. Wspólny kod testów: `wspolne.js`.

## Fizyka w takcie gry (`m1/viewer/vehicle.js`, przebudowana 2026-12-25)

Siły liczą się raz na 0,04 s (`beat`), potem prędkość zmienia się jednym skokiem, a auto jedzie po prostej do następnego taktu (`move`, 240 razy na sekundę).
Tak robi gra. Zgodność jednego taktu (`krok.py`, trzy nagrania, ok. 12 tys. taktów):

| | mediana błędu | 90% taktów | typowa wartość |
|---|---|---|---|
| sprężyny | 0,0002 | 0,0009 | 400-1400 |
| siła boczna opon | 0,01-0,28 | do 2,1 | 260-750 |
| skręt kół | 0,001 st. | 0,11 st. | 30 st. |
| blokada hamulców, strona napędu | 0 | 0 | |
| zmiana prędkości przód / bok | 0,0006 / 0,0004 m/s | 0,004 / 0,007 | 0,4 / 0,6 |
| przechył w takcie | losowy, ok. 5% | | |

1,5 s jazdy (`odtworz.py`), mediany gra / nasze. Odcinki zachodzą na siebie i pochodzą z trzech jazd:

| | obrót [st.] | największy poślizg [st.] | błąd obrotu | błąd poślizgu |
|---|---|---|---|---|
| Challenger, ręczny (61) | 47 / 48 | 23 / 23 | 2,6 | 2,0 |
| Challenger, drift (77) | 47 / 40 | 42 / 38 | 10,7 | 1,4 |
| Challenger 2, ręczny (24) | 57 / 58 | 25 / 29 | 1,8 | 1,1 |
| Challenger 2, drift (134) | 57 / 55 | 41 / 38 | 4,5 | 1,6 (przedtem 3,1) |
| Challenger 2, inne podłoże (32) | 36 / 28 | 14 / 17 | 3,7 | 1,2 |
| karetka, ręczny (22) | 25 / 27 | 18 / 19 | 2,7 | 2,0 |
| karetka, drift (33) | 33 / 34 | 29 / 29 | 3,5 | 0,9 |

- **Długie zakręty na gazie**, przedtem za śliskie, są teraz zwykle do 4 st. od gry (krok 1410: 25 / 18).
- **Cofanie**: wrzucaliśmy jedynkę zaraz po puszczeniu hamulca, a kierownica wracała z inną szybkością. Teraz wsteczny zostaje do dodania gazu. Jedyne długie cofanie z logu
  (022952, takty 1804-1912, pełny skręt): przez 4 s prędkość do 1 km/h, kierunek do 2 st. od gry. Cofania prosto nie ma w logach; u nas Challenger dochodzi do 86 km/h.
- **Zawracanie (U-turn)**: dziesięć z logu odtworzonych, zgodne do kilku stopni przez ok. 3 s, do pierwszego zderzenia.
- **Krawężniki**: koło łapało na zmianę bok i wierzch krawężnika. Gra ma na boku osobny typ powierzchni (29) i koło zostaje na poprzedniej płaszczyźnie.
  Stara wersja bujała się na 30 ze 124 krawężników (do 35 mm), nowa na żadnym (najwyżej 0,7 mm).
- Wzory, których tu przedtem brakowało: opóźnienie opony, ciepło opony (`0x8B7010`), sprężyna wzdłuż normalnej jezdni bez składowej przód-tył auta,
  pomoc po zderzeniu, prostowanie w powietrzu (`0x8BE410`).

## HUD (`m1/export_hud.py`, `hud.js`)

- Z plików gry (potwierdzone): cyfry, litery (Agency FB z `Fonts.fchunk`), tabliczki marki i modelu, strzałka auta, położenie garaży (`garages/data/data.lua`).
- Miejsca, kształty i barwy: zmierzone na dwóch zrzutach gry w 1280x720, bo scena SDFF „Master” nadal nie jest odczytana. Skaluje się z oknem.
- **Żółty pasek to stan auta, nie obroty** (gra nie pokazuje obrotów ani biegu). Nie mamy uszkodzeń, więc jest zawsze pełny; szary (zdolności) też.
- Północ to -z. `~` chowa panel ustawień, `Tab` oddala mapę (w grze te klawisze robią co innego: podpowiedź i mapa miasta).

## Efekty obrazu (`gl.js`, `present(barwy, wszystko)`)

Kolejność i wzory z shaderów w `SfxMisc.fchunk`, wartości nastroju „ClearDay” z `moods.lua`, stałe z `Driver.exe` (`0x5DC580`). Kod własny.
- **Ziarno**: tekstura szumu z gry, piksel w piksel, co klatkę w innym miejscu, siła 0,25 / (jasność + 0,3). Potwierdzone na 38 zrzutach gry: korelacja z teksturą 0,63-0,97.
- **Ciemna ramka**: (1 - 0,6 * d²)², d rośnie na ostatnich 40 pikselach. Zgadza się z pomiarem na zrzucie (na krawędzi 98 z 215).
- **Ekspozycja**: średnia z logarytmów jasności, 2 w ciemnym i 1,5 w jasnym obrazie, dochodzi powoli (0,0247 na klatkę; przyjęte 60 klatek na sekundę).
- **Poświata**: część jaśniejsza od średniej + 0,5, rozmyta i dodana z wagą 0,1. Rozmiary obrazów z cudzej dokumentacji; szerokość rozmycia (2 i 3) i droga powrotna to hipoteza.
- Krzywa jasności i tabela barw jak przedtem.
- **Mod `PostProcess_Enable_v1.5`** jest wgrany w grze użytkownika. Czysta wersja PC ma końcowy shader bez tabeli barw, ziarna, ramki i korekcji jasności; mod podmienia tylko jego (dwie kopie).
  Odtwarzamy obraz z modem, czyli taki, jaki użytkownik widzi.
- Nie ma: rozmycia z głębi i rozmycia od prędkości. Gra ma do nich shadery, ale nie wiadomo, kiedy je włącza; na zrzutach z jazdy ich nie widać.

## Pomiar Challengera (id 62) a `vehicle.js`

Pełny gaz, prawie prosto, po korekcie nachylenia, mediany [m/s²]. Dwa dolne wiersze są sprzed wpisania silnika z gry.
Teraz na torze: 0-50 1,60 s, 0-100 4,67 s (gra 4,28, jeden start); przebieg startu z logu pokrywa się do ok. 2 km/h przez pierwsze 3 s.

| km/h | 85 | 95 | 115 | 125 | 135 | 155 | 165 | 0-100 |
|---|---|---|---|---|---|---|---|---|
| gra | 5,2 | 3,7 | 3,7 | 3,4 | 2,5 | 1,6 | 1,9 | 4,28 s (jeden start) |
| przedtem | 7,2 | 5,9 | 5,2 | 4,3 | 3,5 | 3,2 | 2,6 | 3,49 s |
| z członami napędu | 5,7 | 4,6 | 4,1 | 3,4 | 2,3 | 2,4 | 1,9 | 4,08 s |

**Napęd z gry** (wpisany 2026-12-25; krok 0,04 s, `engine`, `change`, `spread` w `vehicle.js`; z pseudo-C, sprawdzone na obu pierwszych logach):
- `0x8C3CF0` silnik, sprzęgło i wał razem, `0x8C2F00` biegi, `0x8BC3F0` średnia prędkość kół napędzanych, `0x8C0DF0` podział na koła.
  Obroty, wał i sprzęgło: błąd do 0,1% w 95% kroków, 0 złych biegów w 3078 i 2446 krokach.
- Sprzęgło łapie 0,1 na krok. Bieg nie zmienia się, gdy koła napędzane mocno się ślizgają.
- Tylne koła mają różne obroty (p497: Challenger 1,4, karetka 1,8). Przedtem były u nas równe.
- Poniżej 2,24 m/s opona łapie krok po tym, jak zacznie się ślizgać (+0x118). Bez tego koła się nie zrywają i 0-100 trwa 7,1 s.

**Hamulec i ręczny** (`Vehicle.lock`, z pseudo-C `0x8BCBB0`, `0x8C0DF0`, `0x8B8110`; ułamki zgodne z logami obu aut):
- hamulec zabiera kołu część obrotów: f = hamulec * (1 - p366), tył f * p393 (najwyżej 1); poniżej 0,9 dzielone przez 3,6.
  Pełny hamulec: tył zablokowany, przód 0,228 (Challenger) i 0,222 (karetka). Ręczny: tylko tył, zablokowany.
  W pseudo-C jest przy f czynnik 0,95, ale w logach go nie widać, więc go nie ma w `vehicle.js`.
- siła = 25 * p368 * udział osi * mu(poślizg), wzdłuż poślizgu.
- wzór na krokach z logu Challengera, gra / wzór [m/s²]: hamulec prosto 18,4 / 18,1 (31 kroków), w skręcie 15,5 / 13,4 (50);
  ręczny prosto 9,5 / 8,9 (6), w skręcie 10,3 / 8,5 (49). Karetka: hamulec prosto 15,2 / 14,3 (57). W skręcie wzór jest za słaby.
- `vehicle.js` od 119 km/h, przedtem / teraz: hamulec 21,3 / 18,5, ręczny 6,6 / 9,1. Karetka: hamulec 17,7 / 15,2.
- Gra przy pełnym hamulcu i prędkości poniżej 1 m/s trzyma auto w miejscu (koło +0x15F); u nas też.

**Szarpanie przy hamowaniu** (naprawione 2026-12-25) miało dwie przyczyny:
- S włączało wsteczny dopiero przy 1,8 km/h, więc hamowanie skakało z 20 na 0 i na 10 m/s². Gra (`0x8BC6E0`, `Vehicle.pedals`) robi to już poniżej
  p276 * p361 * p360 * jałowe * 2,5 (Challenger 5,5 m/s) i dalej hamuje silnikiem. W logu 022952 wsteczny wchodzi przy 15-17 km/h, u nas przy 18-20.
- Rogi podwozia (moje zderzenia) wisiały 12 cm nad jezdnią i ocierały, gdy nos nurkował: skok do 30 m/s² na zjeździe. Teraz są na wysokości osi.
  Karetka przestała przy tym trzeć w przechyle: prędkość zgadza się lepiej, obrót minimalnie gorzej (tabela niżej).
Droga hamowania z 60 mph wydłużyła się z 19,2 do 20,6 m, bo ostatni odcinek hamuje silnik.

+0xD0 to flagi bajtowe (widziane 1 i 256), nie float; niezerowe wtedy, gdy auto hamuje jak na ręcznym.

## Pomiar karetki (id 276) a `vehicle.js`

Zwykła jazda w misji, nie czyste próby. Gra: pełny gaz, prawie prosto i płasko; średnie, zmiana prędkości na krok * 25.

| | 55 km/h | 75 | 95 | 115 | 135 | 145 |
|---|---|---|---|---|---|---|
| gra, m/s² | 3,8 | 2,8 | 2,4 | 1,8 | 1,0 | 0,6 |
| nasze, m/s² | 8,2 | 5,4 | 4,1 | 2,9 | 1,7 | 0,05 |

Prędkość maks.: gra 147 km/h (najwyższa w logu), nasze 149. Hamowanie: gra 12,5-16 m/s² (często w skręcie), nasze 17-18,5 na prostej.
Wiersz „nasze” jest sprzed wpisania napędu z gry; nowych liczb nie zmierzono.

Potwierdzone w logu:
- Średnio 25 kroków/s, ale ruch pozycji ma zmienny krok: 1/24 s albo 1/30 s (przy 60 kl./s). +0xD44 = różnica prędkości * 25 (stałe).
- Prędkość i obrót nie zmieniają się wewnątrz `0x8C0DF0`: funkcja liczy siły, całkowanie jest poza nią.
- Pozycja, prędkość, +0x54 = obrót wokół pionu [rad/s], +0xC8 gaz, +0xCC hamulec, +0xD24 = 0,5 + p496*(+0xD54).
- Balans tyłu zmienia się najwyżej o p344 na krok. Człony stałe asysty (p345, p373, p374, p511) dają wynik z błędem do 0,002
  w 40% kroków bez hamulca; w skręcie zostaje reszta (zwykle do -0,04), pasuje do niesprawdzonych członów p351 i p352.
- +0xBC sięga ±455 i ma związek ze skrętem (znak odwrotny, opóźnienie ok. 0,3 s), ale to nie kąt kół w stopniach. Rola niepewna.

## Płynność i dym

- **Smugi i telepanie** (naprawione): auto i kamera są rysowane z tej samej chwili między krokami (`between` w `drive.js`): nierówność 0,02-0,1 cm.
- **Przyczepność koła** (`0x8B8110`, `w.touch`): pełna, dopóki sprężyna jest ściśnięta, powyżej p4 nad jezdnią zanika przez 0,3 m.
- **Dym** (`smoke.js`): tekstura z gry (`SfxParticles.fchunk`), ilość ze wzoru gry (`0x8B9C40`), ruch mój: ustawienia cząsteczek mają nazwy w postaci skrótów. Tylko na asfalcie.

## Kamera z gry (`m1/viewer/camera.js`)

Wzory z pseudo-C i asemblera: krok `0x5B0AD0`, start `0x5B0400`, kąt widzenia `0x5AF940`, mocowania `0x88DF80`. Kod własny. Krok 1/120 s wynika
ze stałych w kodzie (przyspieszenie = różnica * 120). Na postoju porównana ze zrzutem gry (Desanne, id 266): w pionie różnica 0-4 px z 720; w poziomie
zrzut jest rozciągnięty 1,12 razy, bo pochodzi z ekranu 16:10 (wychodziłoby 1,11). W ruchu nieporównana: logger nie zapisuje kamery.
- **Położenie:** p300-p302 nad i za autem, patrzy na p303-p305, liczone od środka modelu + (0, p599, p598). Challenger: 5,4-5,7 m za autem i ok. 1,8 m
  nad jezdnią; driversf-forza zmierzyło w grze 5,5-5,8 m (inne auto).
- **Kąt widzenia** w poziomie dla 16:9: p308 = 60 st. na postoju, do p309 = 105 st. przy p311 = 75 m/s (krzywa p602, p603). Przy 100 km/h ok. 83 st.
  Kamera podjeżdża wtedy o p600 = 1 m * prędkość / p311. Wartość 60 i wzrost z prędkością potwierdza cudzy pomiar (`draw-distance.md`).
- **Kierunek** goni przód auta (0,0328 na krok, ok. 0,25 s), w poślizgu dochodzi 0,3 kąta poślizgu, w powietrzu i w piruecie kamera ciągnie się jak na sznurku.
- **Pochylenie** bierze się z toru ostatnich 5 m, nie z nadwozia, więc nurkowanie przy hamowaniu jej nie kiwa. Do tego drgania od przyspieszeń w pionie i szum.
- Klawisz C: za autem, maska (p535-p537), zderzak (p327-p329, auto ukryte), jak w grze. Kąt widzenia maski i zderzaka (stałe p308) oraz położenie zderzaka
  w przód to przybliżenie. Brakuje: widoku z kabiny, wstrząsów +0x4F0, patrzenia w tył, kamery z gałki. Moje: zatrzymywanie na ścianach.

## Format logu

Rekordy jeden za drugim: `{u32 'DSFR', u16 typ, u16 zgodność, u32 rozmiar, u32 krok, u64 QPC}`, potem dane. Typy: 1 start (JSON),
2 auto gracza (stan i sterowanie przed i po kroku), 3 inne auto, 4 specyfikacja, 5 zdarzenie, 6 obiekt gracza. Układ: `dsflog.py`.
Limit 2 GB na sesję.

## Ustalenia (Driver.exe 1.04, baza 0x400000, bez ASLR; z asemblera, potwierdzone w grze tylko to, co wyżej)

- Krok fizyki auta `0x8C0DF0`: thiscall, ecx = auto, argumenty: specyfikacja, sterowanie; `ret 8`. Pierwsze 5 bajtów
  (`83 EC 38 53 55`) to całe instrukcje, więc mieści się skok. Woła go `0x8C4840`. Krok gry 0,04 s.
- Auto: +0x00 macierz 4x4 (pozycja +0x30), +0x40 prędkość, +0x50 prawdopodobnie prędkość kątowa, +0xBC skręt
  (prawdopodobnie), +0xC8 gaz, +0xCC hamulec, +0xD0 ręczny (role trzech ostatnich wynikają z użycia w asyście),
  +0xE0 silnik, +0x1AC koła co 0x164, +0xD20 balans przód/tył, +0xD24 balans lewo/prawo, +0xD34 poprzednia
  prędkość, +0xD44 przyspieszenie (różnica * 25), +0xD54 to samo wygładzone (0,25 na krok), +0xD80 liczba kół.
- Koło (z driversf-forza): +0x128 prędkość gruntu, +0x130 kąt poślizgu, +0x134 prędkość koła, +0x13C poślizg wzdłużny.
- Specyfikacja: parametr pN pod `0x2960 + 4*N`. Sterowanie: +0xB4/+0xB8 skala przód/tył, +0xBC/+0xC0 boki, +0xD8 gaz.
- Auto gracza: `m = *(*0xFE7228 + 0x684)`; gdy `*(m+0x688) == 0`, obiekt = `*(m+0x678)`; jego macierz +0x44.
  Związek z obiektem fizyki (`*(*(obiekt+0x53C)+8)`) to hipoteza, dlatego logger ma zapas: zgodną pozycję.

## Skręt, asysta i opony (wpisane do `vehicle.js` 2026-12-25)

Wzory z pseudo-C, sprawdzone krok po kroku na obu logach (3078 i 2446 kroków):
- **Skręt kół `0x8AF860`** (`Vehicle.steering`): błąd do 0,2 st. w 95% kroków. +0xBC = kąt kół (2048 = 180 st.), +0xD28 = kąt
  toru przedniej osi, +0x133C = poślizg nadwozia, +0xDC = kierownica -1..1 (klawiatura: 2,25/s od zera, 4,5/s z powrotem).
  Koła idą za torem przodu (kontra p380) plus to, co trzyma opona (p379); przy poślizgu 1/p381 rad kierownica działa wprost.
- **Asysta `0x8BD9B0`** (`Vehicle.assist`): błąd poniżej 0,002 we wszystkich krokach. p353 to próg poślizgu tyłu, p354 nachylenie,
  p352 siła, działa przy skręcie w kontrę. +0xD64 = siły opon wzdłużne, +0xD68 = hamujący składnik skręconych kół; +0x98 = 1.
- **Opona `0x8B8110`**: jeden wzór dla gazu, hamulca i boku; zapisana siła boczna / wzór = 1,00 (tył do 1,11 przez człon p529-p531, już jest).
  Siła boczna działa p527/p528 nad jezdnią. Nacisk koła nie zmienia przyczepności, dopóki koło nie jest prawie w powietrzu.
- **Opór toczenia `0x8BA760`**: -p13 / 4 / liczba kół * prędkość koła * min(|prędkość|, 1), wzdłuż koła, nie wzdłuż ruchu auta. Wchodzi do +0xD68,
  więc zmienia balans (bez niego był o 0,01 za duży). Zgodne w obu logach na wszystkich kołach, także na innym podłożu.
- **Tłumienie obrotu `0x8BE990`**: 25 * p14 na sekundę (Challenger 0,125; z logu wychodzi 0,136; karetka i DeLorean 0). Przedtem stałe 0,1.
- Siły i momenty zapisane w sterowaniu (+0x04, +0x14) razy 25 dają zmianę ruchu auta z logu do ok. 1%.

Usunięte moje przybliżenia: `grip` 1,22, hamowanie obrotu,
kontrola trakcji, podział bok/napęd, `TUNE.need`.
Pełny gaz z pełnym skrętem przez 5 s od 55 km/h obraca u nas Challengera. W grze 3 s od 86 km/h też (poślizg 89 st., u nas 89).
