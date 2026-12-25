# redsf

Dwa osobne projekty wokół Driver: San Francisco (PC 1.04):

| Folder | Co to jest |
|---|---|
| [`mod/`](mod/) | mod na grafikę dla kart AMD: FSR 4, AO, GI, SSR, menu w grze. Kod w `mod/dsf-enhanced`, na bazie [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) (MIT) |
| [`rebase/`](rebase/) | próba nowego silnika, który czyta pliki z własnej kopii gry: miasto, auta, fizyka, HUD |

W repo nie ma plików gry ani danych z niej wyciągniętych. Potrzebna jest własna kopia w folderze `Driver San Francisco/`.
Cudzy kod w `rebase/lib` (driversf-forza, worldlod, Lua) i `mod/dsf-enhanced` ma własne licencje.
