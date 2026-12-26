"""Powiększa 4x tekstury miasta i aut dla silnika. Wynik trafia do folderu hd/ obok tego pliku (poza repo), pliki gry zostają bez zmian.

    python hd.py                      wszystkie, których jeszcze nie ma w hd/; przerwane można wznowić tą samą komendą
    python hd.py 2698ee34af521200     tylko podane numery, także te już zrobione
    python hd.py --do FOLDER ...      zapis gdzie indziej (do prób)
    python hd.py --ile 10             tylko tyle następnych, potem koniec

Pracuje łagodnie: jeden obraz naraz, małe kawałki, po każdej porcji przerwa tak długa jak praca. Pełną mocą (dwa obrazy naraz, bez przerw) 2026-12-26 wywalało
użytkownikowi sterownik karty. Gdy Real-ESRGAN zwróci błąd albo zepsuty obraz, skrypt od razu kończy. Najpierw miasto, potem auta.

Potrzebuje zbudowanego silnika (`check tekstury` wyjmuje tekstury z gry) i Real-ESRGAN w %USERPROFILE%/realesrgan. Nie puszczać razem z grą ani testami.

Sposób jest z moda (mod/tools/tekstury-hd.py): ostrość daje AI, a jasność i barwę oryginał, czyli po pomniejszeniu ma wyjść to samo co w grze.
Barwa jest poprawiana tylko w plamach większych niż kilka pikseli, bo drobne to ślad kompresji. Alfa bez AI; gdy jest wycięciem (liście, płoty),
dostaje gładki kontur o tej samej powierzchni, a kolor jest dociągnięty pod dziury. Maski, czyli obrazy, w których każdy kanał znaczy co innego, idą przez AI kanał po kanale.
Plik to DDS z poziomami 4x i 2x, a dalej są poziomy z gry co do bajtu, więc z daleka obraz się nie zmienia.
"""
import io, os, shutil, struct, subprocess, sys, tempfile, time
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ESRGAN = Path.home() / "realesrgan/ncnn"
TRAWY = {"2698ee34af521200", "2722d90f8a521200", "254a950896451200"}  # AI robi na nich kratkę: drobne szczegóły z samej tekstury, w mniejszej skali
SLABIEJ = {"257ec285bc0f1200", "28b4c65a724c1200", "28b4dbc8744c1200", "28b4dbf9764c1200", "28b4c4c4704c1200"}  # samo AI dorysowuje plamki na kracie: połowa siły
ZAPAS, SKALA, NAJMNIEJ = 24, 4, 16
PORCJA, PRZERWA, PROCESY = 1_200_000, 1.0, 3  # pikseli wejścia na jedno uruchomienie AI; ile trwa przerwa względem pracy; procesy kompresji
JASNOSC = np.array([0.299, 0.587, 0.114], "f4")


def mniej(x, n):
    h, w, c = x.shape
    return x.reshape(h // n, n, w // n, n, c).mean((1, 3))


def wieksze(x):
    h, w, c = x.shape
    return np.stack([np.asarray(Image.fromarray(x[..., i], "F").resize((w * SKALA, h * SKALA), Image.BICUBIC)) for i in range(c)], 2)


def rozmyj(x, sigma=5, brzeg="edge"):
    r = 3 * sigma
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2).astype("f4"); k /= k.sum()
    for o in (0, 1):
        p = np.pad(x, [(r, r) if i == o else (0, 0) for i in range(3)], brzeg)
        x = sum(k[i] * p.take(range(i, i + x.shape[o]), o) for i in range(2 * r + 1))
    return x


def zawin(x, n):
    return np.pad(x, ((n, n), (n, n), (0, 0)), "wrap")


def popraw(oryginal, ai, maska):
    """Wynik AI zmieniony tak, żeby po pomniejszeniu miał jasność i barwę oryginału; w masce każdy kanał osobno"""
    for _ in range(2):
        r = oryginal - mniej(ai, SKALA)
        if not maska:
            y = (r @ JASNOSC)[..., None]; r = y + rozmyj(r - y)
        ai = ai + wieksze(r)
    return ai


def ogranicz(oryginal, ai, maska):
    """AI potrafi zrobić siatkę z drobnej cegły, asfaltu i betonu. Tam, gdzie jej dodatek jest ostrzejszy od najdrobniejszych szczegółów gry, słabnie, tym mocniej, im bardziej przesadziła"""
    dodatek = ai - wieksze(mniej(ai, SKALA)); moc = lambda x, sigma: np.sqrt(np.maximum(rozmyj((x if maska else (x @ JASNOSC)[..., None]) ** 2, sigma), 0))
    return ai - dodatek * (1 - np.minimum(1, wieksze(moc(oryginal - rozmyj(oryginal, 1), 3)).clip(0) / (moc(dodatek, 3 * SKALA) + 1e-3)) ** 1.5)


def z_siebie(o):
    """Trawa: drobne szczegóły to jej własne, 4 razy mniejsze, w dwóch przesuniętych warstwach, żeby nie było widać powtórzeń"""
    h, w, _ = o.shape; los = np.random.default_rng(1)
    d = o - rozmyj(o, 1, "wrap"); a, b = np.tile(d, (SKALA, SKALA, 1)), np.tile(np.roll(d[::-1, ::-1], (h // 3, w // 5), (0, 1)), (SKALA, SKALA, 1))
    m = np.asarray(Image.fromarray(np.pad(los.random((16, 16), "f4"), 1, "wrap"), "F").resize((w * SKALA * 18 // 16, h * SKALA * 18 // 16), Image.BICUBIC))
    y, x = h * SKALA // 16, w * SKALA // 16; m = ((m[y:-y, x:-x] - 0.5) * 2 + 0.5).clip(0, 1)[..., None]
    return wieksze(zawin(o, 4))[16:-16, 16:-16] + 0.8 * (a * np.sqrt(m) + b * np.sqrt(1 - m))


def czy_wycieta(a, format_):
    """Alfa to wycięcie, a nie połysk: prawie same 0 i 255"""
    if format_ == "DXT1": return bool(a.min() < 255)
    return bool(((a > 20) & (a < 235)).mean() < 0.06 and (a <= 20).mean() > 0.05 and (a >= 235).mean() > 0.05)


def zalej(rgb, m):
    """Pod dziurami (m == False) kolor z najbliższego otoczenia. Boki są potęgami dwójki"""
    if m.all(): return rgb
    if min(m.shape) == 1: return np.where(m[..., None], rgb, rgb[m].mean(0) if m.any() else 128).astype("f4")
    waga = mniej(m[..., None].astype("f4"), 2)
    male = zalej((mniej(rgb * m[..., None], 2) / np.maximum(waga, 1e-6)).astype("f4"), waga[..., 0] > 0)
    duze = np.stack([np.asarray(Image.fromarray(male[..., i], "F").resize(m.shape[::-1], Image.BILINEAR)) for i in range(3)], 2)
    return np.where(m[..., None], rgb, duze).astype("f4")


def kontur(a, format_, n):
    """Alfa 0/255 z zapasem n → 4x: gładki kontur, w środku tyle samo powierzchni co w oryginale"""
    b = (a >= 128).astype("f4"); g = rozmyj(wieksze(b[..., None] * 255), 2); k = n * SKALA
    prog = np.quantile(g[k:-k, k:-k], 1 - b[n:-n, n:-n].mean())
    return np.where(g >= prog, 255, 0).astype("f4") if format_ == "DXT1" else (128 + 3 * (g - prog)).clip(0, 255)


# --- kompresja DXT1 i DXT5

def do565(c):
    q = np.rint(c.clip(0, 255) * (np.array([31, 63, 31], "f4") / 255)).astype("u4")
    return q[:, 0] << 11 | q[:, 1] << 5 | q[:, 2]


def z565(v):
    r, g, b = v >> 11, v >> 5 & 63, v & 31
    return np.stack([r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2], 1).astype("f4")


def os_glowna(d):
    kow = np.einsum("nij,nik->njk", d, d); o = np.ones((len(d), 3), "f4")
    for _ in range(6):
        o = np.einsum("njk,nk->nj", kow, o); o /= np.linalg.norm(o, axis=1, keepdims=True) + 1e-9
    return o, np.einsum("nij,nj->ni", d, o)


def zloz(c0, c1, idx):
    bity = (idx.astype("u4") << (2 * np.arange(16, dtype="u4"))).sum(1, dtype="u4")
    return np.stack([(c0 | c1 << 16).astype("<u4"), bity.astype("<u4")], 1)


def koduj_kolor(b):
    """Tryb 4 kolorów: oś główna, potem jedna poprawka najmniejszych kwadratów"""
    sr = b.mean(1, keepdims=True); o, t = os_glowna(b - sr); konce = [sr[:, 0] + o * t.max(1)[:, None], sr[:, 0] + o * t.min(1)[:, None]]; najl = None
    for _ in range(2):
        c0, c1 = do565(konce[0]), do565(konce[1]); c0, c1 = np.maximum(c0, c1), np.minimum(c0, c1); p0, p1 = z565(c0), z565(c1)
        blad = ((b[:, :, None] - np.stack([p0, p1, (2 * p0 + p1) / 3, (p0 + 2 * p1) / 3], 1)[:, None]) ** 2).sum(3)
        idx = blad.argmin(2); idx[c0 == c1] = 0  # inaczej tryb 3 kolorów
        suma = np.take_along_axis(blad, idx[..., None], 2).sum((1, 2))
        if najl is None: najl = [c0, c1, idx, suma]
        else:
            lepsze = suma < najl[3]
            for i, nowe in enumerate((c0, c1, idx, suma)): najl[i][lepsze] = nowe[lepsze]
        w = np.array([1, 0, 2 / 3, 1 / 3], "f4")[idx]; aa, bb, ab = (w * w).sum(1), ((1 - w) ** 2).sum(1), (w * (1 - w)).sum(1); wyz = aa * bb - ab * ab
        ok = wyz > 1e-3; x, y = np.einsum("ni,nij->nj", w, b), np.einsum("ni,nij->nj", 1 - w, b); m = np.where(ok, wyz, 1)[:, None]
        konce = [np.where(ok[:, None], (x * bb[:, None] - y * ab[:, None]) / m, p0), np.where(ok[:, None], (y * aa[:, None] - x * ab[:, None]) / m, p1)]
    return zloz(*najl[:3])


def koduj_wyciety(b, dziura):
    """Tryb 3 kolorów (c0 <= c1): czwarty indeks to dziura"""
    w = (~dziura).astype("f4")[..., None]; sr = (b * w).sum(1, keepdims=True) / np.maximum(w.sum(1, keepdims=True), 1); b = np.where(dziura[..., None], sr, b)
    o, t = os_glowna(b - sr); x, y = do565(sr[:, 0] + o * t.max(1)[:, None]), do565(sr[:, 0] + o * t.min(1)[:, None]); c0, c1 = np.minimum(x, y), np.maximum(x, y); p0, p1 = z565(c0), z565(c1)
    idx = ((b[:, :, None] - np.stack([p0, p1, (p0 + p1) / 2], 1)[:, None]) ** 2).sum(3).argmin(2); idx[dziura] = 3
    return zloz(c0, c1, idx)


def koduj_alfe(a):
    a = np.rint(a.clip(0, 255)); hi, lo = a.max(1), a.min(1); n = np.rint((a - lo[:, None]) / np.where(hi > lo, hi - lo, 1)[:, None] * 7).astype("u8")  # 0 = lo, 7 = hi
    idx = np.where(n == 7, 0, np.where(n == 0, 1, 8 - n)).astype("u8"); idx[hi == lo] = 0; v = hi.astype("u8") | lo.astype("u8") << np.uint64(8)
    for i in range(16): v |= idx[:, i] << np.uint64(16 + 3 * i)
    return v.astype("<u8").view("<u4").reshape(-1, 2)


def koduj(rgba, format_):
    """Bloki obrazu: [wiersz, kolumna, słowa 32-bitowe]"""
    h, w, _ = rgba.shape; b = rgba.astype("f4").reshape(h // 4, 4, w // 4, 4, 4).transpose(0, 2, 1, 3, 4).reshape(-1, 16, 4); czesci = []
    for i in range(0, len(b), 1 << 15):
        c = b[i:i + (1 << 15)]; k = koduj_kolor(c[..., :3]); dziura = c[..., 3] < 128; d = dziura.any(1)
        if format_ == "DXT1" and d.any(): k[d] = koduj_wyciety(c[d, :, :3], dziura[d])
        czesci.append(k if format_ == "DXT1" else np.hstack([koduj_alfe(c[..., 3]), k]))
    return np.vstack(czesci).reshape(h // 4, w // 4, -1)


def naglowek(w, h, format_, bajty, poziomy):
    return struct.pack("<4s7I44x2I4s5I5I", b"DDS ", 124, 0xA1007, h, w, bajty, 0, poziomy, 32, 4, format_.encode(), 0, 0, 0, 0, 0, 0x401008, 0, 0, 0, 0)


# --- jedna tekstura

class Tekstura:
    """rola: obraz, maska (kanały osobno), trawa (bez AI) albo atlas (kafelki 128, środek 112 zawija się)"""
    def __init__(self, plik, rola):
        self.uid, self.rola, self.dane = plik.stem, rola, plik.read_bytes(); self.format = self.dane[84:88].decode()
        self.w, self.h, self.poziomy = (struct.unpack_from("<I", self.dane, o)[0] for o in (16, 12, 28)); im = np.asarray(Image.open(plik).convert("RGBA"))
        self.wycieta = rola in ("obraz", "trawa") and czy_wycieta(im[..., 3], self.format); self.sila = 0.5 if self.uid in SLABIEJ else 1.0
        if self.wycieta: im = np.dstack([zalej(im[..., :3].astype("f4"), im[..., 3] >= 128).clip(0, 255), im[..., 3]]).round().astype("u1")
        self.kafelki = im.reshape(32, 128, 32, 128, 4).transpose(0, 2, 1, 3, 4).reshape(1024, 128, 128, 4)[:, 8:120, 8:120] if rola == "atlas" else im[None]

    def dla_ai(self, folder):
        for i, k in enumerate(self.kafelki if self.rola != "trawa" else []):
            z = zawin(k[..., :3], ZAPAS)
            for n, x in ([(f"{self.uid}_{i:04}", z)] if self.rola != "maska" else [(f"{self.uid}_{i:04}{'rgb'[c]}", z[..., c]) for c in range(3)]): Image.fromarray(x).save(folder / f"{n}.png", compress_level=1)

    def kafelek(self, i, folder):
        """Bloki poziomów 4x i 2x oraz pomiary jednego kawałka"""
        k = self.kafelki[i]; o = zawin(k, ZAPAS).astype("f4"); n = SKALA * ZAPAS; brzeg = 8 if self.rola == "atlas" else 0
        if self.rola == "trawa": ai = zawin(z_siebie(k[..., :3].astype("f4")), n)
        elif self.rola == "maska": ai = np.dstack([np.asarray(Image.open(folder / f"{self.uid}_{i:04}{c}.png").convert("L")) for c in "rgb"]).astype("f4")
        else: ai = np.asarray(Image.open(folder / f"{self.uid}_{i:04}.png").convert("RGB")).astype("f4")
        if self.rola != "trawa": ai = ogranicz(o[..., :3], ai, self.rola == "maska")
        ai = self.sila * ai + (1 - self.sila) * wieksze(o[..., :3]); alfa = kontur(o[..., 3], self.format, ZAPAS) if self.wycieta else wieksze(o[..., 3:])
        x = zawin(np.dstack([popraw(o[..., :3], ai, self.rola == "maska"), alfa])[n:-n, n:-n].clip(0, 255), brzeg * SKALA)
        o = zawin(k, brzeg).astype("f4"); bloki = [koduj(x, self.format), koduj(mniej(x, 2), self.format)]
        z = rozkoduj(bloki[0], self.format)
        if self.wycieta: z[..., :3] = np.where(z[..., 3:] >= 128, z[..., :3], x[..., :3])  # pod dziurą koloru nie widać, a DXT1 ma tam czerń
        m = mniej(z, SKALA); y = lambda a: a[..., :3] @ JASNOSC
        return bloki, [((z[..., :3] - x[..., :3]) ** 2).mean(), ((y(m) - y(o)) ** 2).mean(), (z[..., 3] >= 128).mean() - (o[..., 3] >= 128).mean() if self.wycieta else 0, *(m - o).mean((0, 1))]

    def zapisz(self, bloki, cel):
        reszta, n = self.dane[128:], max(self.poziomy, 1)
        if n == 1:  # w grze bez mniejszych wersji: robi je tu, inaczej z daleka by migotała
            m = mniej(np.asarray(Image.open(io.BytesIO(self.dane)).convert("RGBA")).astype("f4"), 1)
            while min(m.shape[:2]) >= 8: m = mniej(m, 2); reszta += koduj(m, self.format).tobytes(); n += 1
        with open(cel / f"{self.uid}.tmp", "wb") as f:
            f.write(naglowek(self.w * SKALA, self.h * SKALA, self.format, bloki[0].nbytes, n + 2))
            for b in bloki: f.write(b.tobytes())
            f.write(reszta)
        os.replace(cel / f"{self.uid}.tmp", cel / f"{self.uid}.dds")

    def opis(self, miary):
        m = np.array(miary); db = lambda v: 10 * np.log10(255 ** 2 / max(1e-9, v)); gdzie = np.abs(m[:, 3:]).max(0)
        return f"{self.uid} {self.rola:6} {self.w * SKALA}x{self.h * SKALA} {self.format}  kompresja {db(m[:, 0].mean()):.1f} dB, jasność po pomniejszeniu {db(m[:, 1].mean()):.1f} dB, zmiana średniej: kolor {gdzie[:3].max():.2f}, alfa {gdzie[3]:.2f}" + (f", wycięcie: powierzchnia {100 * m[:, 2].mean():+.2f}%" if self.wycieta else "")


def rozkoduj(bloki, format_):
    h, w = bloki.shape[0] * 4, bloki.shape[1] * 4
    return np.asarray(Image.open(io.BytesIO(naglowek(w, h, format_, bloki.nbytes, 1) + bloki.tobytes())).convert("RGBA")).astype("f4")


_t = {}


def praca(z):
    """W osobnym procesie: cała tekstura (i = None, zapisuje ją od razu) albo jeden kafelek atlasu"""
    plik, rola, i, folder, cel = z
    if plik not in _t: _t.clear(); _t[plik] = Tekstura(plik, rola)
    t = _t[plik]; bloki, miara = t.kafelek(i or 0, folder)
    if i is not None: return i, bloki, miara
    t.zapisz(bloki, cel)
    for p in folder.glob(f"{t.uid}_*.png"): p.unlink()
    return t.opis([miara])


def ocen(a, b):
    """Czy b to powiększone a: "dobre", "puste" albo "inne". Inna jasność nie szkodzi, popraw() bierze ją z gry"""
    a, b = (np.asarray(x.convert("RGB").resize((16, 16), Image.BOX), "f4") for x in (a, b)); x, y = a - a.mean((0, 1)), b - b.mean((0, 1))
    if a.std() > 2 and b.std() < .2 * a.std(): return "puste"
    return "dobre" if np.abs(a - b).mean() <= 12 or (x * y).sum() > .7 * np.sqrt((x * x).sum() * (y * y).sum() + 1e-9) else "inne"


def esrgan(we, wy):
    r = subprocess.run([str(ESRGAN / "realesrgan-ncnn-vulkan.exe"), "-i", str(we), "-o", str(wy), "-n", "realesrgan-x4plus", "-s", "4", "-m", str(ESRGAN / "models"), "-g", "0", "-j", "1:1:1", "-t", "100"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True, errors="replace", creationflags=subprocess.IDLE_PRIORITY_CLASS)
    if r.returncode or "failed" in r.stderr: sys.exit(f"Real-ESRGAN przerwał pracę ({r.returncode}): {r.stderr[-300:]}\nNie uruchamiać ponownie, zanim nie wiadomo dlaczego.")


def ai(we, wy):
    """Porcjami z przerwami. Po awarii sterownika program potrafi oddać czarne obrazy bez błędu, dlatego każdy jest porównany z wejściem. Obraz "inny" liczy drugi raz:
    identyczny wynik to dziwny pomysł AI (osłabi go ogranicz()), a nie awaria"""
    pliki = sorted(we.glob("*.png")); porcja, drugi = we / "porcja", wy / "drugi"; porcja.mkdir(); drugi.mkdir()
    while pliki:
        teraz, px = [], 0
        while pliki and (not teraz or px < PORCJA): p = pliki.pop(0); w, h = Image.open(p).size; px += w * h; teraz.append(p.replace(porcja / p.name))
        t = time.time(); esrgan(porcja, wy); oceny = {p: ocen(Image.open(p), Image.open(wy / p.name)) for p in teraz}; inne = [p for p in teraz if oceny[p] == "inne"]
        for p in teraz:
            if oceny[p] != "inne": p.unlink()
        if inne: esrgan(porcja, drugi)
        zle = [p.name for p in teraz if oceny[p] == "puste"] + [p.name for p in inne if np.abs(np.asarray(Image.open(wy / p.name), "f4") - np.asarray(Image.open(drugi / p.name), "f4")).mean() > 1]
        if zle: sys.exit(f"{zle[:5]}: obraz z Real-ESRGAN pusty albo za każdym razem inny. Możliwa awaria sterownika karty; nie uruchamiać ponownie, zanim nie wiadomo dlaczego.")
        for p in inne: print(f"  {p.stem}: AI odbiega od oryginału, powtórka identyczna"); p.unlink()
        time.sleep((time.time() - t) * PRZERWA)
    shutil.rmtree(drugi)


def main():
    sys.stdout.reconfigure(encoding="utf-8"); a = sys.argv[1:]; cel = HERE / "hd"
    if "--do" in a: i = a.index("--do"); cel = Path(a[i + 1]); del a[i:i + 2]
    ile = None
    if "--ile" in a: i = a.index("--ile"); ile = int(a[i + 1]); del a[i:i + 2]
    cel.mkdir(parents=True, exist_ok=True); start = time.time()
    with tempfile.TemporaryDirectory(prefix="dsf-hd-") as tmp:
        tmp = Path(tmp); zrodla = tmp / "gra"; r = subprocess.run([str(HERE / "target/release/check.exe"), "tekstury", str(zrodla)], capture_output=True, text=True, encoding="utf-8")
        if r.returncode: sys.exit(r.stdout + r.stderr)
        zadania, male = [], 0
        for l in (zrodla / "spis.tsv").read_text(encoding="utf-8").splitlines():
            uid, skad, uzycie, _, _ = l.split("\t"); plik = zrodla / f"{uid}.dds"; w, h = (struct.unpack_from("<I", plik.read_bytes()[:128], o)[0] for o in (16, 12))
            if min(w, h) < NAJMNIEJ: male += 1; continue
            if uid not in a if a else (cel / f"{uid}.dds").exists(): continue
            rola = "atlas" if w == 4096 else "trawa" if uid in TRAWY else "maska" if uzycie in ("2", "kanały") else "obraz"; zadania.append((skad != "miasto", rola == "atlas", w * h, plik, rola))
        zadania = [z[3:] for z in sorted(zadania)][:ile]; print(f"do zrobienia {len(zadania)}; pominięte jednobarwne: {male}", flush=True); zrobione = 0
        with Pool(PROCESY) as pula:
            czeka = []
            for g, (plik, rola) in enumerate(zadania):
                we, wy = tmp / f"we{g}", tmp / f"wy{g}"; we.mkdir(); wy.mkdir(); Tekstura(plik, rola).dla_ai(we); ai(we, wy); shutil.rmtree(we)
                if rola != "atlas": czeka.append(pula.apply_async(praca, ((plik, rola, None, wy, cel),)))
                else:
                    t = Tekstura(plik, rola); bloki, miary = [np.empty((4096 * s // 4, 4096 * s // 4, 4), "<u4") for s in (4, 2)], []
                    for i, czesci, miara in pula.imap_unordered(praca, [(plik, rola, i, wy, cel) for i in range(1024)], 8):
                        miary.append(miara)
                        for b, c in zip(bloki, czesci): y, x = i // 32 * c.shape[0], i % 32 * c.shape[1]; b[y:y + c.shape[0], x:x + c.shape[1]] = c
                    t.zapisz(bloki, cel); print(t.opis(miary), flush=True); zrobione += 1
                while czeka and (czeka[0].ready() or len(czeka) > PROCESY or g + 1 == len(zadania)): print(czeka.pop(0).get(), flush=True); zrobione += 1
        print(f"gotowe {zrobione} z {len(zadania)}, {time.time() - start:.0f} s, w folderze {sum(p.stat().st_size for p in cel.glob('*.dds')) / 1e6:.0f} MB")


if __name__ == "__main__":
    main()
