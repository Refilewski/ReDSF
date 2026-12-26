"""Obraz z konsoli w działającej grze: ostatni krok obrazu z moda „PostProcess Enable” podstawiany przez most tylko na czas zdjęcia. Czyta pliki z folderu gry, niczego w nim nie zmienia."""
import os, struct

GRA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "Driver San Francisco")
MOD = os.path.join(GRA, "PostProcess_Enable_v1.5", "media", "SfxMisc.fchunk")
SKRYPT = """local n = DSF.nastroj()
local function daj(t, k, g) if type(t) ~= 'table' or g > 6 then return end if t[k] ~= nil then return t[k] end for _, v in pairs(t) do local r = daj(v, k, g + 1) if r ~= nil then return r end end end
local o = '' for _, k in ipairs{'ppeFilmGrain', 'ppeFilmGrainThreshold', 'ppeEdgeVignette', 'ppeEdgeVignetteBorder', 'idColourGrading'} do o = o .. tostring(daj(DSF.nastroje[n], k, 0)) .. ' ' end return o"""

ZIARNO = (.371, .613)                                        # gdzie zaczyna się ziarno (gra losuje co klatkę); w obu programach to samo miejsce

def programy(b, vs=False):
    """Wszystkie programy ps_3_0 (albo vs_3_0) z pliku, w kolejności."""
    out, o = [], 0
    while (o := b.find(b"\x00\x03\xfe\xff" if vs else b"\x00\x03\xff\xff", o)) >= 0:
        p = o + 4
        while p + 4 <= len(b):
            t = struct.unpack_from("<I", b, p)[0]
            if t == 0xFFFF: out.append(b[o:p + 4]); break
            if t & 0xFFFF == 0xFFFE: n = t >> 16 & 0x7FFF
            elif t & 0x80000000: break
            else: n = t >> 24 & 15
            p += 4 + 4 * n
        o += 4
    return out
def suma(b):
    h = 2166136261
    for c in b: h = (h ^ c) * 16777619 & 0xFFFFFFFF
    return h
def zlecenie(lua):
    """Treść dla mostu (rodzaj 9): liczby z obecnego nastroju, tabela barw i ziarno z pliku gry, program z moda."""
    if not os.path.exists(MOD): raise ValueError("Obraz z konsoli wymaga moda PostProcess_Enable_v1.5 w folderze gry.")
    with open(os.path.join(GRA, "media", "SfxMisc.fchunk"), "rb") as f: gra = f.read()
    with open(MOD, "rb") as f: mod = f.read()
    a, b = programy(gra), programy(mod); swoj, obcy = ([x for x in dict.fromkeys(p) if x not in set(q)] for p, q in ((a, b), (b, a)))   # po jednym programie pikseli
    if len(swoj) != 1 or len(obcy) != 1: raise ValueError("Plik SfxMisc.fchunk w grze nie jest czysty albo to inna wersja moda.")
    swojV, obcyV = (programy(p[p.index(x):p.index(x) + 8192], True)[0] for p, x in ((gra, swoj[0]), (mod, obcy[0])))   # zaraz za nim jego program wierzchołków
    ziarno, prog, ramka, szer, nr = (float(x) for x in lua(SKRYPT).split())
    exe = open(os.path.join(GRA, "Driver.exe"), "rb").read()
    dds = lambda id: gra.index(b"DDS ", gra.index(id)) + 128
    lut = dds(struct.pack("<II", *struct.unpack_from("<II", exe, TABELE + int(nr) * 8))); szum = dds(bytes([0, 0x13, 0x12, 3, 0x6E, 0xD5, 0x22, 0x2B]))
    return struct.pack("<2I6fI", suma(swoj[0]), suma(swojV), ziarno, prog, ramka, max(szer, 1), *ZIARNO, len(obcy[0])) + gra[lut:lut + 16384] + gra[szum:szum + 8192] + obcy[0] + obcyV
TABELE = 0xDE5EF0 - 0xDC9000 + 10253312                      # spis tabel barw w Driver.exe
