# Stan prac nad grafiką

**Mody w grze są WYŁĄCZONE od 2026-12-26 17:38** (prośba użytkownika: czysta gra jako wzorzec dla rebase). Odłożone: `winmm.dll`, `dsf_enhanced.asi`, `DriverNGHook.asi`, DXVK (`d3d9.dll`, `dxvk.conf`) i `SfxMisc.fchunk` z „PostProcess Enable”. Powrót: `GAME\_backup\bez-modow-2026-12-26-173844\undo.ps1` przy zamkniętej grze. Do tego czasu wybór w `START-GRA.bat` nic nie zmienia. Klawisz Windows: w `Driver.exe` zmieniony jeden bajt (0x455EF3: 14 → 04, bez DISCL_NOWINKEY, to samo co `AllowWindowsKey` moda), kopia i cofnięcie w `GAME\_backup\klawisz-windows-2026-12-26-174346\`; z modem nie przeszkadza. Użytkownik: „działa”. Własny hak klawiatury spoza gry nie wystarczył.

**Ostatnie wgranie: 2026-12-25 18:31 (`tekstury-etap2`)**: mod z limitem pamięci tekstur i 90 nowych tekstur 4x. **Test w grze 18:36, użytkownik po wielu przełączeniach F5: „nie widzę żadnych zmian”.** W logu 53 podmiany w użyciu, 457 MB, `failed 0`, miasto całe, ok. 46 FPS z NR 6. Cofnięcie: `GAME\_backup\tekstury-etap2-2026-12-25-183157\undo.ps1`.

Wcześniej, 18:04 (`poprawki-obrazu`, tylko mod i ini): odbudowane rozciągnięte ściany i słabsze odbicia. **Test w grze 18:13-18:16, użytkownik: „Obraz jest dobry"** (ogólnie, bez oceny poszczególnych efektów; F6 i F9 w logu nieużyte).
Log: bez błędów, `poprawki-obrazu` nie kosztuje widocznie FPS. Z post-FX: 38-42 FPS z NR 6, 120 (limit) z NR 0. NR 6 to wybór użytkownika, nie zmieniać.
Dwa zrzuty z jazdy (inne miejsca, więc porównanie orientacyjne): jezdnia sucha i bez odbić z NR 6 i z NR 0, lakier odbija miękko. NR 6 ochładza jezdnię (R−B 7 zamiast 22), granatowy lakier robi prawie czarnym, a tylną szybę mleczną; to NR, nie post-FX.
**Klatki F3 z gry jeszcze nie ma**, więc niesprawdzone, czy w prawdziwej grze odbijają tylko szyby budynków i lakier. Naciśnięcie F3 pokazuje na ekranie `FRAME SAVED` i zostawia w logu `Capture:`.

**Niepełne wczytanie miasta** (raz, start 18:08): brak jezdni, chodnika i nieba, pod spodem dalekie budynki. To nie wada efektów: gra utworzyła 634 shadery wierzchołków zamiast 873 i 3 podmiany tekstur zamiast 20, a mapa miała dobrą sumę. Restart tej samej wersji pomógł, przyczyna nieznana.
Przed oceną obrazu sprawdź w logu `1746 shaders patched (873 …)` (wtedy było też `20 of 24 replacements`; teraz plików jest 114). W drugim starcie nie powstało też 5 z 10 shaderów okien spoza atlasu; skutku na obrazie nie zgłoszono.

`bad_module_info` w dzienniku Windows przy zamykaniu gry było już 2026-12-08, nie jest od moda.

Kolejność prac (użytkownik, 2026-12-25): ziarno, potem AO, GI i odbicia, tekstury na samym końcu.

## Co jest wgrane

| Efekt | Ustawienie | Stan |
|---|---|---|
| FSR 4.1.2 + NR | poziom 6 (użytkownik) | działa; F11 |
| Usuwanie ziarna | `[Grain] Removal=0.9`; F4 | na zrzucie niebo gładkie (drobny kontrast 0,005 zamiast 0,017, razem z FSR) |
| AO + relief | `AOStrength=1.1`, `Relief=1.2` | przy 1.3 użytkownik: „o wiele lepiej"; nowa, dokładniejsza wersja niesprawdzona w grze |
| Odbicia (SSR) | `0.5`, `SSRGloss=0.3` | osłabione z 0.8 i 0.5: na klatkach z mapy zmieniają obraz o połowę mniej. Tylko szyby budynków i lakier. Jezdnia i chodnik nie odbijają nic: użytkownik nie chce „plastikowej", mokrej podłogi |
| Wypukłe fasady | `[Windows] Relief=1.0`, `Depth=0.10`; F6 | ramy, parapety, gzymsy, deski i fugi; odbudowa rozciągniętych ścian |
| GI | `0.8`, promienie 12 m, nasycenie 1,2 | nowe ustawienie (było 0,5 i 6 m), cieplejsze odbite światło |
| Smugi słońca | `SunShaftsStrength=0.25` | wgrane, przy zwykłej jeździe się nie włączają: słońce jest 49,5° nad horyzontem, kadr sięga ok. 23° |
| Mapy cieni słońca | `ShadowMapSize=4096` (było 3072) | wgrane, brak oceny |
| Cienie kontaktowe | `ContactStrength=0.35` | poprawione 2026-12-11 (tylko na podłożu, bez kresek na autach), brak oceny |
| Kolory | Post Enabled 1.5, własny tone mapper wyłączony | ACES psuł klimat |
| Połysk dróg | oryginalny plik mapy | Shiny Roads 0.4 cofnięte |
| Wyostrzanie RCAS | `[Sharpen]` | działa |
| Menu | Insert | działa w jeździe: zmiana NR 6 → 0 → 6 trwa ok. 1 s |

F9 przełącza cały post-FX. Przed oceną obrazu sprawdź `[DlssNr]` w `opennr-test\OptiScaler.ini`, bo użytkownik zmienia moc.

Wydajność w 1440p: bez FSR i NR ok. 120 FPS, z NR KLIMAT i post-FX ok. 65. NR z trzema przebiegami: ok. 28 FPS, ziarno, twardy kontrast i ciemni przechodnie. To wina NR, nie post-FX.

## Odbicia, relief i GI (2026-12-25, wieczór)

- Mokrą jezdnię robiły trzy rzeczy: SSR działające tylko na powierzchniach poziomych, połysk Shiny Roads i relief 1,2 na ziarnie asfaltu. Teraz relief z post-FX ma na ziemi 1/4 siły, na szkle i lakierze zero.
- **Znacznik w alfie sceny**: nieprzezroczyste shadery gry piszą tam 1 − z/w (zawsze > 0), a po scenie nikt jej nie czyta. Mod daje: poniżej 0 = odbija (szyby budynków, lakier), 0 = szyba auta. Na szybach aut nie ma już AO, GI ani cieni od wnętrza.
- **Mapa wysokości** atlasu fasad: `tools/wypuklosci.py` zgaduje ją z rysunku kafelków, wynik `GAME\dsf_enhanced\facade_height.dds` (44 MB). Obejmuje wszystkie 55 shaderów atlasu, też ściany bez szyb. Obrys budynku zostaje prosty, na małych przedmiotach relief prawie znika.
- **Pasy na bokach wykuszy to dane gry**: ok. 1% powierzchni ścian ma jedną kolumnę kafelka na całą szerokość. Prolog w `window_parallax.h` prowadzi tam teksturę dalej wzdłuż ściany (±0,04 kafelka, tam i z powrotem), jeśli obok wygląda ona podobnie; inaczej zostaje jak w grze (ok. 1/4 takich ścian). Drobna warstwa ziarna biegnie dalej zawsze. Działa do 60 m.
  Położenie na ścianie bierze z kamery względem obiektu (stała PS c63, `WpSetEye`). Sprawdzone: drewniany dom ze zrzutu (x -2399, z 1099) na mapie, a w teście `--gpu` wzór nie pływa przy ruchu kamery.
- Z ok. 2 m i pod ostrym kątem krawędzie ram okien są ząbkowane (widać na klatkach z mapy, w grze niesprawdzone).
- Na klatkach z mapy (4 miejsca, 1440p) średnia jasność −1,8 do −3,0% względem gry bez efektów (przedtem −6,1 i −5,7% w dwóch pierwszych).

## Ziarno, AO i narzędzia

- Ziarno dodaje tone map gry (PS `2F0359F4`, stała `g_NoiseParams2.x` = 0,25), a RCAS je wzmacnia. Mod zmniejsza tę stałą na czas tego rysowania; zostaje 1/10, żeby niebo nie miało pasów.
- AO: 16 kroków w 2 kierunkach, ok. 0,5 ms w 1440p. Historia ograniczona do otoczenia z bieżącej klatki, więc za autem nie zostają smugi (sprawdzone na jeździe z mapy, ok. 110 km/h).
- **Zrzut klatki**: F3 w grze zapisuje kolor, głębię, ruch i kamerę do `GAME\dsf_enhanced\captures`. Strojenie bez gry:
  `mod\build\helper\dsf-dlss5-offscreen.exe --replay <plik> --out <folder> [--effects 0x7] [--param gi.0=0.8]`. Wypisuje też, ile powierzchni odbija i ile to szyby aut.
- **Klatki z mapy w przeglądarce** (pomysł użytkownika): `tools/klatki-z-mapy.py`, prawdziwe ulice, od teraz z wypukłymi ścianami i znacznikiem odbić. Ekspozycja nie jest jak w grze. Kamerę spoza auta ustawiaj, zmieniając tablicę `eye` w miejscu, inaczej shader liczy odległość od auta i relief znika. Gdy strona nie wczyta miasta (`ERR_NO_BUFFER_SPACE`), uruchom podgląd od nowa.

**Następny krok (nowa sesja):** zapytać użytkownika, czy kończymy z teksturami (pytanie zostało bez odpowiedzi) i czy robić światło: cienie, GI, mgła, tak żeby zmianę było widać z jazdy, w ciepłym klimacie. Nic nie jest w trakcie. Moja rada: nie robić tekstur dla reszty dzielnic. Poziomy 4x i 2x karta bierze dopiero z bliska (szacunek: drzewa i auta poniżej ok. 15 m, płoty i ściany poniżej ok. 20-25 m, pełne 4x od ok. 3-6 m), dalej rysuje mipy gry, więc zza auta różnicy prawie nie ma.
Klatkę F3 użytkownik pominął; przy okazji: na mapie odbija ok. 15-18%, szyby aut ok. 2%.

## Do sprawdzenia w grze przy okazji

- Menu: czy strzałki nie skręcają autem.
- GI: klimat, smugi światła za autami. Za jasno: 0.5.
- Fasady: za mocno `Relief=0.6`. Przycięcie przy pierwszym wczytaniu ulicy może być od mapy wysokości (`height map loaded` w logu podaje czas).
- Cienie kontaktowe: czy zniknęły czarne kreski. W razie kłopotu wyłączyć.

## Na koniec: tekstury HD (etap 1 gotowy)

Mod zrzuca tekstury gry, upscaler AI powiększa wybrane 2x, mod podmienia je w locie po hashu zawartości. Plików gry nie ruszać.

- Atlas fasad: 4096x4096 DXT5 w `san_francisco.dngc` (offset 0xE3B060), kafelki 128 px (środek 112 zawija się, 8 px brzegu z każdej strony), alfa = maska szkła dla okien.
- Tekstury sceny są w puli MANAGED, prawie same DXT1/DXT5, pisane przez LockRect. Doczytywanie miasta tworzy nowe obiekty, ale adresy się powtarzają: podmianę kasować w `TexNoteCreate`.
- Zrzut z 3 min jazdy (310 plików, część dzielnic): `GAME\dsf_enhanced\texture_dump`; `Dump` w ini jest wyłączony.

Co jest czym (hash = początek nazwy pliku, rozpoznane z wyglądu):
- Asfalt, chodniki i atlas fasad: listy w `tools/tekstury-hd.py`.
- **Nie powiększać**: 528x528 DXT1 (wypalone światło i cień z góry), białe 512 DXT5 na stage 2 (wypalone AO budynków), niebieskie i zielone (normalne, maski).

**Wersja 4x** (użytkownik: „Tak"), wgrana 2026-12-25, **działa w grze**: 20 z 20 podmian, 416 MB, wolna przestrzeń adresowa 2029 MB, 120 FPS (limit) z F5 i bez. Zrzuty użytkownika (słownej oceny brak): krata bramy, klamka, deski i cegły wyraźnie ostrzejsze, barwa bez zmian. Przy wczytywaniu miasta pojedyncze klatki do 125 ms, przyczyna (gra czy podmiana) nierozdzielona. Cofnięcie do 2x: `GAME\_backup\tekstury-4x-2026-12-25-164109\undo.ps1`.
- 20 tekstur: 6 asfaltu, 13 chodników, cały atlas fasad 16384x16384. Lista i sposób w `tools/tekstury-hd.py`: ostrość z AI, jasność z oryginału, barwa z oryginału tylko rozmyta (drobne plamy to ślad DXT).
- Plik ma poziomy 4x i 2x, mniejsze mipy są kopią z gry, więc daleki obraz jest bez zmian. Do karty idzie po 4 MB na klatkę, jeden plik naraz (atlas ok. 80 klatek). Pliki 2x nadal działają. Prawdziwy atlas sprawdzony poza grą na DXVK z gry: 341 MB, bez przycięć.
- Powiększania nie puszczać razem z grą ani testami: raz Real-ESRGAN przerwał pracę, a testy podmiany padły; osobno jedno i drugie przechodzi.

**Etap 2, zrzut zrobiony i wgrany** (2026-12-25 18:31, mod przechodzi 13 testów):
- 90 tekstur 4x: ściany i kontenery, ziemia i skały, płoty, żywopłoty, drzewa, 27 atlasów aut. Listy w `tools/tekstury-hd.py`. Średni kolor zmienia się najwyżej o 0,62/255. Razem w folderze 114 plików, 613 MB.
- Mod: `[Textures] MaxMB=1024`. Gdy brakuje miejsca, wypadają podmiany niewidziane od 600 klatek, najstarsze pierwsze; gdy wszystkie są w kadrze, zostaje tekstura gry. Poniżej 500 MB wolnej przestrzeni adresowej nowych nie wczytuje.
- Wycięta alfa (DXT1 i DXT5 z samym 0/255): robi ją `tekstury-hd.py`, mod przepuszcza format bez zmian. Powierzchnia liści i prętów jak w oryginale.
- Trawa 349B9D97 i ziemia 219896C2, DC873A63 zostają oryginalne: AI robi na trawie kratkę przy każdej sile (dwie ostatnie odrzucone zapobiegawczo, bez oglądania). Płoty z poprzeczką i krata mają połowę siły AI.
- Porównania w `zrzuty\tekstury-etap2` (tylko na dysku). Obejrzane 18 z 90 tekstur, reszta ma tylko pomiary.
- Nie powiększać: białe 512x512 DXT5 z czarnymi plamami (wypalone AO budynków). Pominięte, bo spoza listy użytkownika: reklamy, znaki, ludzie, krawężniki.
- Użytkownik (2026-12-25): „po prostu wszystko po kolei”, **nie chce jeździć po dzielnicach**. Pozostałe dzielnice: tekstury z `san_francisco.dngc` bez jazdy, jeśli hash da się policzyć z pliku (niesprawdzone).

Obejścia ryzyk: szum upscalera przycinać, tekstury od razu skompresowane i wczytywane w tle, każdy kafelek osobno z zapasem kilku pikseli, alfa bez AI, średni kolor jak w oryginale, przy braku pamięci tylko drogi i parter fasad.

## Otwarte

- Skąd limit 120 FPS, nie ustalono.
- DLL-e OpenNR nie mają podpisu i nie były sprawdzane pod kątem bezpieczeństwa.

## Cofanie (najpierw zamknij grę)

- Ostatnia zmiana: `undo.ps1` w najnowszym `GAME\_backup\<etykieta>-<data>\`.
- Sam NR: `GAME\_backup\opennr-2026-12-07\undo.ps1`. Wszystko: `GAME\_backup\restore-all.ps1`.
