# Milestone 3: oryginalne skrypty gry na atrapach silnika

Stan: 25 grudnia 2026. Bez grafiki, dźwięku i fizyki jazdy.

## Uruchomienie

    sh build_lua.sh              # raz: out/lua32.exe (potrzebny Windhawk, używany jest jego clang)
    python run.py 150 jedzie     # zastępczy gracz jedzie do celu
    python run.py 150 stoi       # próba kontrolna: gracz nie rusza
    python run.py 150 zle        # próba kontrolna: gracz jedzie w przeciwną stronę
    python natives.py            # spis funkcji silnika w skryptach: out/natives.tsv

Po każdym uruchomieniu `out/used.tsv` zawiera użyte funkcje silnika, liczbę wywołań i to, czy
funkcja działa, czy jest pustą atrapą. `out/` jest w `.gitignore`: leży tam bajtkod gry.

## Wynik

Niezmienione skrypty z `media/*.fchunk` przechodzą całą drogę od nowego zapisu do końca
pierwszej misji („Exposition 01 Forty Adam Thirty"), bez błędów Lua:

1. własny loader gry wczytuje 469 plików, potem pliki rozdziału, razem 554,
2. start sesji, przerywnik 8, prośba o miasto w punkcie startu misji, model auta 62,
3. AI prowadzi 5 s, potem skrypt oddaje sterowanie graczowi,
4. trzy cele jazdy, na końcu znowu AI, ekran końcowy, zapis gry, postęp 1 -> 2,
5. przerywnik 9 i start następnej misji („Exposition pre crash chase").

| Gracz | Misja 1 | Czas w symulacji |
| --- | --- | --- |
| jedzie do celu | ukończona, gra uruchamia następną | 63 s |
| stoi | nieukończona | 150 s (limit) |
| jedzie w złą stronę | nieukończona | 150 s (limit) |

O zaliczeniu decydują więc skrypty gry, a nie atrapy. Cała symulacja trwa poniżej sekundy.

Misja 2 startuje, ale zatrzymuje się po kilku klatkach (`targetstyles.lua:1001`, znacznik na
ściganym aucie). Nie była dalej badana.

## Ile funkcji silnika trzeba napisać

- Wszystkie skrypty razem odwołują się do 139 bibliotek i 1171 pól; 852 z nich ma opis w spisie API.
- Start gry i misja 1 używają 323 funkcji. 80 z nich coś tu robi, 243 to puste atrapy.
- Najwięcej użytych: zapcontroller (Shift) 35, minimap 34, GameVehicleResource 22, ProfileSettings 19.

Liczba 323 to nie jest zakres gry: następne misje dołożą pościgi, ruch uliczny, Shift i kaskaderkę.

## Co jest udawane

- Auto przesuwa się po prostej do celu, przez budynki. Nie ma fizyki, kolizji ani ruchu ulicznego.
- `Atlas` (sieć dróg) to jedna prosta droga wzdłuż osi z. Cel „w pasie drogi" sprawdza więc tylko z.
- Przerywniki trwają sekundę i nic nie pokazują. Dialogi, dźwięk, HUD i minimapa to puste funkcje.
- Zapis gry jest tylko w pamięci.
- Puste atrapy mogą ukrywać błędy: brak błędu nie znaczy, że funkcja zrobiła to, co w grze.

## Ustalenia

Potwierdzone na plikach:
- 19 paczek, 1598 skryptów. SCRR > SCRH (liczba), SCRC (rekordy po 12 bajtów: przesunięcie, skrót,
  nieużywane), SCRS (bajtkod LuaQ jeden za drugim).
- Bajtkod to Lua 5.1, 32 bity, liczby `float`. Ma nazwy, ścieżki i numery linii. Wyjątek:
  7 skryptów z `ScriptsTutorials` ma `double` i tu się nie wczyta.
- W paczkach gry brakuje `routedatae3files.lua` i `dailyupdatedisplay.lua`; to nie przeszkadza.

Potwierdzone działaniem skryptów:
- Silnik woła kolejno `loadScripts`, `launchScripts`, `EnterSession`, a potem co krok
  `updateLuaUserFunctions` i `updateLuaFunctions`. Po wejściu do auta woła `CallbackOnZapToVehicle`.
- Wektory mają indeksy 0-3. Obiekty silnika mają `type()` równe "userdata".
- Kierunek jazdy to (sin h, 0, cos h).
- `withinSweptRadius(a, aPoprz, b, bPoprz, r)` zwraca też kwadrat odległości.

Hipoteza: krok symulacji 120 Hz i kolejność wywołań w kroku. Nie porównano z działającą grą.

Pułapka: gra ustawia `collectgarbage("setpause", 50)`, a Lua 5.1.2 potrafi się wtedy zapętlić
przy `collectgarbage("step")`. `host.lua` pomija to ustawienie.

## Źródła

- Lua 5.1.2 (MIT), źródła z `../lib/lua`.
- Spis API skryptów: driversf-forza (MIT), `research/lua-api.tsv` i `research/game-lua.md`.
- Zdekompilowane skrypty z https://github.com/olanovski/dsf-decompiled czytano tylko dla
  orientacji. Nic z nich nie jest w tym folderze.
