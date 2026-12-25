# Stan prac nad grafiką

Ostatnia zmiana w grze: 2026-12-11 19:24. 2026-12-25 folder wszedł do monorepo `redsf` jako `mod/`; helper z FSR i post-FX przeszedł test bez gry w 1440p z nowej ścieżki, w samej grze jeszcze niesprawdzone.

## Co jest wgrane

| Efekt | Ustawienie | Stan |
|---|---|---|
| FSR 4.1.2 + NR | poziom 2 KLIMAT | działa; F11 |
| AO + relief | `AOStrength=1.3`, `Relief=1.2` | działa, użytkownik: „o wiele lepiej" |
| SSR | `0.6`, mokrość `0.4` | działa, użytkownik: „zajebiście" |
| Wgłębione okna | `Depth=0.12` | działa; F6 |
| GI | `GIStrength=0.5` | wgrane, brak oceny |
| Smugi słońca | `SunShaftsStrength=0.25` | wgrane, przy zwykłej jeździe się nie włączają: słońce jest 49,5° nad horyzontem, kadr sięga ok. 23° |
| Cienie kontaktowe | `ContactStrength=0.35` | poprawione 2026-12-11 (tylko na podłożu, bez kresek na autach), brak oceny |
| Kolory | Post Enabled 1.5, własny tone mapper wyłączony | ACES psuł klimat |
| Połysk dróg | Shiny Roads zmieszane 0.4 | wgrane, brak oceny |
| Wyostrzanie RCAS | `[Sharpen]` | działa |
| Menu | Insert | otwiera się; w jeździe niesprawdzone |

F9 przełącza cały post-FX. Przed oceną obrazu sprawdź `[DlssNr]` w `opennr-test\OptiScaler.ini`, bo użytkownik zmienia moc.

Wydajność w 1440p: bez FSR i NR ok. 120 FPS, z NR KLIMAT i post-FX ok. 65. NR z trzema przebiegami: ok. 28 FPS, ziarno, twardy kontrast i ciemni przechodnie. To wina NR, nie post-FX.

## Do sprawdzenia w grze przy okazji

- Menu: strzałki nie skręcają autem, zmiana poziomu NR działa (`Menu: NR level … running` w `dsf_enhanced.log`).
- GI: klimat, smugi światła za autami. Za jasno: 0.3, za słabo: 0.8.
- Cienie kontaktowe: czy zniknęły czarne kreski. W razie kłopotu wyłączyć.

## Następne zadanie: tekstury HD (decyzja użytkownika 2026-12-11, kod niezaczęty)

Mod zrzuca tekstury gry, upscaler AI powiększa wybrane 2x, mod podmienia je w locie po hashu zawartości. Plików gry nie ruszać.

Wiadomo:
- `Driver.exe` ma flagę LAA (4 GB).
- Hash jest gotowy: `ReplayFilmHash` w `src/replay_film.inl`. Podmiana w hooku `D5SetTexture` (`src/dlss5_feed.inl`). Hook `D5CreateTexture` rejestruje dziś tylko RT i głębię, zwykłe tekstury trzeba dopisać.
- Atlas fasad: 4096x4096 DXT5 w `san_francisco.dngc` (offset 0xE3B060), kafelki 128 px, alfa = maska szkła dla okien.

Najpierw sprawdzić logiem z jednej jazdy: pule i formaty tekstur, czy dane idą przez LockRect czy D3DX, czy doczytywanie miasta używa tych samych obiektów ponownie.

Etap 1: zrzut w ini (DDS z hashem w nazwie, tylko tekstury sceny, plansza zbiorcza) → asfalt, chodnik i 2-3 fasady → 2x → podmiana (D3DPOOL_DEFAULT) → klawisz porównania i pozycja w menu → pomiar FPS i wolnej przestrzeni adresowej. Etap 2 dopiero po ocenie użytkownika.

Uzgodnione obejścia ryzyk:
- Ziarno: relief czyta rozmytą jasność, szum upscalera przycinać.
- Zacięcia: tekstury od razu skompresowane, wczytywane w tle.
- Szwy: każdy kafelek 128 px osobno, z zapasem kilku pikseli.
- Alfa (połysk, szyby): zwykła interpolacja, bez AI.
- Kolor: średnia każdej tekstury jak w oryginale.
- Brak pamięci: tylko drogi i parter fasad.

Upscaler: kandydat Real-ESRGAN ncnn-vulkan (GitHub xinntao/Real-ESRGAN). Pobranie za zgodą, po podaniu pliku i rozmiaru.

## Otwarte

- Skąd limit 120 FPS, nie ustalono.
- DLL-e OpenNR nie mają podpisu i nie były sprawdzane pod kątem bezpieczeństwa.

## Cofanie (najpierw zamknij grę)

- Ostatnia zmiana: `undo.ps1` w najnowszym `GAME\_backup\<etykieta>-<data>\`.
- Sam NR: `GAME\_backup\opennr-2026-12-07\undo.ps1`. Wszystko: `GAME\_backup\restore-all.ps1`.
