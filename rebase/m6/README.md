# m6: silnik w Ruście i Vulkanie (wznów stąd)

Jazda po całym San Francisco jako zwykły program na Windows. Czyta wprost pliki gry użytkownika, bez eksportu.
Tło fizyki, HUD i efektów: `../m5/README.md`.

**Start:** `..\JEDZ.bat` (za pierwszym razem sam buduje). Budowanie: `build.ps1`, kilka sekund; shadery kompiluje `glslc` z Vulkan SDK.
Klawisze: W S A D, spacja, C, P, R, T, N, Tab, ~, F11 pełny ekran, **F3 dlss5, F4 generowanie klatek, F5 tekstury 4x albo z gry, F6 chmury przestrzenne albo niebo malowane, F7 następny nastrój, F8 obraz (PS3 albo PC), F9 nowe światło albo światło oryginału**. Auto, miejsce i grafikę (menu „Graphics”) wybiera się z menu okna; ustawienia grafiki zapisują się w `graphics.txt` obok programu.

**Wszystko w jednym exe:** `DriverSF.exe` (3,37 GB, poza repo): program, 9 plików gry i 474 tekstury 4x. Czyta je sam z siebie (`src/bundle.rs`), nic nie rozpakowuje, nie potrzebuje folderu gry. Tylko do własnego użytku, bo ma w środku dane gry.
Od nowa po zmianach: `build.ps1`, potem `target\release\dsf.exe --pack DriverSF.exe` (kilka sekund). Granica to 4 GiB, większego exe Windows nie uruchomi, dlatego dlss5 (`nr/`, 1,2 GB) jest poza nim: działa, gdy folder `nr` leży obok.
Sprawdzone w pustym folderze: okno i zdjęcie jak ze zwykłej wersji, wszystkie pliki w środku zgodne bajt w bajt. Niesprawdzone: inny komputer. Komuś innemu dawać tylko mały `target\release\dsf.exe` (2,7 MB, bez danych gry): sam pyta o folder jego gry.

## Stan (2026-12-26)

| Co | Wynik |
|---|---|
| miasto | 532 komórki, pełny detal do 900 m doczytywany w czasie jazdy, dalej uproszczone bryły z gry |
| auta | 150 ze 150 jeździ |
| dane | siatki, materiały, kolizje, parametry i nieba: 0 różnic wobec parserów Pythona (`dane.py`) |
| fizyka | 12 tys. taktów z trzech jazd nagranych w grze: silnik, skrzynia, sprężyny i hamulce co do ułamka promila, opony, przyspieszenia i obrót z błędem do ok. 2 %, pochylanie i przechył nadwozia 3-15 % (90 % taktów) |
| kolizje | 47,8 tys. miejsc, w których koła dotykały jezdni w grze: żadnego nie brak, wysokość z medianą poniżej 0,5 mm, ta sama nawierzchnia w ponad 99,5 % |
| obraz, wygląd oryginału | średnie kolory jak w wersji OpenGL z dokładnością do ok. 1 na 255 |
| obraz, nowy wygląd | średnio tak samo jasny jak oryginał (od -2 do +4 %) i trochę cieplejszy (4 miejsca, 2 nastroje, z chmurami) |
| obraz PS3 i PC, kolory | zgodne z filmami i zrzutami z gry (niżej) |
| niebo i chmury | kopuły nieba z gry w 19 nastrojach; chmury przestrzenne z cieniem na mieście; płynne w ruchu (niżej) |
| tekstury 4x | wszystkie 474 tekstury miasta i aut (niżej); domyślnie włączone |
| generowanie klatek | własne; 135 kl./s policzonych, 270 pokazanych (niżej); domyślnie wyłączone |
| dlss5 | OpenNR przez program pomocniczy (niżej); domyślnie wyłączone |
| Vulkan | warstwa sprawdzająca: 0 błędów na zdjęciach we wszystkich trybach i w oknie z dlss5 i generowaniem klatek |
| okno | każda pozycja menu „Graphics”, zmiana auta, miejsca i rozmiaru, pełny ekran, zamknięcie: przechodzi |

Szybkość w 2560x1440 na RX 9070, na postoju: nowy wygląd ok. 150 kl./s (120-170), z path tracingiem 118, przy skali 67 % 376, wygląd oryginału ponad 1000 (bez czekania na ekran).
Chmury kosztują ok. 0,5 ms karty (mediana z 5 przebiegów: klatka 5,35 ms przed zmianą, 5,53 z niebem i chmurami) i 130 MB, niebo z gry kolejne 90-130 MB. Pomiary wahają się o ok. 1 ms.
W jeździe klatka trwa 5-8 ms. Tuż po starcie, przez pierwsze ok. 30 klatek, zdarzają się klatki do 14 ms.

**Niesprawdzone:** ocena użytkownika (nowego wyglądu, nieba, chmur, tekstur, generowania klatek i dlss5 jeszcze nie widział); Anti-Lag 2 i FreeSync (włączają się, efektu nie zmierzono); rozglądanie się myszą; prawdziwa karta NVIDIA (niżej) i Intel; dłuższa jazda.

## Karty NVIDIA (dodane 2026-12-26, na prawdziwym GeForce niesprawdzone)

- Wymagany Vulkan 1.3 (GTX 900 i nowsze). Nowe światło działa, gdy karta ma promienie (RTX); bez nich jest wygląd oryginału. Na wolnej karcie: F9 albo skala 50-67 %. Pamięci karty idzie ok. 2,1 GB w 720p i 2,5 GB w 1440p.
- Wybór karty (`gpu.rs`): osobna przed wbudowaną, z promieniami, z największą pamięcią. `DSF_GPU=nvidia` (kawałek nazwy) wymusza inną. Promienie włączają się dopiero, gdy sterownik potwierdzi funkcję, nie samą nazwę rozszerzenia.
- Shadery: usunięte miejsca, których wynik zależy od karty: kierunek prosto w górę (`turn` w `common.glsl`, brały go chmury), pierwiastek i potęga z liczby minimalnie ujemnej, NaN w pamięci odszumiania. Na Radeonie obraz bez zmian.
- **F3 na RTX 50 to prawdziwe DLSS 5**: w `nr/` mają leżeć tylko `dsf-dlss5-helper.exe` i `nvngx_dlssnr.dll` (skąd: `mod/dsf-enhanced/docs/dlss5-dlaa.md`), bez plików OpenNR. Obraz idzie tam i wraca przez `tone.comp`. Bez tej biblioteki F3 zostaje wyłączone, reszta działa.
- Nie ma: DLSS (skalowanie), DLAA, Reflex. Anti-Lag 2 na GeForce nic nie robi. Generowanie klatek (F4) jest własne, nie zależy od karty.
- Sprawdzone na RX 9070 bez rozszerzeń AMD (`DSF_NO_AMD=1`) i z profilem `VP_LUNARG_desktop_baseline_2024` z SDK (udaje przeciętną kartę): 0 błędów Vulkana, obraz ten sam; okno bez profilu też 0. Droga obrazu do DLSS 5 i z powrotem (`DSF_NR_TONE=1`): średnia różnica 0,7 na 255. Samego DLSS 5 nie uruchomiono.

## Obraz i nastroje (menu „Graphics”)

Trzy obrazy, każdy z nowym światłem i ze światłem oryginału:

- **PS3 post process** (domyślny): tabela barw, ziarno w pełnej sile i ciemna ramka, jak z modem „PostProcess Enable v1.5”. Ramkę wyłącza osobny przełącznik.
- **PS3, drobne ziarno**: to samo z ziarnem 10 razy słabszym.
- **PC as sold**: bez tabeli barw, ziarna i ramki.

Do tego 19 nastrojów gry. Program czyta je przy starcie z `moods.lua` i `SfxMisc.fchunk`: słońce, światło otoczenia, niebo, mgła, ekspozycja, poświata, tabela barw, ziarno, ramka.

Potwierdzone na plikach i obrazie:
- Mod zmienia tylko dwa programy karty w `SfxMisc.fchunk`. Tabele barw i ziarno są w obu wersjach te same.
- Fabuła używa nastroju „Coma” (tabela nr 3), a „ClearDay” dotyczy czasu sprzed wypadku. Do 2026-12-26 silnik miał tylko „ClearDay”, stąd brak sepii.
- Kolory cieni na filmie z obrazem PS3 (średnia z 13 kadrów): 54,45,24 i 96,77,55, w silniku 55,47,23 i 97,78,53. Na filmie z PC (8 kadrów): 48,49,38 i 83,78,57, w silniku 52,48,36 i 88,75,48.
- „ClearDay” po zmianie wygląda jak przedtem (średnia różnica 0,04 na 255).

Wniosek z filmu, nie z kodu gry: wersja PC wysyła na ekran liczby bez korekcji jasności, stąd ciemny, ostry kontrast.
Hipoteza: jak gęstnieje mgła.
Nieużyte: snopy światła z nastrojów, mocniejsza winieta z „Awesome”. Nie wiadomo, kiedy gra bierze nastroje `_NV` (te same, bez ramki).

### Niebo i chmury

**Niebo z gry** (potwierdzone na plikach, sprawdza je `dane.py`): `Install/skies.sp` ma 18 kopuł, każda to siatka 149 punktów i dwa obrazy 2048 × 512, kolor (DXT1) i jasność (8 bitów). Światło = (4 × kolor × jasność)².
Potem nastrój miesza je z `vBlendingTargetColour`, mnoży przez 2 do potęgi `SkyParameters_fDbgExposureControl` i odbarwia o `saturationDesatScale` (kod gry 0x595260 i shader `Sky_PS`; mgła nieba nie rusza). Kształt i wzór: `dome` w `common.glsl`, odczyt: `skies` w `media.rs`.
Niebo do nastroju wybiera `moodgroups.lua`, spis w `MOODS` (`media.rs`): „Coma” ma „Dreamy”, „ClearDay” ma „ClearDay2”. Hipoteza: nazwa z `requestSkyDome` to nazwa folderu w ścieżce materiału.
Obrazu nieba nie porównano jeszcze z kadrami z filmów. Słońce namalowane jest w tym samym kierunku co w silniku, ale na innej wysokości.

**Chmury przestrzenne** (własne, w grze ich nie ma; domyślnie włączone, tylko z nowym światłem): warstwa 950-2300 m, wiatr, cień na mieście, w odbiciach i w snopach słońca. Kolory biorą z nieba nastroju, z którego zdjęto malowane chmury.
Mapa całego nieba 4096 × 1024 rysuje się po kawałku, 1/64 na klatkę, a dwie gotowe przechodzą jedna w drugą. Koszt nie zależy więc od rozdzielczości. Po zmianie nastroju albo miejsca cała mapa powstaje w jednej klatce (z wyliczenia ok. 30 ms).
Ile chmur i jak mocny cień: `set[2]` w `render.rs`. Kształt: `cloud` w `clouds.comp`. Pomysły: A. Schneider 2015, M. Wrenninge 2013; kod własny.

## Tekstury 4x, generowanie klatek i dlss5

**Tekstury** (`hd.py`, `src/hd.rs`): 474 pliki w `hd/` (2,3 GB, poza repo), Real-ESRGAN, każdy bok 4 razy większy. Silnik doczytuje je w locie: start trwa tyle samo (ok. 1 s), pamięci karty idzie o 0,5-0,7 GB więcej, najdłuższa klatka w jeździe 6,7 ms (bez nich 6,8).
Różnicę widać z bliska: jezdnia przy aucie, chodnik, napisy i zegary. Z kamery za autem jest mała.
Brakujące dorabia `python hd.py`. Pełną mocą wywalało to użytkownikowi sterownik karty, dlatego skrypt pracuje małymi porcjami z przerwami. `ogranicz()` usuwa siatkę, którą AI robiła z drobnej cegły i asfaltu.

**Generowanie klatek** (`between.comp`, własne): obraz w połowie drogi między dwiema klatkami, z ruchu i głębi. HUD rysuje się osobno na obu. Koszt 0,5 ms w 1440p i jedna klatka opóźnienia.
Zgodność z naprawdę policzoną klatką przy 30 → 60 kl./s: 34,1 dB na wprost (powtórzona klatka 25,3), 31,0 na ulicy (27,3), 26,3 w zakręcie w dymie (22,3).
Prawdziwa klatka ma się pokazać w połowie czasu: mieści się w 40-65 % w 87 % klatek, z dlss5 tylko w 56-69 %. Sieć zajmuje kartę na 10 ms i nic jej nie przerywa; osobna kolejka obliczeniowa i kopiująca nie pomogły.

**dlss5** (`src/nr.rs`, `send.comp`): na Radeonie to **OpenNR**, bo DLSS NVIDII tam nie rusza (GeForce: „Karty NVIDIA”). Silnik podaje obraz, głębię i ruch programowi `dsf-dlss5-helper.exe` (MIT, z dsf-enhanced), a ten puszcza sieć i FSR 4.
Pliki leżą w `nr/` (1,2 GB, własna kopia z moda, poza repo; inne miejsce: `DSF_NR_DIR`). Biblioteki OpenNR są niepodpisane i nikt ich nie sprawdzał. Gdy czegoś brakuje albo program padnie, obraz zostaje bez zmian, a tytuł okna podaje powód; log: `nr/helper.log`.
W 2560x1440 sieć trwa 7 ms, razem z przesłaniem ok. 10 ms: 52 kl./s policzone, z generowaniem klatek 104 pokazane. Zmiana obrazu jest mała, a średnia barwa ta sama (sprawdzone w jednym miejscu, nastrój „Coma”).

## Techniki z listy użytkownika

| Temat | Jest | Nie ma i dlaczego |
|---|---|---|
| światło | wypalone światło gry; odbite z promieni (jedno odbicie plus wypalone w trafionym miejscu); path tracing do 4 odbić; snopy słońca; chmury przestrzenne z cieniem (volumetric clouds); HDR w środku, do ekranu zwykły obraz; czerwone światła stopu | Lumen (tylko Unreal), ReSTIR i DDGI (jedno światło: słońce, i gotowe wypalone, więc niewiele by dały), wyjście HDR na monitor |
| cienie | z promieni, miękkie zależnie od odległości, zastępują CSM, PCSS, contact shadows i VSM; zacienienie z promieni zamiast SSAO i GTAO | |
| odbicia | z promieni: lakier, szyby auta, okna budynków. Jezdnia i chodniki celowo suche | SSR, planar i cubemap: gorsze od promieni |
| materiały | wzory materiałów z gry; wypukłe fasady (parallax z własnym cieniem), wysokość odgadnięta z tekstury | pełne PBR (gra nie ma takich map), SSS (brak postaci), kaustyki, teselacja |
| geometria | mipmapy, anizotropia 16x, uproszczone bryły w oddali | Nanite (Unreal), mesh shadery i VRS (rysowanie brył to poniżej 1 ms) |
| krawędzie | TAA, FXAA, rysowanie w 150 % i 200 % (SSAA) | DLAA (NVIDIA), TSR (Unreal), SMAA i MSAA (TAA je zastępuje) |
| płynność | skala 50-77 % z odtwarzaniem z wielu klatek (własne, w roli FSR); generowanie klatek (własne); dlss5 (OpenNR); Anti-Lag 2; V-Sync, najnowsza klatka, bez czekania (FreeSync) | DLSS i Reflex (NVIDIA) |
| kamera | bloom, winieta, ziarno i kolory jak w grze, w trzech wersjach i 19 nastrojach; rozmycie ruchu, flara, wyostrzanie (RCAS z FSR 1, MIT); głębia ostrości i kolorowe brzegi domyślnie wyłączone | |

## Budowa

- Rust bez cudzych bibliotek. `vk.rs` (deklaracje Vulkana) robi `vk.py` z nagłówków SDK: uruchom po użyciu nowej nazwy `Vk…`.
- Windows SDK nie ma na dysku. Linkuje `rust-lld`; `build.ps1` bierze biblioteki z Windhawka i Visual Studio (`target/winlib`). `VCRUNTIME140.dll` jest wkompilowana (`crt-static`), `ucrt` zostaje z Windows.
- Pliki gry: `pack.rs`, `map.rs`, `cars.rs`, `media.rs`, `data.rs`. Obliczenia: `vehicle.rs`, `collision.rs`, `camera.rs`.
- Obraz: `gpu.rs` (Vulkan), `render.rs` (kolejność klatki), `city.rs`, `carmodel.rs`, `smoke.rs`, `clouds.rs`, `hud.rs`, `relief.rs` (wysokość fasad), `hd.rs` (tekstury 4x), `nr.rs` (dlss5), `src/shaders/`.
- Klatka: kawałek chmur → bryły → promienie cienia, odbić światła i snopów → odszumianie → światło → szkło i dym → wygładzanie i skala → dlss5 → efekty kamery → obraz gry → klatka pośrednia → HUD.
- Bez promieni (starsza karta albo `DSF_NO_RAYS=1`) działa wygląd oryginału.

## Testy

`python ../sprawdz.py rust`: wszystko naraz. Osobno: `check.exe` (opis w `src/bin/check.rs`), `python dane.py 1` (całe miasto i wszystkie auta).
Zdjęcie bez okna: `dsf.exe --shot plik.png --place 2 --gas 1 --frames 120 --style "rays=0"` (reszta na początku `main.rs`), wypisuje też czasy karty.
Błędy Vulkana: `DSF_CHECK=1` i `VK_LAYER_PATH` na `Bin` w SDK. Podgląd składników światła: `DSF_SHOW=1`-`6` (spis w `light.comp`; 6 to całe niebo i mapa cienia chmur). `--look kierunek,góra` obraca kamerę zdjęcia (radiany, w górę ujemne). `--every N`: tyle kroków fizyki na klatkę; `--between plik.png`: ostatnia klatka pośrednia. `DSF_TIMES=1` dopisuje czasy karty do tytułu okna.

## Fizyka

Wzorem jest sama gra. **Po każdej zmianie w `vehicle.rs`: `check gra`** (1 s). Puszcza trzy nagrania z `../m5/logs` takt po takcie z pełnym stanem z gry, potem odcinki po 1,5 s i sprawdza jezdnię pod kołami; granice są w `LIMITS`.
Wersja web i JS porzucone 2026-12-26 (decyzja użytkownika); opis wzorów i pomiarów zostaje w `../m5/README.md`, nazwy funkcji w `vehicle.rs` są te same.
Wpisane 2026-12-26 z kodu gry:
- **Moment silnika** (0x8BEE70): przyspieszający silnik przechyla auto, p512 to kierunek wału. Potwierdzone na nagraniach: błąd przechyłu (90 %) spadł z 29,0 / 26,3 / 6,1 do 9,6 / 6,7 / 2,9 st./s².
- Sprzęgło (0x8C3CF0, p569, p570), balans na wstecznym i przy ręcznym (p349, p350), miękki grunt (0x8B8110, p519-p521, p526). Odczytane z kodu; **nagrania tego nie sprawdzają**, bo oba nagrane auta mają tu wartości domyślne.
- **Ustawienie kół na ekranie** (0x873B00, dane z 0x874EA0; w `carmodel.rs`): pochylona oś zwrotnicy (p585-p587), pochylenie przy ugięciu (przód p588-p590, tył p591-p593), sztywna oś, gdy druga liczba jest ujemna, i boczne ugięcie opony (p595).
  Gra unosi przy tym pochylone koło, w niektórych autach o 9 cm. Tego nie ma, bo koło wisiałoby nad jezdnią; nie wiadomo, czy w grze to widać. Do funkcji 0x873B00 nie prowadzi żadne jawne wywołanie.

## Zniszczenia

Kod: `src/damage.rs` (siła, części, zawiasy, odpadanie), `cars.rs` (`Panel`, `Bend`), `carmodel.rs` (`Model::dent`: nowe punkty i struktury dla promieni tylko po uderzeniu), `surface.glsl` (`scratch`). Fizyka jazdy bez zmian: `vehicle.rs` tylko zapisuje uderzenia w `blows`.
R naprawia i stawia na koła, T naprawia i wraca na start. Podgląd bez jazdy: `dsf.exe --shot p.png --car 62 --place 2 --look "2.2,-0.25" --hit "0.3,0.3,2.3,0,0,-1,22" --then 200 --hurt` (miejsce i kierunek od auta, m/s).

**Odczytane z `Driver.exe`** (Ghidra, w działającej grze niesprawdzone):
- Uderzenie (0x89E9B0): poniżej 0,5 m/s nic; x = v · 0,074568 (1 przy 30 mil/h), powyżej 1 liczy się x²; uszkodzenie = 0,05 · x · 1,15 (nie auto). Od dołu i od dachu mnożnik do 0,3 (0x8816A0). Suma auta w 0x881A00, wrak przy 1.
- Rozkład na części (0x8858F0): zasięg = rozmiar auta w kierunku uderzenia · (suma + 0,01) · p138 · 1,5 (szyby jeszcze · 1,5), spadek 1 − (odległość / zasięg)², część dostaje 4-krotność. Każda część ma dwie liczby, prawą i lewą stronę (0x89DCF0).
- Szyby: 3 stany pęknięcia od sumy obu stron 0,15 / 0,3 / 0,6 (0x89B070); stany leżą w teksturze szyb co 0,25 w pionie.
- Stany części (0x89DE20): 2 luźna, 3 wisi, 4 odpadła. Zderzaki i bagażnik od sumy auta 0 / 0,4 / 0,75, maska 0,1 / 0,75 / 0,97; jedno uderzenie podnosi stan o 1 (powyżej 0,25) albo o 2 (powyżej 0,6). Drzwi i błotniki tylko się gną, odpadają dopiero przy 0,97.
- Zgnieciony kształt, zawiasy i bryły części są w plikach aut (`lib/driversf-forza/research/damage.md`, `upvh.md`).

**Moje:** ruch luźnych części, lot i leżenie odpadłych (nie zderzają się z autem ani ścianami), odpadanie lusterek i spoilerów, siła rys i kolor blachy, jedno uderzenie z kilku punktów styku naraz.
**Nieznane:** mnożniki auta spoza znanych parametrów (0x3444, 0x344C, 0x3450) przyjęte jako 1.

**Sprawdzone:** testy `sprawdz.py rust` bez zmian, 0 błędów Vulkana, obrazy Challengera (62) po uderzeniu przez `--hit`.
**Niesprawdzone:** prawdziwe rozbicie auta w jeździe, odpadanie i leżenie części, inne auta, czas klatki w chwili uderzenia, R i T po zniszczeniu.
**Brakuje:** wgniecenia z arkusza gry jako normalne (RGB tekstury `00122b6db3fa1227`, płasko = 126, 87, 255), zabrudzenia, dym z silnika, wpływ na jazdę, test zniszczeń w `check`.

## Dalej

**Wstrzymane 2026-12-26 decyzją użytkownika („odpuszczamy na razie”).** Wznawiać dopiero, gdy sam o to poprosi. Lista niżej zostaje bez zmian.

**Opinie z Discorda (2026-12-26, wkleił użytkownik; po jednym przesłanym dalej obrazku, nie wiadomo którym i z jakimi efektami):**
- „devoid of any life or style”, „I don't like how it looks now”, „what's the point”. Wprost dwie osoby, reszta z drugiej ręki, w tym dwóch youtuberów od wyścigów.
- Jedna z nich nie chce remastera wcale bez zespołu artystów, którzy utrzymaliby styl oryginału, i nie chce pracy z AI. Tego grafika nie zmieni.

**Propozycje Claude po tych opiniach (użytkownik ich jeszcze nie zatwierdził):**
- domyślnie wygląd oryginału: światło gry, obraz PS3, tekstury z gry; nowe światło, chmury i tekstury 4x jako opcje;
- najpierw ruch uliczny, potem woda, dopiero później kolejne efekty: miasto jest puste, a to najbardziej odbiera mu życie;
- sprawdzić asfalt: na zrzutach wygląda na przeostrzony i ziarnisty;
- mówić „nowy silnik do własnej kopii gry”, nie „remaster”;
- pytać o konkret: to samo miejsce w oryginale i u nas, co wygląda gorzej (kolory, asfalt, niebo, auto).

0. **Decyzja użytkownika z 2026-12-26, po kolei: koła i brakująca fizyka (zrobione), zniszczenia auta (zrobione w większości, lista braków w „Zniszczenia”), ruch uliczny (nieruszony).** **Najpierw jednak artefakty generowania klatek, zgłoszone przez użytkownika** („artefakty są”, 2026-12-26, zrzuty z jazdy 142 km/h i z poślizgu w dymie; F3 i F4 włączone).
   - Zmierzone: klatki prawdziwe są czyste, psuje tylko `between.comp` (F4), dlss5 nie. Obrysy koła i zderzaka w dymie odtworzone; poszarpana ciemna krawędź auta w zakręcie jeszcze nie, próba była na wprost.
   - Przyczyna 1 (z kodu): w gałęzi „tylko w poprzedniej klatce” `!car(u)` sprawdza numer z **obecnej** klatki, więc w zakręcie na jezdnię trafiają strzępy auta. Poprawka: trzymać numery z poprzedniej klatki (kopia `parts[4]`, R16_UINT, w `Twin`; `Image::copy` używa filtra LINEAR, dla liczb całkowitych musi być NEAREST), podać je w `Between` i sprawdzać `carOld`; to samo w gałęzi `hit`: gdy `car(at)` różni się od `carOld(o)`, brać tylko nową klatkę.
   - Przyczyna 2: dym nie ma głębi ani ruchu, a pod nim każda strona obrysu auta jedzie inaczej. Poprawka: dym ma zapisywać pokrycie w alfie `colour` (dziś zawsze 1): nowe pole w `gpu::Look` z `srcAlphaBlendFactor = ZERO` tylko dla dymu, wtedy alfa = 1 − dym; w `between.comp` w gęstym dymie mieszać `(now + was) / 2` bez przesuwania.
   - Próba: `dsf.exe --size 2560x1440 --place 1 --steps 1700 --gas 1 --frames 40 --every 5 --shot r.png --between m.png --style "twice=1 dlss5=0 paths=1"` (r prawdziwa, m wygenerowana); dym: `--steps 900 --slide`; do zakrętu przy dużej prędkości trzeba dodać opcję ze skrętem i gazem, bo `--steer` działa też w czasie rozpędzania.
   - Do czasu poprawki pomaga wyłączenie F4.

   **Druga usterka do naprawy, też zgłoszona przez użytkownika (2026-12-26, zrzut rozbitego Challengera z lewej strony): po mocnym uderzeniu w przód koło wystaje z nadkola do przodu, a róg błotnika i resztki zderzaka przechodzą przez oponę.**
   - Przyczyna (z kodu): `Whole::points` w `carmodel.rs` przesuwa do zgniecionego kształtu tylko nadwozie, a koła nie mają `bend` i stoją tam, gdzie w całym aucie. Nadkole cofa się więc względem koła.
   - Do sprawdzenia w `Driver.exe` przed poprawką: czy gra przesuwa koło po zderzeniu i czy zgniata tak mocno. U nas przy sumie auta 0,51 (wrak przy 1) cały lewy przód ma już 1,00, czyli pełne zgniecenie; podejrzane są 4-krotność części, zasięg i nieznane mnożniki auta (0x3444, 0x344C, 0x3450).
   - Poprawka zależy od wyniku: słabsze zgniatanie jak w grze albo cofnięcie koła razem z nadkolem (tylko na ekranie, bez zmian w `vehicle.rs`).
   - Próba (odtwarza zrzut): `dsf.exe --size 1600x900 --car 62 --place 2 --look "-1.57,-0.05" --hit "0.6,0.3,2.3,0,0,-1,40" --then 200 --hurt --shot p.png`. Sprawdzić też słabsze uderzenia, tył i kilka innych aut.

   Potem ruch uliczny. Źródła: `../CLAUDE.md`, „Nowe ustalenia z xob0t/driversf-forza”.
   **Prawdziwa woda** (życzenie użytkownika z 2026-12-26: obecna „wygląda jak ścieki”; nieruszona).
   - Przyczyna (z kodu): woda to zwykła tekstura z gry, z tym samym materiałem co estakady i daleki teren (`OPEN_SKY` w `map.rs`); nie ma fal, odbić ani głębi.
   - Do zrobienia: znaleźć materiały wody w plikach miasta i dać im osobny znacznik; ruchome fale, odbicie nieba i miasta z promieni (mocniejsze pod małym kątem), odblask słońca, kolor głębi, wersja bez promieni. Jezdnie i chodniki zostają suche.

1. **Ocena użytkownika**: dlss5, generowanie klatek i tekstury (F3-F5), niebo i chmury (F6), obraz PS3 i nastroje (F7, F8), nowe światło kontra F9. Od niej zależy ilość chmur, siła cienia, światła, snopów i odbić (`set` w `render.rs`).
   Wzorzec: zrzuty z modem i filmy YouTube `Dnl3NaTaBog` (obraz PS3) oraz `e9ueQvRc2gg` (goły PC).
2. Program może zastąpić `share/`: odbiorca wskazuje folder gry i jedzie.
