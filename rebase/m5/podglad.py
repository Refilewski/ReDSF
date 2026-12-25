"""Porównuje jazdę nagraną w podglądzie (drive.html, klawisz N) z logami z gry w podobnych sytuacjach.
python podglad.py [plik.jsonl]   domyślnie najnowsze nagranie"""
import glob, json, os, sys, tempfile
import numpy as np
from odtworz import HERE, SESJE, zapisz

def wiersze(R):   # lista kroków -> kolumny; przerwy, uderzenia i lot wykluczone
    k = lambda n: np.array([r[n] for r in R], float); X, Y, Z, V, W = (k(n) for n in "XYZVW"); t = k("t")
    v, vs = (V * Z).sum(1), (V * X).sum(1); a = np.diff(V, axis=0)
    dt = np.diff(t); ok = (dt > .015) & (dt < .1) & (np.linalg.norm(a, axis=1) < 1.6) & (k("n")[:-1] >= 4) & (Y[:-1, 1] > .9)
    if "hit" in R[0]: ok &= k("hit")[1:] < .5
    if "i" in R[0]: ok &= np.diff(k("i")) == 1
    # gra: zmiana na krok * 25 (siły liczone krokiem 0,04 s), podgląd: krok zapisu 1/24 s; z powrotem do płaskiej drogi (grawitacja gry 17 m/s²)
    acc = (a * Z[:-1]).sum(1) * (24 if "i" in R[0] else 25) + 17 * Z[:-1, 1]
    s = np.degrees(np.arctan2(vs, np.abs(v)))[:-1]
    return dict(v=v[:-1] * 3.6, acc=acc, slip=np.abs(s), yaw=np.degrees(np.abs((W * Y).sum(1)))[:-1], gas=k("gas")[:-1], brake=k("brake")[:-1],
        hand=k("hand")[:-1] > 0, dc=np.abs(k("dc"))[:-1], kola=np.degrees(np.abs(k("steer")))[:-1], bal=k("bal")[:-1], ok=ok)

prosto = lambda d: (d["dc"] < .15) & (d["slip"] < 4) & ~d["hand"]
SYT = [("gaz prosto, przysp. [m/s²]", "acc", lambda d: prosto(d) & (d["gas"] > .9) & (d["brake"] < .05), 20),
    ("bez gazu, przysp. [m/s²]", "acc", lambda d: prosto(d) & (d["gas"] < .05) & (d["brake"] < .05), 30),
    ("hamulec, przysp. [m/s²]", "acc", lambda d: (d["slip"] < 8) & ~d["hand"] & (d["brake"] > .9), 40),
    ("ręczny, przysp. [m/s²]", "acc", lambda d: d["hand"] & (d["slip"] < 8) & (d["brake"] < .1), 40),
    ("pełny skręt na gazie, obrót [st./s]", "yaw", lambda d: (d["dc"] > .9) & (d["gas"] > .9) & (d["slip"] < 10) & ~d["hand"], 30),
    ("pełny skręt bez gazu, obrót [st./s]", "yaw", lambda d: (d["dc"] > .9) & (d["gas"] < .05) & (d["brake"] < .1) & (d["slip"] < 10) & ~d["hand"], 30),
    ("poślizg >15 st. na gazie, kąt [st.]", "slip", lambda d: (d["slip"] > 15) & (d["gas"] > .9) & ~d["hand"], 30),
    ("poślizg >15 st. na gazie, obrót [st./s]", "yaw", lambda d: (d["slip"] > 15) & (d["gas"] > .9) & ~d["hand"], 30)]

def poslizgi(d, hz=25):   # poślizgi od pierwszego kroku > 15 st. do pierwszego < 5 st.
    out, start = [], None
    for i, s in enumerate(d["slip"]):
        if d["v"][i] < 15 or not d["ok"][i]: start = None if not d["ok"][i] else start; continue
        if start is None and s > 15: start = i
        elif start is not None and s < 5: out.append(((i - start) / hz, d["slip"][start:i].max(), d["v"][start])); start = None
    return out

def main():
    plik = sys.argv[1] if len(sys.argv) > 1 else max(glob.glob(os.path.join(HERE, "logs", "podglad-*.jsonl")), key=os.path.getmtime)
    R = [json.loads(l) for l in open(plik, encoding="utf8") if l.strip()]
    print(os.path.basename(plik), f"{len(R) / 24:.0f} s")
    for id in sorted({r["id"] for r in R}):
        b = wiersze([r for r in R if r["id"] == id]); a = None
        print(f"\n== auto {id}" + ("" if id in SESJE else ": brak nagrania tego auta z gry, same nasze liczby"))
        if id in SESJE:
            with tempfile.TemporaryDirectory() as t:
                p = os.path.join(t, "g.json"); zapisz(id, p); a = wiersze(json.load(open(p)))
        for nazwa, co, war, szer in SYT:
            print(nazwa)
            for lo in range(0, 200, szer):
                def med(d):
                    if d is None: return np.nan, 0
                    m = war(d) & d["ok"] & (d["v"] >= max(lo, 5)) & (d["v"] < lo + szer); return (np.median(d[co][m]) if m.any() else np.nan), int(m.sum())
                (g, n), (o, k) = med(a), med(b)
                if k >= 5 or n >= 5: print(f"  {lo:3}-{lo + szer} km/h: gra {g:6.1f} (n {n:4}), podgląd {o:6.1f} (n {k:4})" + ("" if min(n, k) >= 15 else "   mało danych"))
        for kto, d, hz in (("gra", a, 25), ("podgląd", b, 24)):
            q = poslizgi(d, hz) if d else []
            if q: print(f"zakończone poślizgi, {kto}: {len(q)}, czas mediana {np.median([x[0] for x in q]):.1f} s (najdłuższy {max(x[0] for x in q):.1f}), największy kąt mediana {np.median([x[1] for x in q]):.0f} st.")
if __name__ == "__main__": main()
