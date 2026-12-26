# redsf

Dwa osobne projekty wokół **Driver: San Francisco** (PC 1.04, 2011):

| Folder | Co to jest |
|---|---|
| [`rebase/`](rebase/) | nowy silnik napisany od zera w Ruście i Vulkanie. Czyta pliki z własnej kopii gry: miasto, 150 aut, fizykę, światło, nieba i nastroje |
| [`mod/`](mod/) | mod na grafikę oryginalnej gry dla kart AMD: FSR 4, AO, GI, SSR, menu w grze. Na bazie [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) (MIT) |

Reszta tej strony dotyczy silnika i tego, jak blisko jest oryginału.

- [Obraz: gra i nasz silnik](#obraz-gra-i-nasz-silnik)
- [Nastroje i obraz z konsoli](#nastroje)
- [Jazda](#jazda-gra-i-nasz-silnik)
- [Czego jeszcze brakuje](#czego-jeszcze-brakuje)
- [Jak to jest mierzone](#jak-to-jest-mierzone)
- [Uruchomienie](#uruchomienie)

## W skrócie

Wzorem jest czysta gra bez modów, uruchomiona obok naszego silnika. Pomiary z 2026-12-26, RX 9070, 2560 × 1440.

| Co | Wynik |
|---|---|
| obraz, 24 miejsca w mieście | typowa różnica **1 %** (mediana 0,010 w skali 0-1), w 22 miejscach poniżej 2 % |
| obraz, wszystkie 19 nastrojów gry | 0,3-0,8 % |
| obraz, 4 różne auta | 0,5-0,6 % |
| przyspieszanie, hamowanie i wsteczny, 7 s i 89 m drogi | prędkość różni się średnio o 0,7 km/h, auto kończy 1,6 m od tego w grze |
| skręt i uderzenie w ścianę, 6 s | auto kończy 0,7 m od tego w grze |
| podłoże | 47,8 tys. miejsc, w których koła dotykały jezdni w grze: żadnego nie brakuje, wysokość zgodna do 0,5 mm (mediana) |
| szybkość | nowy wygląd ok. 150 kl./s |

## Obraz: gra i nasz silnik

To samo miejsce, to samo auto i ta sama kamera w obu programach. Trzecia kolumna to różnica: **szare znaczy tak samo**, jaśniejsze i ciemniejsze plamy są podbite dwukrotnie.

![Pięć miejsc: gra, nasz silnik i różnica](rebase/porownaj/obrazy/miejsca.jpg)

To, co widać w różnicach, to głównie liście (inaczej ułożone na wietrze), chmury (płyną w czasie), dym z wydechu i dłonie kierowcy.

| Miejsce | Średnia różnica na piksel (0-1) |
|---|---|
| śródmieście, dwie ulice | 0,005 i 0,010 |
| centrum | 0,011 |
| wzgórza | 0,011 |
| autostrada | 0,014 |
| most | 0,012 |
| pod wysokim mostem | 0,010 |
| pozostałe 17 miejsc, w większości losowych | 0,003-0,022, jedno 0,050 |

Pierwsza wersja tego wyglądu miała na dwóch ulicach śródmieścia 0,052.

### Gdzie wychodzi najgorzej

![Dwa najsłabsze miejsca](rebase/porownaj/obrazy/roznice.jpg)

W pierwszym miejscu auto w grze przewróciło budkę telefoniczną, a u nas budka nadal stoi. W drugim różni się dużo liści i drobny cień siatki.

### Skąd ta zgodność

Wzory nie są dobierane na oko. Pochodzą z shaderów i skryptów gry, a potem są sprawdzane na działającej grze. Przykłady:

- **Zasięg cieni.** Gra dzieli miasto na 400 pól i w każdym inaczej ustala, z jak daleka padają cienie: zwykle 150 m, a przy wysokich budynkach i moście do 425 m. Silnik czyta tę tabelę z pliku gry. Pod mostem różnica spadła z 0,033 do 0,010.
- **Światło miasta** jest wypalone w mapach gry, a z bliska dochodzą ostre cienie. Przejście między nimi leży 42-60 m od kamery, tak jak w grze.
- **Jasność obrazu** dostosowuje się jak w grze: ta sama siatka punktów, te same wagi i ta sama krzywa.

## Nastroje

Gra ma 19 nastrojów: inne światło, niebo, mgła i barwy. Silnik czyta wszystkie z jej skryptów. Różnice w tym samym miejscu: 0,003-0,008.

![Sześć nastrojów w grze i w silniku](rebase/porownaj/obrazy/nastroje.jpg)

### Obraz z konsoli

Wersja PC wyszła bez tabel barw, ziarna i ciemnej ramki z konsol. W silniku włącza je klawisz F8. Wzorem jest gra z modem „PostProcess Enable”, który je przywraca. Prawdziwej konsoli nie porównywaliśmy.

![Obraz z konsoli w grze i w silniku](rebase/porownaj/obrazy/console.jpg)

Różnica: 0,005-0,012 w 3 miejscach i 7 nastrojach. Latarnię po prawej na drugim zdjęciu przewróciło auto w grze.

## Jazda: gra i nasz silnik

Oba programy dostają ten sam gaz, hamulec, skręt i ręczny co 0,04 s, od tego samego miejsca, tym samym autem (Dodge Challenger). U góry prędkość, na dole tor jazdy z góry.

![Prędkość i tor jazdy w czterech próbach](rebase/porownaj/obrazy/jazda.png)

| Próba | Droga | Średnia różnica prędkości | Odstęp aut na końcu |
|---|---|---|---|
| gaz, hamulec i wsteczny, 7 s | 89 m | 0,7 km/h | 1,6 m |
| gaz i pełny skręt, uderzenie w ścianę, 6 s | 70 m | 1,0 km/h | 0,7 m |
| ręczny w zakręcie, uderzenie w ścianę, 6 s | 68 m | 1,0 km/h | 0,9 m |
| slalom na pełnym gazie z ocieraniem o ścianę, 7 s | 143 m | 3,3 km/h | 5,1 m |

W slalomie do 5. sekundy auta jadą prawie razem. Potem oba ocierają się o ścianę i w grze traci się przy tym więcej prędkości niż u nas. To największa znana różnica w jeździe.

- Silnik, skrzynia, sprężyny i hamulce zgadzają się z grą co do ułamka promila, opony i obrót do ok. 2 % (12 tys. kroków z nagranych jazd).
- Uderzenia w ściany są dopasowane do 101 uderzeń nagranych w grze: cztery kroki po uderzeniu prędkość różni się średnio o 1,9 km/h.

## Czego jeszcze brakuje

- Ruchu ulicznego, pieszych i kierowcy w aucie.
- Przewracania słupków, latarni i budek.
- Dokładnego ruchu wzdłuż ściany po uderzeniu.
- Prawdziwej wody.
- Misji w silniku. Osobno, bez grafiki, oryginalny skrypt pierwszej misji przechodzi do końca.

Niesprawdzone: karty NVIDIA i Intel, jazda w porównaniu z grą innymi autami niż Challenger, obraz podczas jazdy (zdjęcia są z postoju).

## Dwa wyglądy

- **Original**: tak jak czysta gra na PC. Jego dotyczą wszystkie porównania na tej stronie.
- **Modern**: światło, cienie i odbicia z promieni, chmury przestrzenne i tekstury 4x. Celowo wygląda inaczej niż gra.

Przełącza je F2.

## Jak to jest mierzone

Narzędzie z [`rebase/porownaj`](rebase/porownaj/) steruje działającą grą i naszym silnikiem naraz:

1. Ustawia w obu programach to samo auto w tym samym miejscu, z dokładnością do 1 mm.
2. Zatrzymuje czas w grze i zapisuje jej klatkę prosto z karty graficznej, bez zrzutów ekranu.
3. Rysuje to samo w naszym silniku, z tą samą kamerą i nastrojem.
4. Liczy średnią różnicę na piksel po zmniejszeniu obu obrazów do 1280 × 720. 0 znaczy to samo, 1 to różnica między czernią a bielą.

Umie też rozłożyć obraz na części (słońce, cienie, kolor, głębia i inne), więc od razu widać, skąd bierze się różnica. W plikach gry niczego nie zmienia.

Testy bez włączania gry, na nagranych jazdach: `python rebase/sprawdz.py rust` (ok. 10 s).

## Uruchomienie

Potrzebne: Windows, karta z Vulkanem 1.3 (do nowego światła także z promieniami), własna kopia Driver: San Francisco na PC, Rust i Vulkan SDK.

1. Połóż grę w folderze `Driver San Francisco/`.
2. Uruchom `rebase/JEDZ.bat`. Za pierwszym razem sam zbuduje program.

W, S, A, D jazda, spacja ręczny, C kamera, F2 wygląd, F7 nastrój, F8 obraz z konsoli, F12 to samo miejsce w prawdziwej grze. Resztę opisuje [`rebase/m6/README.md`](rebase/m6/README.md).

## Prawa

Projekt fanowski, niezwiązany z Ubisoftem. W repo nie ma plików gry ani danych z niej wyciągniętych, są tylko zdjęcia porównawcze.
Cudzy kod w `rebase/lib` (driversf-forza, worldlod, Lua) i `mod/dsf-enhanced` ma własne licencje.
