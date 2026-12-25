"""Odtwarza w vehicle.js odcinki 1,5 s z logów (stan auta i sterowanie z gry) i porównuje ruch z nagraniem.
python odtworz.py            podsumowanie: skręt, ręczny, drift
python odtworz.py zakret     3-sekundowe zakręty na gazie
python odtworz.py poslizg    hamowanie w skręcie i wyjścia z poślizgu
python odtworz.py przebieg 62-2:1804:1918   dowolny odcinek, krok po kroku
python odtworz.py 62:drift:10   dodatkowo przebieg jednego odcinka (gra / nasz)"""
import json, os, subprocess, sys, tempfile
import numpy as np
import dsflog as D
HERE = os.path.dirname(os.path.abspath(__file__))
SESJE = {62: ("20261225-014342.dsflog", 1724), 276: ("20261225-013610.dsflog", 4400)}   # id auta: log, masa
DRUGA = {62: "20261225-022952.dsflog"}   # późniejsza jazda, nieużyta przy wpisywaniu wzorów: sprawdzian

def zapisz(id, plik, sesja=None):
    log = D.load(sesja or SESJE[id][0]); P = [q for q in log.at[D.PLAYER] if log.head(q)[2] == 1]
    blok = lambda b: np.array([np.frombuffer(log.m[q + D.AT[b]:q + D.AT[b] + D.SIZE[b]], "<f4") for q in P])
    a, b = blok("obj0"), blok("obj")   # przed krokiem i po nim
    i4 = lambda m, off: m[:, off // 4].copy().view("<i4")
    hand = [log.m[q + D.AT["obj"] + 0xD0] != 0 for q in P]; gear, down = i4(a, 0x178), i4(b, 0xDB0)
    typ = np.stack([i4(b, 0x1AC + k * 0x164 + 0x3C) for k in range(4)], 1)
    f = lambda i, off: float(a[i, off // 4]); v = lambda i, off: a[i, off // 4:off // 4 + 3].astype(float).tolist()
    kola = [0x1AC + k * 0x164 for k in range(4)]
    json.dump([dict(t=log.time(P[i]), P=v(i, 0x30), X=v(i, 0), Y=v(i, 0x10), Z=v(i, 0x20), V=v(i, 0x40), W=v(i, 0x50), gas=float(b[i, 0xC8 // 4]),
        brake=float(b[i, 0xCC // 4]), hand=bool(hand[i]), dc=f(i, 0xDC), rpm=f(i, 0x174), shaft=f(i, 0x17C), clutch=f(i, 0x170), react=f(i, 0xD30), side=f(i, 0xD24), steer=f(i, 0xBC) * np.pi / 2048, bal=f(i, 0xD20), gear=int(gear[i]),
        wv=[f(i, w + 0x134) for w in kola], ht=[f(i, w + 0x140) for w in kola], lag=[f(i, w + 0x130) for w in kola], lr=[f(i, w + 0x13C) for w in kola], br=[v(i, w + 0x118) for w in kola], shoe=[f(i, 0x84), f(i, 0x88)], grip=f(i, 0xA0), help=f(i, 0xA4), n=int(down[i]), kx=[f(i, w + 0xe8) for w in kola], kz=[f(i, w + 0xf0) for w in kola], N=np.mean([a[i, (w + 0x2c) // 4:(w + 0x2c) // 4 + 3] for w in kola], 0).astype(float).tolist(), typ=[int(x) for x in typ[i]]) for i in range(len(P))], open(plik, "w"))

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as t:
        for id in SESJE: zapisz(id, os.path.join(t, f"log{id}.json"))
        for id in DRUGA: zapisz(id, os.path.join(t, f"log{id}-2.json"), DRUGA[id])
        if sys.argv[1:2] == ["zakret"]: sys.exit(subprocess.run(["node", os.path.join(HERE, "zakret.js"), t, *sys.argv[2:3]]).returncode)
        if sys.argv[1:2] == ["poslizg"]: sys.exit(subprocess.run(["node", os.path.join(HERE, "poslizg.js"), t, *sys.argv[2:3]]).returncode)
        if sys.argv[1:2] == ["przebieg"]: sys.exit(subprocess.run(["node", os.path.join(HERE, "przebieg.js"), t, *sys.argv[2:4]]).returncode)
        sys.exit(subprocess.run(["node", os.path.join(HERE, "odtworz.js"), t, *sys.argv[1:2]]).returncode)
