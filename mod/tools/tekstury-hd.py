"""Powieksza 4x wybrane tekstury ze zrzutu ([Textures] Dump=1) do dsf_enhanced\\textures.

python -I mod/tools/tekstury-hd.py <folder zrzutu> <folder wynikow> [hash ...]

Real-ESRGAN daje ostrosc, a oryginal jasnosc i kolor: po pomniejszeniu wynik ma byc taki jak oryginal
(samo AI ochladza barwy i wygladza asfalt). Barwa jest poprawiana tylko w plamach wiekszych niz kilka
pikseli, bo drobne to slad kompresji oryginalu. Alfa (polysk, szyby) bez AI. Plik ma poziomy 4x i 2x,
mniejsze mod bierze z tekstury gry, wiec z daleka obraz sie nie zmienia.
Wycieta alfa (liscie, ploty): AI dostaje obraz z kolorem dociagnietym pod dziury, inaczej czern spod nich weszlaby
na krawedzie. Kontur jest wygladzony bez AI, a powierzchnia lisci i pretow zostaje taka jak w oryginale.
"""
import glob
import io
import multiprocessing
import os
import struct
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image

ESRGAN = os.path.expanduser(r"~\realesrgan\ncnn")
ATLAS = "67A8DA72"  # fasady: kafelki 128, srodek 112 zawija sie (sprawdzone na wszystkich 1024)
ASFALT = ["EFB38AFF", "AFD0F45D", "B8ACA224", "B4D7F305", "3EDF0769", "39E7D7F6"]
CHODNIKI = ["91BF40D2", "D75A15A5", "2F677198", "1566300B", "751AFB24", "5ED594EC", "CC54E522",
            "2C039DCE", "9F19384F", "8F1EC0A5", "1CE040D8", "236D5DD4", "7BF0BDAE"]
SCIANY = """75B549D8 1EE4F569 F9068115 381B00E7 C085AF9F 91CABB3F 4FD562BE 313A2A59 A25B512B B3219EAF""".split()
# Bez 349B9D97, 219896C2 i DC873A63: trawa dostaje kratke przy kazdej sile, zostaje oryginal.
ZIEMIA = """16A2280C 05195771 6FC80DDC 728AC1A7 E6E18B06 256C8DFD 2744CD3B 37330DEA 1368F3BD
    97AC559A ED171DA3 850C1FAB 51C00F42 6EEA1A2B""".split()
PLOTY = """97D7A517 0B7843F1 156BAE93 1A0ECC69 CD263A8A C0C53E2A 0CB37795 269B6672 339A0B8E 3920425B 21CFD516 1FFF4A99
    44A8CE0E 5D0104A5 606A8BF8 936D1241 9A0F2EB4 B5447ECA DEE08D47 98ABA57D 2C2DB4D4 C96333EB 0A7587B5 53E1D3C8
    D74498E9 B7D7F6EA 08F03F49 056E1DFE""".split()
DRZEWA = """4554C835 5BF7343F 7551C183 85B9B580 5983F10A 0990C0EE A9F76A5F 52AFDAE6 8BF897F3 0D3D2E94 30D94121""".split()
AUTA = """17401830 20A8B9A5 23E3CA00 29BD66EC 3045FCC6 338B233C 48F9B72E 49EFABEF 4BB93E4B 4F36F4B6 51D40EFA 58F7009D
    6333E640 6454436D 6639CAEE 6DCDF00A 963AA597 98AE1D00 9B27E07C ABF6E525 C717579F CB53992D E2CFD839 E9B10ED3
    F4612A41 F4A7C4D5 FCA04146""".split()
# Tu samo AI dorysowuje plamki na kracie albo obwodki poprzeczek: polowa sily.
SLABIEJ = {"D74498E9", "97D7A517", "0B7843F1", "156BAE93", "1A0ECC69"}
ZAPAS = 24
SKALA = 4
JASNOSC = np.array([0.299, 0.587, 0.114], "f4")


def mniej(x, n):
    h, w, c = x.shape
    return x.reshape(h // n, n, w // n, n, c).mean((1, 3))


def wieksze(x):
    h, w, c = x.shape
    return np.stack([np.asarray(Image.fromarray(x[..., i], "F").resize((w * SKALA, h * SKALA), Image.BICUBIC)) for i in range(c)], 2)


def rozmyj(x, sigma=5):
    r = 3 * sigma
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2).astype("f4")
    k /= k.sum()
    for os_ in (0, 1):
        p = np.pad(x, [(r, r) if i == os_ else (0, 0) for i in range(3)], "edge")
        x = sum(k[i] * p.take(range(i, i + x.shape[os_]), os_) for i in range(2 * r + 1))
    return x


def zawin(x, n):
    return np.pad(x, ((n, n), (n, n), (0, 0)), "wrap")


def popraw(oryginal, ai):
    """Wynik Real-ESRGAN (4x) zmieniony tak, zeby po pomniejszeniu mial jasnosc i barwe oryginalu."""
    for _ in range(2):
        r = oryginal - mniej(ai, SKALA)
        y = (r @ JASNOSC)[..., None]
        ai = ai + wieksze(y + rozmyj(r - y))
    return ai


def czy_wycieta(rgba, format_):
    """Alfa to wyciecie, a nie polysk: prawie same 0 i 255."""
    a = rgba[..., 3]
    if format_ == "DXT1":
        return bool(a.min() < 255)
    return bool(((a > 20) & (a < 235)).mean() < 0.06 and (a <= 20).mean() > 0.05 and (a >= 235).mean() > 0.05)


def zalej(rgb, m):
    """Pod dziurami (m == False) kolor z najblizszego otoczenia. Boki sa potegami dwojki."""
    if m.all():
        return rgb
    if min(m.shape) == 1:
        return np.where(m[..., None], rgb, rgb[m].mean(0) if m.any() else 128).astype("f4")
    waga = mniej(m[..., None].astype("f4"), 2)
    male = zalej((mniej(rgb * m[..., None], 2) / np.maximum(waga, 1e-6)).astype("f4"), waga[..., 0] > 0)
    duze = np.stack([np.asarray(Image.fromarray(male[..., i], "F").resize(m.shape[::-1], Image.BILINEAR)) for i in range(3)], 2)
    return np.where(m[..., None], rgb, duze).astype("f4")


def wygladz_kontur(a, format_, brzeg):
    """Alfa 0/255 z zapasem -> 4x: gladki kontur, w srodku (bez zapasu) tyle samo powierzchni co w oryginale."""
    b = (a >= 128).astype("f4")
    g = rozmyj(wieksze(b[..., None] * 255), 2)
    n = brzeg * SKALA
    prog = np.quantile(g[n:-n, n:-n], 1 - b[brzeg:-brzeg, brzeg:-brzeg].mean())
    return np.where(g >= prog, 255, 0).astype("f4") if format_ == "DXT1" else (128 + 3 * (g - prog)).clip(0, 255)


def bloki(x):
    h, w, c = x.shape
    return x.reshape(h // 4, 4, w // 4, 4, c).transpose(0, 2, 1, 3, 4).reshape(-1, 16, c)


def do565(c):
    q = np.rint(c.clip(0, 255) * (np.array([31, 63, 31], "f4") / 255)).astype("u4")
    return q[:, 0] << 11 | q[:, 1] << 5 | q[:, 2]


def z565(v):
    r, g, b = v >> 11, v >> 5 & 63, v & 31
    return np.stack([r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2], 1).astype("f4")


def koduj_kolor(b):
    """BC1 w trybie 4 kolorow: os glowna, potem jedna poprawka najmniejszych kwadratow."""
    sr = b.mean(1, keepdims=True)
    d = b - sr
    kow = np.einsum("nij,nik->njk", d, d)
    os_ = np.ones((len(b), 3), "f4")
    for _ in range(6):
        os_ = np.einsum("njk,nk->nj", kow, os_)
        os_ /= np.linalg.norm(os_, axis=1, keepdims=True) + 1e-9
    t = np.einsum("nij,nj->ni", d, os_)
    konce = [sr[:, 0] + os_ * t.max(1)[:, None], sr[:, 0] + os_ * t.min(1)[:, None]]
    najl = None
    for proba in range(2):
        c0, c1 = do565(konce[0]), do565(konce[1])
        c0, c1 = np.maximum(c0, c1), np.minimum(c0, c1)
        p0, p1 = z565(c0), z565(c1)
        pal = np.stack([p0, p1, (2 * p0 + p1) / 3, (p0 + 2 * p1) / 3], 1)
        blad = ((b[:, :, None] - pal[:, None]) ** 2).sum(3)
        idx = blad.argmin(2)
        idx[c0 == c1] = 0  # inaczej tryb 3 kolorow
        suma = np.take_along_axis(blad, idx[..., None], 2).sum((1, 2))
        if najl is None:
            najl = [c0, c1, idx, suma]
        else:
            lepsze = suma < najl[3]
            for i, nowe in enumerate((c0, c1, idx, suma)):
                najl[i][lepsze] = nowe[lepsze]
        w = np.array([1, 0, 2 / 3, 1 / 3], "f4")[idx]
        aa, bb, ab = (w * w).sum(1), ((1 - w) ** 2).sum(1), (w * (1 - w)).sum(1)
        wyz = aa * bb - ab * ab
        ok = wyz > 1e-3
        x, y = np.einsum("ni,nij->nj", w, b), np.einsum("ni,nij->nj", 1 - w, b)
        m = np.where(ok, wyz, 1)[:, None]
        konce = [np.where(ok[:, None], (x * bb[:, None] - y * ab[:, None]) / m, p0), np.where(ok[:, None], (y * aa[:, None] - x * ab[:, None]) / m, p1)]
    c0, c1, idx, _ = najl
    bity = (idx.astype("u4") << (2 * np.arange(16, dtype="u4"))).sum(1, dtype="u4")
    return np.stack([(c0 | c1 << 16).astype("<u4"), bity.astype("<u4")], 1)


def koduj_wyciety(b, dziura):
    """BC1 w trybie 3 kolorow (c0 <= c1): czwarty indeks to dziura."""
    w = (~dziura).astype("f4")[..., None]
    sr = (b * w).sum(1, keepdims=True) / np.maximum(w.sum(1, keepdims=True), 1)
    b = np.where(dziura[..., None], sr, b)
    d = b - sr
    kow = np.einsum("nij,nik->njk", d, d)
    os_ = np.ones((len(b), 3), "f4")
    for _ in range(6):
        os_ = np.einsum("njk,nk->nj", kow, os_)
        os_ /= np.linalg.norm(os_, axis=1, keepdims=True) + 1e-9
    t = np.einsum("nij,nj->ni", d, os_)
    x, y = do565(sr[:, 0] + os_ * t.max(1)[:, None]), do565(sr[:, 0] + os_ * t.min(1)[:, None])
    c0, c1 = np.minimum(x, y), np.maximum(x, y)
    p0, p1 = z565(c0), z565(c1)
    pal = np.stack([p0, p1, (p0 + p1) / 2], 1)
    idx = ((b[:, :, None] - pal[:, None]) ** 2).sum(3).argmin(2)
    idx[dziura] = 3
    bity = (idx.astype("u4") << (2 * np.arange(16, dtype="u4"))).sum(1, dtype="u4")
    return np.stack([(c0 | c1 << 16).astype("<u4"), bity.astype("<u4")], 1)


def koduj_alfe(a):
    a = np.rint(a.clip(0, 255))
    hi, lo = a.max(1), a.min(1)
    krok = np.where(hi > lo, hi - lo, 1)[:, None]
    n = np.rint((a - lo[:, None]) / krok * 7).astype("u8")  # 0 = lo, 7 = hi
    idx = np.where(n == 7, 0, np.where(n == 0, 1, 8 - n)).astype("u8")
    idx[hi == lo] = 0
    v = hi.astype("u8") | lo.astype("u8") << np.uint64(8)
    for i in range(16):
        v |= idx[:, i] << np.uint64(16 + 3 * i)
    return v.astype("<u8").view("<u4").reshape(-1, 2)


def naglowek(w, h, format_, bajty, poziomy):
    n = struct.pack("<4s7I44x2I4s5I5I", b"DDS ", 124, 0xA1007, h, w, bajty, 0, poziomy, 32, 4, format_.encode(), 0, 0, 0, 0, 0, 0x401008, 0, 0, 0, 0)
    assert len(n) == 128
    return n


def koduj(rgba, format_):
    """Bloki obrazu: [wiersz, kolumna, slowa 32-bitowe]."""
    h, w, _ = rgba.shape
    b = bloki(rgba.astype("f4"))
    czesci = []
    for i in range(0, len(b), 1 << 15):
        c = b[i:i + (1 << 15)]
        k = koduj_kolor(c[..., :3])
        dziura = c[..., 3] < 128
        dziurawe = dziura.any(1)
        if format_ == "DXT1" and dziurawe.any():
            k[dziurawe] = koduj_wyciety(c[dziurawe, :, :3], dziura[dziurawe])
        czesci.append(k if format_ == "DXT1" else np.hstack([koduj_alfe(c[..., 3]), k]))
    return np.vstack(czesci).reshape(h // 4, w // 4, -1)


def kafelek(zadanie):
    """Jeden kawalek: bloki poziomow 4x i 2x oraz pomiary."""
    k, plik_ai, format_, brzeg, wycieta, sila = zadanie
    o = zawin(k, ZAPAS).astype("f4")
    ai = np.asarray(Image.open(plik_ai).convert("RGB")).astype("f4")
    ai = sila * ai + (1 - sila) * wieksze(o[..., :3])
    n = SKALA * ZAPAS
    alfa = wygladz_kontur(o[..., 3], format_, ZAPAS) if wycieta else wieksze(o[..., 3:])
    x = np.dstack([popraw(o[..., :3], ai), alfa])[n:-n, n:-n].clip(0, 255)
    x = zawin(x, brzeg * SKALA)
    o = zawin(k, brzeg).astype("f4")
    poziomy = [koduj(x, format_), koduj(mniej(x, 2), format_)]
    dane = poziomy[0].tobytes()
    z = np.asarray(Image.open(io.BytesIO(naglowek(x.shape[1], x.shape[0], format_, len(dane), 1) + dane)).convert("RGBA")).astype("f4")
    pokrycie = (z[..., 3] >= 128).mean() - (o[..., 3] >= 128).mean() if wycieta else 0
    if wycieta:  # pod dziura koloru nie widac, a DXT1 ma tam czern
        z[..., :3] = np.where(z[..., 3:] >= 128, z[..., :3], x[..., :3])
    m = mniej(z, SKALA)
    y = lambda a: a[..., :3] @ JASNOSC
    return poziomy, [((z[..., :3] - x[..., :3]) ** 2).mean(), ((y(m) - y(o)) ** 2).mean(), pokrycie, *(m - o).mean((0, 1))[:3]]


def main():
    zrzut, wynik = sys.argv[1:3]
    hashe = sys.argv[3:] or ASFALT + CHODNIKI + SCIANY + ZIEMIA + PLOTY + DRZEWA + AUTA + [ATLAS]
    os.makedirs(wynik, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp, multiprocessing.Pool(max(1, os.cpu_count() // 2)) as pula:
        we, wy = os.path.join(tmp, "we"), os.path.join(tmp, "wy")
        os.makedirs(we), os.makedirs(wy)
        zrodla = {}
        for h in hashe:
            pliki = glob.glob(os.path.join(zrzut, h + "_*.dds"))
            if len(pliki) != 1:
                print("pomijam", h, "- brak w zrzucie")
                continue
            im = np.asarray(Image.open(pliki[0]).convert("RGBA"))
            format_ = pliki[0][-8:-4]
            wycieta = h != ATLAS and czy_wycieta(im, format_)
            if wycieta:
                im = np.dstack([zalej(im[..., :3].astype("f4"), im[..., 3] >= 128).clip(0, 255), im[..., 3]]).round().astype("u1")
            kaf = im.reshape(32, 128, 32, 128, 4).transpose(0, 2, 1, 3, 4).reshape(1024, 128, 128, 4)[:, 8:120, 8:120] if h == ATLAS else im[None]
            zrodla[h] = (os.path.basename(pliki[0]), format_, kaf, im.shape, wycieta)
            for i, k in enumerate(kaf):
                Image.fromarray(zawin(k[..., :3], ZAPAS)).save(os.path.join(we, f"{h}_{i:04}.png"), compress_level=1)
        subprocess.run([os.path.join(ESRGAN, "realesrgan-ncnn-vulkan.exe"), "-i", we, "-o", wy, "-n", "realesrgan-x4plus", "-s", "4",
                        "-m", os.path.join(ESRGAN, "models"), "-g", "0", "-j", "4:2:4"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for h, (nazwa, format_, kaf, (wys, szer, _), wycieta) in zrodla.items():
            slowa = 2 if format_ == "DXT1" else 4
            poziomy = [np.empty((wys * s // 4, szer * s // 4, slowa), "<u4") for s in (4, 2)]
            miary = []
            zadania = [(k, os.path.join(wy, f"{h}_{i:04}.png"), format_, 8 if h == ATLAS else 0, wycieta, 0.5 if h in SLABIEJ else 1) for i, k in enumerate(kaf)]
            for i, (czesci, miara) in enumerate(pula.imap(kafelek, zadania, 4 if h == ATLAS else 1)):
                miary.append(miara)
                for cel, c in zip(poziomy, czesci):
                    y, x = (i // 32 * c.shape[0], i % 32 * c.shape[1]) if h == ATLAS else (0, 0)
                    cel[y:y + c.shape[0], x:x + c.shape[1]] = c
            cel = os.path.join(wynik, nazwa)
            with open(cel + ".tmp", "wb") as f:
                f.write(naglowek(szer * 4, wys * 4, format_, poziomy[0].nbytes, 2))
                for p in poziomy:
                    p.tofile(f)
            os.replace(cel + ".tmp", cel)
            m = np.array(miary)
            db = lambda v: 10 * np.log10(255 ** 2 / max(1e-9, v))
            print(f"{nazwa} -> {szer * 4}x{wys * 4}  kompresja {db(m[:, 0].mean()):.1f} dB, jasnosc po pomniejszeniu {db(m[:, 1].mean()):.1f} dB, "
                  f"najwieksza zmiana sredniej kafelka {np.abs(m[:, 3:]).max():.2f}"
                  + (f", wyciecie: powierzchnia {100 * m[:, 2].mean():+.2f}%" if wycieta else ""), flush=True)


if __name__ == "__main__":
    main()
