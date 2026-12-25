"""Porównuje jeden krok fizyki (0,04 s) z grą: wstawia do vehicle.js pełny stan auta z logu, liczy krok i zestawia każdy wynik z zapisem gry.
python krok.py            błąd wszystkich wielkości, trzy nagrania
python krok.py 62-2 yaw   kroki z największym błędem jednej wielkości"""
import json, os, subprocess, sys, tempfile
import numpy as np
import dsflog as D
HERE = os.path.dirname(os.path.abspath(__file__))
SESJE = {"62": "20261225-014342.dsflog", "62-2": "20261225-022952.dsflog", "276": "20261225-013610.dsflog"}
AUTO = dict(X=(0, 3), Y=(0x10, 3), Z=(0x20, 3), P=(0x30, 3), V=(0x40, 3), W=(0x50, 3), shoe=(0x84, 2), grip=(0xA0, 1), help=(0xA4, 1), steer=(0xBC, 1), both=(0xC0, 2), gas=(0xC8, 2), pedal=(0xD4, 2), dc=(0xDC, 1),
            bal=(0xD20, 2), path=(0xD28, 1), react=(0xD30, 1), acc=(0xD54, 1), push=(0xD64, 2), clutch=(0x170, 2), shaft=(0x17C, 1), was=(0xD34, 3))
KOLO = dict(con=(0x1C, 3), n=(0x2C, 3), fwd=(0x44, 3), side=(0x54, 3), Fy=(0xA0, 3), Fs=(0xB0, 3), Fl=(0xC0, 3), Fr=(0xD0, 3), c=(0xE4, 1), at=(0xE8, 3), vel=(0xF8, 3), brush=(0x118, 3), vf=(0x128, 3), rim=(0x134, 4), lag=(0x13C, 1), k=(0x144, 1), lock=(0x158, 1))

def zapisz(plik, sesja):
    log = D.load(sesja); P = [q for q in log.at[D.PLAYER] if log.head(q)[2] == 1]
    out = {"t": [log.time(q) for q in P], "hand": [int(log.m[q + D.AT["obj"] + 0xD0]) for q in P]}
    for nazwa, blok in (("a", "obj0"), ("b", "obj")):   # przed krokiem i po nim
        m = np.array([np.frombuffer(log.m[q + D.AT[blok]:q + D.AT[blok] + D.SIZE[blok]], "<f4") for q in P]); i4 = lambda o: m[:, o // 4].copy().view("<i4").tolist()
        bierz = lambda o, n: np.nan_to_num(m[:, o // 4:o // 4 + n].astype(float)).round(7).tolist()
        out[nazwa] = dict({k: bierz(*v) for k, v in AUTO.items()}, gear=i4(0x178),
                          w=[dict({k: bierz(0x1AC + i * 0x164 + o, n) for k, (o, n) in KOLO.items()}, typ=i4(0x1AC + i * 0x164 + 0x3C)) for i in range(4)])
    json.dump(out, open(plik, "w"))

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as t:
        kto = [sys.argv[1]] if len(sys.argv) > 1 and sys.argv[1] in SESJE else list(SESJE)
        for k in kto: zapisz(os.path.join(t, k + ".json"), SESJE[k])
        sys.exit(subprocess.run(["node", os.path.join(HERE, "krok.js"), t, ",".join(kto), *sys.argv[2:]]).returncode)
