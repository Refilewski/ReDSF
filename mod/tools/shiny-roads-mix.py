"""Miesza polysk drog (kanal alfa 5 tekstur DXT5) miedzy oryginalna mapa gry a modem Shiny Roads.
Uzycie: python -I shiny-roads-mix.py <oryginal.dngc> <shiny.dngc> <sila 0..1> <wynik.dngc | ->
Z "-" tylko wypisuje srednie. Oryginalow nie zmienia; kolor tekstur zostaje bez zmian."""
import shutil, sys
import numpy as np

# (poczatek, dlugosc) zmienionych tekstur, z porownania obu plikow
RUNS = [(0x2551a60 , 699088), (0x26079d0, 87408), (0x2647dc0, 699088), (0x26f2970, 349552), (0x275d610, 87408)]

def decode(b):                       # b: N x 8 (blok BC4) -> N x 16 alf
    b = b.astype(np.int64); a0, a1 = b[:, 0], b[:, 1]
    bits = sum(b[:, 2 + i] << (8 * i) for i in range(6))
    idx = np.stack([(bits >> (3 * i)) & 7 for i in range(16)], 1)
    p8 = [a0, a1] + [((7 - i) * a0 + i * a1) / 7 for i in range(1, 7)]
    p6 = [a0, a1] + [((5 - i) * a0 + i * a1) / 5 for i in range(1, 5)] + [a0 * 0, a0 * 0 + 255]
    pal = np.where((a0 > a1)[:, None], np.stack(p8, 1), np.stack(p6, 1))
    return np.take_along_axis(pal, idx, 1)

def encode(v):                       # 8 poziomow miedzy min i max bloku
    hi, lo = np.rint(v.max(1)).astype(np.int64), np.rint(v.min(1)).astype(np.int64)
    step = np.rint((hi[:, None] - v) * 7 / np.maximum(hi - lo, 1)[:, None]).clip(0, 7).astype(np.int64)
    idx = np.where(step == 0, 0, np.where(step == 7, 1, step + 1))
    idx[hi == lo] = 0
    bits = sum(idx[:, i] << (3 * i) for i in range(16))
    out = np.empty((len(v), 8), np.uint8); out[:, 0] = hi; out[:, 1] = lo
    for i in range(6): out[:, 2 + i] = (bits >> (8 * i)) & 255
    return out

def main():
    src, shiny, k, dst = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4]
    if not 0 <= k <= 1: sys.exit("sila 0..1")
    a, b = np.memmap(src, np.uint8, "r"), np.memmap(shiny, np.uint8, "r")
    if len(a) != len(b): sys.exit("rozne rozmiary plikow")
    blocks = []
    for start, size in RUNS:
        n = (size + 15) // 16
        x, y = (np.array(m[start:start + n * 16]).reshape(n, 16) for m in (a, b))
        # Mod ma ok. 1/4 blokow koloru skompresowanych od nowa; wynik bierze kolor z gry.
        if (x[:, 8:] == y[:, 8:]).all(1).mean() < 0.5: sys.exit(f"{start:#x}: to nie te tekstury, inne pliki niz oczekiwane")
        va, vb = decode(x[:, :8]), decode(y[:, :8])
        mix = va + k * (vb - va); enc = encode(mix); got = decode(enc)
        print(f"{start:#x}: bloki {n}, srednia alfa gra {va.mean():.1f}, shiny {vb.mean():.1f}, wynik {got.mean():.1f}, blad {abs(got - mix).mean():.2f}")
        x[:, :8] = enc; blocks.append((start, x.tobytes()))
    if dst != "-":
        shutil.copyfile(src, dst)
        with open(dst, "r+b") as f:
            for start, data in blocks: f.seek(start); f.write(data)

main()
