"""Mapa wysokosci atlasu fasad dla [Windows] Relief: gzymsy, ramy okien, deski, cegly i fugi.

python -I mod/tools/wypuklosci.py <zrzut atlasu 67A8DA72_4096x4096_DXT5.dds> <wynik, np. dsf_enhanced/facade_height.dds>

Gra nie ma map wysokosci, wiec wysokosc jest zgadywana z rysunku kafelka (112 px, zawija sie), w metrach nad sciana:
  gzyms   jasny brzeg u gory i ciemny pod spodem (swiatlo pada z gory): calka jasnosci w pionie
  rama    co przy szybie albo miedzy szybami ma inny kolor niz sciana: wystaje
  prazek  pasy blachy i tralki: jasne wyzej, ciemne nizej
  fuga    waska ciemna linia: wglebiona
Wynik: A8L8 z mipami, L = glebokosc pod najwyzszym punktem (0..1 = SKALA metrow), A = maska szkla z alfy atlasu.
Zawiera dane z gry: plik zostaje w folderze gry, nie w repo.
"""
import struct
import sys

import numpy as np
from PIL import Image

N, BRZEG = 112, 8
GORA, DOL = 0.10, 0.03          # najwyzej nad sciana i najglebiej pod nia, w metrach
SKALA = GORA + DOL              # to samo w src/window_parallax.h (RELIEF_RANGE)
fy = np.fft.fftfreq(N)[:, None] * 2 * np.pi
fx = np.fft.fftfreq(N)[None, :] * 2 * np.pi


def filtr(x, h):
    return np.fft.ifft2(np.fft.fft2(x) * h).real


def gauss(x, sy, sx=None):
    return filtr(x, np.exp(-0.5 * ((fy * sy) ** 2 + (fx * (sy if sx is None else sx)) ** 2)))


def okno(x, r, f):
    """min lub max po kwadracie (2r+1), z zawijaniem"""
    for os_ in (1, 2):
        x = f([np.roll(x, i, os_) for i in range(-r, r + 1)], axis=0)
    return x


def linia(x, n):
    """zostaje tylko to, co ciagnie sie przez n pikseli w poziomie albo w pionie"""
    w = []
    for os_ in (1, 2):
        y = np.min([np.roll(x, i, os_) for i in range(n)], axis=0)
        w.append(np.max([np.roll(y, -i, os_) for i in range(n)], axis=0))
    return np.maximum(*w)


def gladko(x, a, b):
    t = ((x - a) / (b - a)).clip(0, 1)
    return t * t * (3 - 2 * t)


def wysokosc(rgba):
    """[n, 112, 112, 4] 0..255 -> wysokosc w metrach i maska szkla 0..1"""
    c = rgba[..., :3].astype("f4") / 255
    szklo = (rgba[..., 3].astype("f4") / 255 * 5 - 2.75).clip(0, 1)     # jak GLASS w shaderze
    szklo = np.where(okno(okno(szklo, 1, np.min), 1, np.max) > 0.2, szklo, 0)   # bez pojedynczych pikseli
    lum = np.log2(c @ np.array([0.3, 0.59, 0.11], "f4") + 0.03)
    lum = np.where(szklo > 0.5, np.median(lum, axis=(1, 2))[:, None, None], lum)  # rysunek w szybie to nie sciana
    waga = 1 - szklo

    # sciana = najczestszy kolor poza szyba
    lab = np.stack([lum, c[..., 0] - c[..., 1], c[..., 1] - c[..., 2]], 3)
    sciana = np.stack([np.stack([np.median(lab[i][..., k][waga[i] > 0.5]) if (waga[i] > 0.5).sum() > 50 else 0 for k in range(3)]) for i in range(len(c))])
    roznica = np.sqrt((((lab - sciana[:, None, None]) * np.array([1, 7, 7], "f4")) ** 2).sum(3))

    # fuga: ciemniejsza niz domkniecie w promieniu 2 px; szum tynku ponizej progu
    szum = np.median(np.abs(lum - gauss(lum, 1.5)), axis=(1, 2))[:, None, None]
    fuga = okno(okno(lum, 2, np.max), 2, np.min) - lum
    fuga = linia(gladko(fuga, 0.08 + 1.5 * szum, 0.40 + 1.5 * szum) * waga, 9)

    blisko = okno((szklo > 0.5).astype("f4"), 5, np.max) * waga
    rama = blisko * gladko(gauss(roznica, 0.7), 0.25, 0.7)
    miedzy = okno(okno((szklo > 0.5).astype("f4"), 4, np.max), 4, np.min) * waga   # szprosy
    rama = np.maximum(rama, miedzy)

    # gzyms: dh/dy = jasnosc wzgledem otoczenia, wygladzona w poziomie; skala do ok. 20 px
    bez = lum + (np.median(lum, axis=(1, 2))[:, None, None] - lum) * rama      # rama ma swoja wysokosc
    pas = gauss(bez - gauss(bez, 9), 0.7, 5)
    k = 1 / 7
    gzyms = filtr(pas, -1j * fy / (fy ** 2 + k ** 2))      # calka z zanikaniem, ku dolowi obrazu
    gzyms = (gzyms - np.median(gzyms, axis=(1, 2))[:, None, None]) * waga
    gzyms = np.sign(gzyms) * gladko(np.abs(gzyms), 0.10, 1.1)

    prazek = gauss(lum, 0.6) - gauss(lum, 4)
    prazek = np.sign(prazek) * gladko(np.abs(prazek), 0.08 + 2 * szum, 0.6 + 2 * szum) * waga

    h = 0.05 * rama + 0.07 * gzyms.clip(0, 1) - 0.015 * (-gzyms).clip(0, 1) + 0.022 * prazek - 0.028 * fuga
    h = np.where(szklo > 0.5, 0, h)
    return gauss(h.clip(-DOL, GORA), 0.7).clip(-DOL, GORA), gauss(szklo, 0.5).clip(0, 1)   # bez zabkow na krawedziach


def main():
    im = np.asarray(Image.open(sys.argv[1]).convert("RGBA"))
    assert im.shape == (4096, 4096, 4), im.shape
    kaf = im.reshape(32, 128, 32, 128, 4).transpose(0, 2, 1, 3, 4).reshape(1024, 128, 128, 4)[:, BRZEG:-BRZEG, BRZEG:-BRZEG]
    wynik = np.empty((1024, 128, 128, 2), "f4")
    for i in range(0, 1024, 64):
        h, szklo = wysokosc(kaf[i:i + 64])
        x = np.stack([(GORA - h) / SKALA, szklo], 3)
        wynik[i:i + 64] = np.pad(x, ((0, 0), (BRZEG, BRZEG), (BRZEG, BRZEG), (0, 0)), "wrap")
    a = wynik.reshape(32, 32, 128, 128, 2).transpose(0, 2, 1, 3, 4).reshape(4096, 4096, 2)
    poziomy = []
    while True:
        poziomy.append(np.rint(a * 255).astype("u1"))
        if a.shape[0] <= 32:
            break           # mniejszych mipow kafelek nie ma
        a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 2).mean((1, 3))
    with open(sys.argv[2], "wb") as f:
        f.write(struct.pack("<4s7I44x2I4s5I5I", b"DDS ", 124, 0x2100F, 4096, 4096, 8192, 0, len(poziomy), 32, 0x20001, b"\0" * 4, 16, 0xFF, 0, 0, 0xFF00,
                            0x401008, 0, 0, 0, 0))
        for p in poziomy:
            f.write(p.tobytes())
    print(f"{sys.argv[2]}: {len(poziomy)} mipow, srednia wysokosc {GORA - SKALA * wynik[..., 0].mean():.4f} m")


if __name__ == "__main__":
    main()
