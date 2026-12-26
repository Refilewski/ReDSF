# m6: silnik w Ruście i Vulkanie (wznów stąd)

Jazda po całym San Francisco jako zwykły program na Windows. Czyta wprost pliki gry użytkownika, bez eksportu.
Tło fizyki, HUD i efektów: `../m5/README.md`.

**Start:** `..\JEDZ.bat` (za pierwszym razem sam buduje). Budowanie: `build.ps1`, kilka sekund; shadery kompiluje `glslc` z Vulkan SDK.
Klawisze: W S A D, spacja, C, P, R, T, N, Tab, ~, F11 pełny ekran, **F7 następny nastrój, F8 obraz (PS3 albo PC), F9 nowe światło albo światło oryginału**. Auto, miejsce i grafikę (menu „Graphics”) wybiera się z menu okna; ustawienia grafiki zapisują się w `graphics.txt` obok programu.

## Stan (2026-12-26)

| Co | Wynik |
|---|---|
| miasto | 532 komórki, pełny detal do 900 m doczytywany w czasie jazdy, dalej uproszczone bryły z gry |
| auta | 150 ze 150 jeździ |
| dane | siatki, materiały, kolizje i parametry: 0 różnic wobec parserów Pythona (`dane.py`) |
| fizyka i kamera | 2585 odcinków jazdy i 20 000 punktów kolizji: 0 różnic wobec wersji web |
| obraz, wygląd oryginału | średnie kolory jak w wersji OpenGL z dokładnością do ok. 1 na 255 |
| obraz, nowy wygląd | średnio o 5-7 % jaśniejszy i trochę cieplejszy od oryginału (8 miejsc) |
| obraz PS3 i PC, kolory | zgodne z filmami i zrzutami z gry (niżej) |
| Vulkan | warstwa sprawdzająca: 0 błędów na zdjęciach we wszystkich trybach |
| okno | każda pozycja menu „Graphics”, zmiana auta, miejsca i rozmiaru, pełny ekran, zamknięcie: przechodzi |

Szybkość w 2560x1440 na RX 9070, na postoju: nowy wygląd ok. 150 kl./s (120-170), z path tracingiem 118, przy skali 67 % 376, wygląd oryginału ponad 1000 (bez czekania na ekran).
W jeździe klatka trwa 5-8 ms. Tuż po starcie, przez pierwsze ok. 30 klatek, zdarzają się klatki do 14 ms.

**Niesprawdzone:** ocena użytkownika (nowego wyglądu jeszcze nie widział); Anti-Lag 2 i FreeSync (włączają się, efektu nie zmierzono); rozglądanie się myszą; karty NVIDIA i Intel; dłuższa jazda.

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
Hipotezy: jak gęstnieje mgła i jak niebo przechodzi w kolor nastroju. Niebo jest własne, gładkie, bez chmur z gry.
Nieużyte: snopy światła z nastrojów, mocniejsza winieta z „Awesome”, `saturationDesatScale`. Nie wiadomo, kiedy gra bierze nastroje `_NV` (te same, bez ramki).

## Techniki z listy użytkownika

| Temat | Jest | Nie ma i dlaczego |
|---|---|---|
| światło | wypalone światło gry; odbite z promieni (jedno odbicie plus wypalone w trafionym miejscu); path tracing do 4 odbić; snopy słońca; HDR w środku, do ekranu zwykły obraz; czerwone światła stopu | Lumen (tylko Unreal), ReSTIR i DDGI (jedno światło: słońce, i gotowe wypalone, więc niewiele by dały), wyjście HDR na monitor |
| cienie | z promieni, miękkie zależnie od odległości, zastępują CSM, PCSS, contact shadows i VSM; zacienienie z promieni zamiast SSAO i GTAO | |
| odbicia | z promieni: lakier, szyby auta, okna budynków. Jezdnia i chodniki celowo suche | SSR, planar i cubemap: gorsze od promieni |
| materiały | wzory materiałów z gry; wypukłe fasady (parallax z własnym cieniem), wysokość odgadnięta z tekstury | pełne PBR (gra nie ma takich map), SSS (brak postaci), kaustyki, teselacja |
| geometria | mipmapy, anizotropia 16x, uproszczone bryły w oddali | Nanite (Unreal), mesh shadery i VRS (rysowanie brył to poniżej 1 ms) |
| krawędzie | TAA, FXAA, rysowanie w 150 % i 200 % (SSAA) | DLAA (NVIDIA), TSR (Unreal), SMAA i MSAA (TAA je zastępuje) |
| płynność | skala 50-77 % z odtwarzaniem z wielu klatek (własne, w roli FSR); Anti-Lag 2; V-Sync, najnowsza klatka, bez czekania (FreeSync) | DLSS i Reflex (NVIDIA); generowanie klatek: AFMF w sterowniku AMD |
| kamera | bloom, winieta, ziarno i kolory jak w grze, w trzech wersjach i 19 nastrojach; rozmycie ruchu, flara, wyostrzanie (RCAS z FSR 1, MIT); głębia ostrości i kolorowe brzegi domyślnie wyłączone | |

## Budowa

- Rust bez cudzych bibliotek. `vk.rs` (deklaracje Vulkana) robi `vk.py` z nagłówków SDK: uruchom po użyciu nowej nazwy `Vk…`.
- Windows SDK nie ma na dysku. Linkuje `rust-lld`; `build.ps1` bierze biblioteki z Windhawka i Visual Studio (`target/winlib`).
- Pliki gry: `pack.rs`, `map.rs`, `cars.rs`, `media.rs`, `data.rs`. Obliczenia, w tej samej kolejności działań co JS: `vehicle.rs`, `collision.rs`, `camera.rs`.
- Obraz: `gpu.rs` (Vulkan), `render.rs` (kolejność klatki), `city.rs`, `carmodel.rs`, `smoke.rs`, `hud.rs`, `relief.rs` (wysokość fasad), `src/shaders/`.
- Klatka: bryły → promienie cienia, odbić światła i snopów → odszumianie → światło → szkło i dym → wygładzanie i skala → efekty kamery → obraz gry → HUD.
- Bez promieni (starsza karta albo `DSF_NO_RAYS=1`) działa wygląd oryginału.

## Testy

`python ../sprawdz.py rust`: wszystko naraz. Osobno: `check.exe` (opis w `src/bin/check.rs`), `python dane.py 1` (całe miasto i wszystkie auta).
Zdjęcie bez okna: `dsf.exe --shot plik.png --place 2 --gas 1 --frames 120 --style "rays=0"` (reszta na początku `main.rs`), wypisuje też czasy karty.
Błędy Vulkana: `DSF_CHECK=1` i `VK_LAYER_PATH` na `Bin` w SDK. Podgląd składników światła: `DSF_SHOW=1`-`5` (spis w `light.comp`).

Długie jazdy na granicy przyczepności mogą się różnić od JS w ostatniej cyfrze: różnica na 16. miejscu narasta. Sam JS zaburzony o 1e-13 zmienia się tak samo.

## Dalej

1. **Niebo z gry, potem chmury przestrzenne (volumetric clouds)**: decyzja użytkownika z 2026-12-26, od tego zacząć.
   - Teraz niebo jest własne i gładkie: `clearSky`, `sky` i `skyLight` w `common.glsl`; rysuje je `light.comp`, odbicia biorą je w `trace.glsl`.
   - Kopuły nieba są w `Install/skies.sp` (nazwa z `configs.lua`: `SkyPackage`, `InitialSky = Default`). Gra dobiera kopułę do nastroju (`requestSkyDome` w `moodfunctions.lua`). W pliku jest 18 niebios (ClearDay 1-3, Sunset 1-3, Dawn 1-3, Afternoon 1-2, Orange, Chapter6, Chapter62, Dreamy 1-2, Desert 2-3), każde to dwie tekstury 2048 × 512: DXT1 i nieskompresowana (hipoteza: kolor i jasność, w shaderze jest `g_vSkyLogLuvBlendingControl`). Shadery `Sky_PS` i `Sky_VS` są w tym samym pliku. Które niebo do którego nastroju: `moodgroups.lua` (m.in. ClearDay2 przy „Coma”, Desert2 przy „Challenge_WhiteStripe”; kolejność do sprawdzenia).
   - Nastrój mnoży niebo przez `SkyParameters_fDbgExposureControl` i miesza z kolorem `vBlendingTargetColour`; to już jest w `Air` (`sky_up`, `sky_to`, `sky_mix`).
   - Chmury przestrzenne jako osobny przełącznik w „Graphics”, obok nieba z gry. Mają pasować do ciepłego, zamglonego klimatu i dawać cień na miasto. Pilnować szybkości: dziś 6,7 ms na klatkę w 1440p.
   - Wzorzec: zrzuty z modem i filmy YouTube `Dnl3NaTaBog` (obraz PS3) oraz `e9ueQvRc2gg` (goły PC).
2. Ocena użytkownika: obraz PS3 i nastroje (F7, F8), nowe światło kontra F9. Od niej zależy siła światła, snopów i odbić (`set` w `render.rs`).
3. `m5/krok.py` i `odtworz.py` porównują z nagraniami gry nadal fizykę z JS. Przepiąć je na Rust; do tego czasu zmianę fizyki robić w obu miejscach (`check kroki` pilnuje zgodności).
4. Program może zastąpić `share/`: odbiorca wskazuje folder gry i jedzie.
