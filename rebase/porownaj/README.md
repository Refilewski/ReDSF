# porownaj: prawdziwa gra i nasz silnik w tym samym miejscu

Cel: obraz i jazda 1:1 z grą. Wzorcem jest czysta gra, bez modów (jak je wyłączyć i przywrócić: `mod/STATUS.md`).

**Dla Claude:** MCP `dsf-para` (`mcp_server.py`): `wlacz_gre`, `auto`, `teleport`, `zdjecia`, `jazda`, `ruch`, `stan`, `zamknij_gre`, `auta`, `nasz_silnik`, `lua_gry`.
**Dla użytkownika:** F12 w oknie naszego silnika przenosi prawdziwą grę w to samo miejsce i do tego samego auta. Gdy gra nie działa, sam ją włącza (ok. 1 min).
Bez MCP: `python para.py obraz cienie ao`. Obrazy trafiają do `out/` (poza repo, bo są z gry). Wyjątek na prośbę użytkownika: gotowe porównania w `obrazy/`, pokazuje je główne `README.md`.

## Dalej (kolejność użytkownika z 2026-12-26: najpierw obraz, potem jazda)

1. **Obraz: skończony** (2026-12-26, bez oceny użytkownika). Na prośbę użytkownika doszło 15 losowych miejsc i wszystkie nastroje (do zdjęć gra musi być poza menu pauzy):
   a) Nastroje: **wszystkie 19 porównane** (2026-12-26, ulica 2), błąd 0,003-0,008.
   b) **Zasięg cieni: rozwiązany** (2026-12-26). Skrypt gry `common/shadows.lua` ma tabelę 20 × 20 pól nad miastem (`lightOffsetsTable`), a zasięg to wartość pola + 75 m: zwykle 150 m, w 13 polach 225-425 m, tam gdzie są wysokie budynki i most.
      Pole wybiera położenie kamery: `int(((v obcięte do ±4500) · 38/9000 + 19) / 2)`, wiersz z `z`, kolumna z `x` (0x6AC3C0). Potwierdzone w działającej grze: 150, 275, 325, 375 i 425 m zgadzają się co do 1 cm, także 3 m od granicy pól. Niezmierzone: 225 m. Silnik czyta tabelę z pliku gry (`shades` w `media.rs`, `reach` w `render.rs`).
   c) **Obraz z konsoli (nakładka Console, F8): porównany, zgodny** (2026-12-26). `zdjecia konsola=true`: most na czas zdjęcia podstawia w grze ostatni krok obrazu z moda „PostProcess Enable” (oba programy, wzory stałych z 0x5DC580), pliki gry zostają czyste.
      Błąd 0,005-0,012 w 3 miejscach i 7 nastrojach, tyle co na obrazie PC; ziarno, ramka i barwy się zgadzają, w silniku nic nie trzeba było zmieniać. Ziarno i ramka są w 19 nastrojach takie same, różni je tylko tabela barw (29 numerów tabel zgodnych z `Driver.exe`). Kolejność ziarna i wygładzania krawędzi inna niż w grze (tam MLAA po ziarnie). Prawdziwej konsoli nie porównywano, wzorem jest mod.
   Nowe zdjęcie: `stan` (gdy gra nie działa: `wlacz_gre`), `ruch` wyłączony, `auto 62`, `teleport x=-432.7 z=2009.1 kierunek=120`, `zdjecia`. Widoki `kolor`, `slonce` i `cienie` pokażą, skąd bierze się różnica.
   Nastrój w grze: `lua_gry` `moodSystem.applyMood('Fog',0)`, cofnięcie `moodSystem.removeMood('Fog',0)`; przed zdjęciem poczekać 9 s, bo gra przyzwyczaja się do światła.
2. **Jazda (następny krok)**: lista „Do poprawienia” niżej. Po każdej zmianie `check gra` i te same próby.

Niesprawdzone: jazda innymi autami niż 62 i 173, obraz podczas jazdy, F12 przy wyłączonej grze, wyłączanie pościgów w trakcie prawdziwego pościgu.

## Co potrafi (sprawdzone w działającej grze 2026-12-26, auta 62 i 173)

- **Start bez menu**: kopia zapisów, gra, „Story”, odpowiedź na komunikat o serwerze Ubisoftu. Od pulpitu do miasta ok. 60 s, bez klawiatury i myszy.
- **To samo auto i lakier** w ok. 1 s. **Teleport** w 2-4 s: auto naprawione, zatrzymane, środek masy ten sam co do 1 mm. Kamera gry i dowolna własna.
- **11 widoków**: obraz, czern-biel, swiatlo, otoczenie, slonce, cienie, kolor, oswietlenie, glebia, normalne, ao. Wiersz: gra, nasz, różnica (szare = tak samo).
  Wzory głębi, normalnych i AO są z moda graficznego, przepisane do `widoki.py`; liczone tak samo dla obu programów.
- **Jazda**: ten sam gaz, hamulec, skręt i ręczny co 0,04 s w obu programach, tabela różnic. Gotowe próby (`TESTY` w `para.py`) albo własny plan.
- **Ruch**: osobno wyłącza auta na ulicach, przechodniów i pościgi. Pościgi są domyślnie wyłączone.
- **Hot reload**: `gra.lua` i most (`build.ps1`, gra może działać) podmieniają się same przy następnym poleceniu. Po `m6/build.ps1` otwarte okno silnika włącza się od nowa w tym samym miejscu (ok. 5 s razem z budowaniem).

## Jazda: różnice (Challenger 62, od postoju, ulica przy starcie misji z karetką)

Wzory jazdy zgadzają się z grą **takt po takcie**: przy tym samym stanie auta siły, silnik, hamulce i obrót różnią się o ułamki procenta, także na ręcznym, na wstecznym i przy ruszaniu. Zderzenia ze ścianą są dopasowane do 101 uderzeń nagranych w grze; brakuje słupków i latarni.

| Próba | Odstęp na końcu, przed zmianą i teraz |
|---|---|
| gaz i hamowanie, 7 s | 4,4 → 1,8 m (przy zatrzymaniu 1 m) |
| gaz, hamowanie i wsteczny, 7 s | 8,1 → 1,7 m |
| gaz i pełny skręt, do ściany | 2,6 → 0,6 m |

Poprawione 2026-12-26:
- Siła trzymająca stojące auto obciążała u nas silnik (w grze +0x148 = 0), więc każde ruszenie było o takt spóźnione.
- Samo narzędzie: gra zapisuje ruch sprzed taktu, a my po nim. Stąd był „hamulec o krok za wcześnie”. Oba programy zaczynają też teraz od tych samych obrotów silnika.

- **Uderzenie w ścianę** (`impulse`, `collide`). Błąd 4 takty po uderzeniu, średnio: obrót 18,8 → 6,9 st./s, prędkość 3,0 → 1,9 km/h. Ustalone na nagraniach:
  - Bryła auta to skrzynia z pliku auta (rekord 0 w UPVH, pierwsza z 5), węższa i krótsza niż blacha: Challenger ±0,93 m zamiast 0,97.
  - Jedno uderzenie przyspiesza obrót najwyżej o **0,35 rad/s** (20 st./s), reszta pchnięcia idzie w tor jazdy. Hamowania obrotu to nie dotyczy. Potwierdzone na pomiarach, w kodzie gry nieznalezione.
  - Auto się nie odbija (0), tarcie 0,3 przy mocnym uderzeniu, prawie zero przy ocieraniu.

Do poprawienia:
1. Przy uderzeniach pod kątem ponad ok. 55 st. od prostopadłej gra często dodaje 0,35 rad/s dwa razy, u nas raz: potem jej obrót to 43-50 st./s, nasz 25. Także dalszy ruch wzdłuż ściany z gazem: gra kręci się dalej, nasze auto staje (próba `reczny`, 6 s: kierunek -33 i 0 st.).
2. Gra przewraca słupki, kosze i latarnie, każde zabiera 3-6 km/h. U nas tych zderzeń nie ma.
3. Test `sprawdz.py rust miasto` pokazuje teraz więcej utknięć (39 → 54): auto nie odbija się od ściany, a losowy kierowca nie umie wycofać. Wpadnięcia w pustkę w 10 przejazdach: 2 → 5, mało, żeby ocenić; do obejrzenia.

Jak szukać: `Para.drive` zostawia w `Para.whole` cały stan auta z gry przed każdym taktem i po nim (rodzaj 8 w moście). Zapisany jako `.dsflog` czyta go `check takt PLIK 62`: wiersz na takt, gra obok nas. `check uderzenia 62 PLIKI` robi to samo dla uderzeń w ściany.
Nagrania i skrypty (`sciany.py`, `stan3.py`, `zasieg3.py`) są poza repo: `%LOCALAPPDATA%\Temp\claude\s\121872392606\scratchpad`. Gdy znikną, uderzenia trzeba nagrać od nowa: pełny gaz 3,6 s z (-432.7, 2009.1), kierunki 25-220.

## Obraz: różnice (wygląd Original)

Średni błąd na piksel (0-1). Średnia jasność różni się najwyżej o 0,0035.

| Miejsce | na początku | teraz |
|---|---|---|
| ulica 1 (-432.7, 2009.1) i ulica 2 (-320.2, 1947.9), auto 62 | 0,052 | 0,010 i 0,005 |
| to samo miejsce 2, auta 184, 280, 173 | | 0,006, 0,005, 0,005 |
| autostrada (-1706.5, -4090.5, 107.5) | 0,019 | 0,014 |
| (678, -2776.5, 177.5) | 0,019 | 0,009 |
| wzgórza (-4264.6, 1248.4, 87.5) | 0,015 | 0,012 |
| centrum (839.3, 2151.6, 137.4) | 0,015 | 0,012 |
| most (-3045, -978.7, 172.5) | 0,040 | 0,013 |
| 14 losowych miejsc | | 0,003-0,018, siatka z bliska 0,022, pod wysokim mostem 0,033 → 0,010 (zasięg cieni); przy przewróconej budce telefonicznej 0,050, bo u nas ona stoi |
| ulica 2 w pozostałych 18 nastrojach | | 0,003-0,008 |

Zostało, wszystko drobne: liście (inny układ na wietrze), chmury przesuwają się w czasie, krawędzie (FXAA, w grze MLAA), cieńsze przewody w dali, trochę jaśniejsze dalekie przęsła i billboardy, barwa barierki mostu.
Bez karty z promieniami Original nie był porównywany z grą.
To nie nasze błędy: przewrócona budka po teleporcie na chodnik, brak filarów w miejscu 1 i czubka wieży w miejscu 2 (gra je omyłkowo ukrywa), dym z wydechu, dłonie kierowcy, papiery, ślady opon, stan świateł ulicznych.

## Jak to działa

- `src/most.cpp` (`dsf_most.dll`) siedzi w pamięci gry: wykonuje Lua, zapisuje dowolny przebieg rysowania, podstawia sterowanie, omija menu. Rozmawia przez potok `\\.\pipe\dsf-most`. W folderze gry nic nie zapisuje.
  `podepnij.exe` ładuje jego kopię z `%TEMP%\dsf-most`. Starsza wersja oddaje grze oryginalny kod i zostaje bezczynna w pamięci.
- `gra.lua`: polecenia po stronie gry. `para.py`: oba programy razem. `m6/src/remote.rs`: nasz silnik bez okna (`dsf.exe --remote`).
- Testy bez gry: `build.ps1` (most i MCP). Z grą w mieście: `python sprawdz_mcp.py gra` (ok. 1 min).

Ustalone na działającej grze:
- Numery przebiegów rysowania zmieniają się z klatki na klatkę, dlatego zdjęcie powtarza się samo, aż trafi (do 9 razy). Numer -2 zapisuje do pliku `.stan` stan każdego rysowania: shadery, stałe i filtry tekstur. Trzecia linia `"x y"` mówi, które rysowania malują ten piksel.
- Sterowanie gracza wchodzi w 0x8735D0 (co klatkę, budzi stojące auto), kąt kół liczy 0x8AF860 (+0xDC, znak odwrotny niż u nas), krok fizyki to 0x8C0DF0.
- Stojące auto zasypia: teleport zmienia wtedy tylko obraz, a bryła fizyczna zostaje. Budzą je dopiero pedały (`Para.wake`).
- Własną kamerę gra przyjmuje tylko, gdy czas płynie; zatrzymać go trzeba potem.
- Alfa obrazu 16F = 1,0693 / odległość − 0,00005. Światło w grze i u nas jest w tych samych jednostkach.
- Gdy `Auto w grze się nie budzi`, gra może stać w menu pauzy (lista przebiegów ma wtedy ok. 30 wpisów). Wychodzi z niego użytkownik.
- Polecenie `road x z` naszego silnika stawia auto na najbliższej drodze, wzdłuż niej: dobre do losowych miejsc.
- Bez podanego lakieru gra losuje kolor, dlatego `gra.lua` podaje go zawsze.
- Średnia jasność u nas liczy się z gotowej klatki (`blink` w `render.rs`); z pierwszej po teleporcie wychodziła o 20 % za duża.
- Nastroje da się tylko nakładać (`Mood.new`, `Mood.addMoodUserDefined`); `difftextureintensity` w wersji PC nic nie robi.

Źródła: układ strony komunikatu z dsf-enhanced (MIT), tworzenie auta i kamera z driversf-forza (MIT).
