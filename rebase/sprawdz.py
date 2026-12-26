"""Wszystkie testy rebase jedną komendą, bez włączania gry.

    python rebase/sprawdz.py              wszystkie grupy: jazda, rust, lua, logger
    python rebase/sprawdz.py jazda lua    wybrane grupy
    python rebase/sprawdz.py --zapisz     zapamiętuje liczby w sprawdz.json; kolejne uruchomienia porównują się z nimi

zaliczony   test sam ocenia wynik i jest dobrze
zmierzony   test policzył liczby, ale nie ma progu: czy jest dobrze, mówi dopiero porównanie z zapisem
pominięty   brak danych z gry albo nagrań (albo gra akurat działa), nic nie sprawdzono
PADŁ        błąd, zły wynik albo brak programu

Kod wyjścia: 0 dobrze, 1 coś padło, 3 wszystko pominięte. Pełne wyjście testów: %TEMP%\\redsf-sprawdz\\.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path
from typing import Callable

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
GAME = Path(os.environ.get("DSF_GAME_DIR", ROOT / "Driver San Francisco"))
EXE = ROOT / "Driver San Francisco/Driver.exe"  # build.ps1 i asm.py nie znają DSF_GAME_DIR
LOGS = Path(os.environ.get("DSF_LOGS", HERE / "m5/logs"))
ZAPIS = HERE / "sprawdz.json"
WYNIKI = Path(tempfile.gettempdir()) / "redsf-sprawdz"
LIMIT = 180  # sekund na test
MNIEJ, WIECEJ, INFO = "mniej", "więcej", "info"  # co znaczy „lepiej”; INFO: zmiana jest ważna, ale nie wiadomo, czy dobra
LUZ = {"koszt kroku [us]": 0.3}  # pomiar czasu się waha; pozostałe liczby są powtarzalne co do cyfry


# --- liczby z wyjścia testów: {nazwa: (wartość, co znaczy lepiej)}

def z_wzorow(*wzory):
    """Wzór z jedną grupą na liczbę. Brak trafienia = brak liczby."""
    def czytaj(t):
        trafienia = ((nazwa, re.search(w, t, re.M), lepiej) for nazwa, w, lepiej in wzory)
        return {nazwa: (float(m[1]), lepiej) for nazwa, m, lepiej in trafienia if m}
    return czytaj


tor = z_wzorow(
    ("prędkość na postoju [m/s]", r"^spoczynek: prędkość ([\d.]+)", MNIEJ),
    ("0-50 km/h [s]", r"do 50/100/150 km/h ([\d.]+) s", INFO),
    ("0-100 km/h [s]", r"do 50/100/150 km/h [^,]+, ([\d.]+) s", INFO),
    ("prędkość maks. [km/h]", r"maks\. ([\d.]+) km/h", INFO),
    ("hamowanie z 60 mph [m]", r"^hamowanie z 60 mph: ([\d.]+) m", INFO),
    ("ręczny ze skrętem, obrót [st.]", r"^hamulec ręczny ze skrętem.*?obrót razem (-?\d+)", INFO),
)
miasto = z_wzorow(
    ("kroki w ścianie", r"środkiem auta w ścianie: (\d+)", MNIEJ),
    ("kroki w bryle", r"w bryle: (\d+)", MNIEJ),
    ("powroty z pustki", r"powroty z pustki: (\d+)", MNIEJ),
    ("na dachu", r"dach: (\d+)", MNIEJ),
    ("utknięcia", r"utknięcia przy przeszkodzie: (\d+)", MNIEJ),
)
kroki = z_wzorow(
    ("kolizje różne od wersji web", r"^kolizje: \d+ punktów, różnych (\d+)", MNIEJ),
    ("odcinki różne od wersji web", r"^jazda: .*?różnych (\d+)", MNIEJ),
)
koszt = z_wzorow(("koszt kroku [us]", r"^koszt kroku auta gracza: ([\d.]+) us", MNIEJ))
misja = z_wzorow(
    ("wczytane pliki", r"^wczytane pliki:\s+(\d+)", WIECEJ),
    ("użyte funkcje silnika", r"^uzyte funkcje silnika:\s+(\d+)", INFO),
    ("puste atrapy", r"puste atrapy:\s+(\d+)", MNIEJ),
    ("różne błędy", r"^rozne bledy:\s+(\d+)", MNIEJ),
)


def zakrety(t):
    czytaj = z_wzorow(
        ("skręt 1 s z gazem [st./s]", r"^skręt 1 s od 69 km/h, gaz 1:\s+(-?\d+)", INFO),
        ("skręt 1 s bez gazu [st./s]", r"^skręt 1 s od 69 km/h, gaz 0:\s+(-?\d+)", INFO),
        ("ręczny 0,6 s, obrót [st.]", r"^ręczny 0,6 s.*?obrót\s+(-?\d+)", INFO),
        ("wyjście z driftu [s]", r"^drift na gazie.*?wyjście:\s+([\d.]+)", INFO),
    )
    return {f"{auto} {n}": x for auto, blok in re.findall(r"^== (\d+)(.*?)(?=^== |\Z)", t, re.M | re.S) for n, x in czytaj(blok).items()}


def kolizje(t):
    w = z_wzorow(
        ("jezdnia, mediana [mm]", r"^jezdnie:.*?mediana ([\d.]+) mm", MNIEJ),
        ("jezdnia w granicy 5 cm [%]", r"^jezdnie:.*?5 cm: ([\d.]+)%", WIECEJ),
    )(t)
    if w:  # końców, których nie było ani razu, test nie wypisuje
        for nazwa, klucz in (("wyjazdy w pustkę", r"\bPUSTKA: (\d+)"), ("spadki ponad 3 m", r"'spadek ponad 3 m': (\d+)")):
            m = re.search(klucz, t)
            w[nazwa] = (float(m[1]) if m else 0.0, MNIEJ)
    return w


def krawezniki(t):
    w = {}
    for gdzie, mm, ile in re.findall(r"^(sztuczny|miasto)\s+prob.*?wysokosc [\d.]+ / [\d.]+ / ([\d.]+) mm.*buja sie: (\d+)", t, re.M):
        w[f"{gdzie}: buja się"] = (float(ile), MNIEJ)
        w[f"{gdzie}: największe wahnięcie [mm]"] = (float(mm), MNIEJ)
    return w


KROK = ("balans", "dV bok", "dV przod", "obrot", "opona bok przod", "opona bok tyl", "opona wzdl przod", "opona wzdl tyl",
        "skret kol st", "sprezyna przod", "sprezyna tyl")


def krok(t):
    w, log = {}, None
    for linia in t.splitlines():
        if m := re.match(r"(\S+)\s+probek ", linia):
            log = m[1]
        elif log and linia[:22].strip() in KROK and (m := re.match(r"\s*\d+\s+([\d.]+)\s+([\d.]+)", linia[22:])):
            for co, x in zip(("mediana", "90%"), m.groups()):
                w[f"{log} {linia[:22].strip()}, {co}"] = (float(x), MNIEJ)
    return w


def odtworz(t):
    w = {}
    for log, co, obrot, slizg, v in re.findall(
            r"^(\S+)\s+(\S.*?)\s+n \d+ \|.*?blad ([\d.]+) \| poslizg.*?blad ([\d.]+) \| predkosc blad (-?[\d.]+)", t, re.M):
        for nazwa, x in (("błąd obrotu [st.]", obrot), ("błąd poślizgu [st.]", slizg), ("błąd prędkości [km/h]", v)):
            w[f"{log} {co}, {nazwa}"] = (abs(float(x)), MNIEJ)
    return w


# --- spis testów

@dataclass
class Test:
    grupa: str
    nazwa: str
    folder: str
    polecenie: list
    dane: list = field(default_factory=list)  # z gry albo z nagrań: brak = pominięty
    zbudowane: dict = field(default_factory=dict)  # plik: jak go zrobić; brak = padł
    dobrze: str | None = None  # wzór, który musi być w wyjściu; None: test nie ma progu
    liczby: Callable | None = None
    wynik: str = ""
    powod: str = ""
    czas: float = 0.0
    wyjscie: str = ""
    zmierzone: dict = field(default_factory=dict)


def auta(*numery):
    return [HERE / f"m1/viewer/cars/{n}.js" for n in numery]


def testy():
    kolizja = [HERE / "m1/viewer/city/collision.json", HERE / "m1/viewer/city/collision.bin"]
    siatka = [HERE / "m1/viewer/city/city.json", HERE / "m1/viewer/city/city.bin"]
    nagrania = [LOGS / n for n in re.findall(r"\d{8}-\d{6}\.dsflog", (HERE / "m5/krok.py").read_text(encoding="utf-8"))]
    index = HERE / "m3/out/bytecode/index.tsv"
    skrypty = [] if index.exists() or any(GAME.glob("media/Scripts*.fchunk")) else [index]
    lua = {HERE / "m3/out/lua32.exe": "sh build_lua.sh", HERE / "m3/out/natives.tsv": "python natives.py"}
    py, ps = sys.executable, shutil.which("pwsh") or "powershell"
    skrypt = [ps, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "build.ps1"]
    check, exe = (str(HERE / f"m6/target/release/{n}.exe") for n in ("check", "dsf"))
    gra = [GAME / "Install/san_francisco.dngc", GAME / "Install/dngvehicles.sp"]  # silnik w Ruście czyta pliki gry, nie eksport dla wersji web
    return [
        Test("jazda", "check_drive tor", "m4", ["node", "check_drive.js", "62", "tor"], auta(62) + kolizja, liczby=tor),
        Test("jazda", "check_drive miasto", "m4", ["node", "check_drive.js", "62", "miasto", "1"], auta(62) + kolizja, liczby=miasto),
        Test("jazda", "check_turn", "m4", ["node", "check_turn.js", "62", "171"], auta(62, 171), liczby=zakrety),
        Test("jazda", "check_collision", "m4", ["node", "check_collision.js"], kolizja + siatka, liczby=kolizje),
        Test("jazda", "check_kerb", "m4", ["node", "check_kerb.js"], auta(62) + kolizja, dobrze=r"^sztuczny .*buja sie: 0$", liczby=krawezniki),
        Test("jazda", "krok", "m5", [py, "krok.py"], auta(62, 276) + nagrania, liczby=krok),
        Test("jazda", "odtworz", "m5", [py, "odtworz.py"], auta(62, 276) + nagrania, liczby=odtworz),
        # silnik w Ruście: te same testy co w m4 i zgodność z wersją web krok po kroku
        Test("rust", "rust build", "m6", skrypt, dobrze=r"^\s*Finished"),
        Test("rust", "rust kroki", "m6", [check, "kroki"], gra + auta(62, 171, 276) + kolizja, dobrze=r"^Zgodne z wersją web", liczby=kroki),
        Test("rust", "rust tor", "m6", [check, "tor", "62"], gra, liczby=tor),
        Test("rust", "rust miasto", "m6", [check, "miasto", "62", "1"], gra, liczby=miasto),
        Test("rust", "rust turn", "m6", [check, "turn", "62", "171"], gra, liczby=zakrety),
        Test("rust", "rust kerb", "m6", [check, "kerb", "62"], gra, dobrze=r"^sztuczny .*buja sie: 0$", liczby=krawezniki),
        Test("rust", "rust auta", "m6", [check, "auta"], gra, dobrze=r"^auta: 150 z 150 jeździ"),
        Test("rust", "rust dane", "m6", [py, "dane.py"], gra, dobrze=r"^Zgodne z parserami Pythona"),
        Test("rust", "rust obraz", "m6", [exe, "--shot", str(WYNIKI / "obraz.png"), "--frames", "120", "--gas", "1"], gra, dobrze=r"błędy Vulkana: 0;"),
        Test("rust", "rust obraz bez promieni", "m6", [exe, "--shot", str(WYNIKI / "obraz-dawny.png"), "--frames", "120", "--gas", "1", "--style", "rays=0 film=2 mood=Fog"], gra, dobrze=r"błędy Vulkana: 0;"),
        # „jedzie” na końcu, żeby out/used.tsv został z ukończonej misji
        Test("lua", "misja 1: stoi", "m3", [py, "run.py", "150", "stoi"], skrypty, lua, dobrze=r"^MISJA 1 NIEUKONCZONA"),
        Test("lua", "misja 1: jedzie", "m3", [py, "run.py", "150", "jedzie"], skrypty, lua, dobrze=r"^MISJA 1 UKONCZONA", liczby=misja),
        Test("logger", "build.ps1", "m5", skrypt, [EXE],
             dobrze=r"^Logger dziala", liczby=koszt),
        Test("logger", "check_mcp", "m5", [py, "check_mcp.py"], [EXE], dobrze=r"^OK\s*\Z"),
        Test("logger", "check_nagraj", "m5", [py, "check_nagraj.py"], [EXE], dobrze=r"^OK\s*\Z"),
    ]


# --- uruchamianie

def krotko(p):
    return p.relative_to(ROOT).as_posix() if p.is_relative_to(ROOT) else str(p)


def gra_dziala():
    r = subprocess.run(["tasklist", "/FI", "IMAGENAME eq Driver.exe", "/NH"], capture_output=True)
    return b"driver.exe" in r.stdout.lower()


def blad(t, kod):
    """Jedna linia: komunikat błędu i miejsce."""
    m = re.search(r"^.*?((?:\w*(?:Error|Exception)\b|Brak |Błąd|\S.* nie przeszedl|Kompilacja ).*)$", t, re.M)
    gdzie = re.search(r"([\w-]+\.(?:js|py|lua|ps1):\d+)", t)
    return (m[1].strip()[:110] if m else f"kod wyjścia {kod}") + (f" ({gdzie[1]})" if gdzie else "")


def uruchom(t):
    braki = [p for p in t.dane if not p.exists()]
    if braki:
        t.wynik, t.powod = "pominięty", f"brak {krotko(braki[0])}" + (f" (+{len(braki) - 1})" if len(braki) > 1 else "")
        return
    for p, jak in t.zbudowane.items():
        if not p.exists():
            t.wynik, t.powod = "PADŁ", f"brak {krotko(p)}; w {t.folder}: {jak}"
            return
    if not shutil.which(t.polecenie[0]):
        t.wynik, t.powod = "PADŁ", f"brak programu {t.polecenie[0]}"
        return
    start = time.perf_counter()
    env = {**os.environ, "PYTHONUTF8": "1", "PYTHONDONTWRITEBYTECODE": "1", "NO_COLOR": "1"}
    p = subprocess.Popen(t.polecenie, cwd=HERE / t.folder, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    try:
        out, za_dlugo = p.communicate(timeout=LIMIT)[0], False
    except subprocess.TimeoutExpired:  # razem z procesami, które test uruchomił (python -> node)
        subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True)
        out, za_dlugo = p.communicate()[0], True
    t.czas = time.perf_counter() - start
    t.wyjscie = re.sub(r"\x1b\[[0-9;]*m", "", out.decode("utf-8", "replace")).replace("\r\n", "\n")
    zmierzone = t.liczby(t.wyjscie) if t.liczby else {}
    if za_dlugo:
        t.powod = f"ponad {LIMIT} s"
    elif p.returncode:
        t.powod = blad(t.wyjscie, p.returncode)
    elif t.dobrze and not re.search(t.dobrze, t.wyjscie, re.M):
        t.powod = "wynik inny niż oczekiwany"
    elif t.liczby and not zmierzone:
        t.powod = "brak liczb w wyjściu testu"
    elif zly := re.search(r"NaN(?!: 0\b)|Infinity", t.wyjscie):
        t.powod = f"{zly[0]} w wynikach"
    t.wynik = "PADŁ" if t.powod else "zaliczony" if t.dobrze else "zmierzony"
    if not t.powod:
        t.zmierzone = zmierzone


def grupa_rust(lista, pula):
    """Najpierw budowanie, reszta naraz."""
    if not lista:
        return []
    build, *reszta = lista
    uruchom(build)
    if build.wynik == "zaliczony":
        return [pula.submit(uruchom, t) for t in reszta]
    for t in reszta:
        t.wynik, t.powod = "pominięty", "silnik się nie zbudował"
    return []


def grupa_logger(lista):
    """Po kolei i bez innych testów w tle: build mierzy czas, check_mcp czyta logi, które build właśnie zrobił, a check_nagraj też udaje Driver.exe."""
    if not lista:
        return
    if gra_dziala():  # build podmienia bibliotekę, którą gra może mieć wczytaną
        for t in lista:
            t.wynik, t.powod = "pominięty", "gra działa; zamknij ją i powtórz"
        return
    obj = HERE / "m5/bin/obj"
    stare = set(obj.rglob("*.dsflog"))
    build, mcp, nagraj = lista
    uruchom(build)
    if build.wynik == "zaliczony":
        uruchom(mcp)
        uruchom(nagraj)
    else:
        mcp.wynik, mcp.powod = "pominięty", "potrzebuje logów z build.ps1"
        nagraj.wynik, nagraj.powod = "pominięty", "potrzebuje programów z build.ps1"
    if mcp.wynik == "zaliczony":  # sztuczne logi z tego uruchomienia, ok. 30 MB
        for p in set(obj.rglob("*.dsflog")) - stare:
            p.unlink()


# --- porównanie i zapis

def porownaj(lista, zapis):
    """[(jak, test, liczba, było, jest)]"""
    zmiany, bez = [], 0
    for t in lista:
        dawne = zapis.get(t.nazwa, {}).get("liczby", {})
        if not dawne or not t.zmierzone:
            continue
        for n, bylo in dawne.items():
            if n not in t.zmierzone:
                zmiany.append(("zniknęło", t.nazwa, n, bylo, None))
                continue
            jest, lepiej = t.zmierzone[n]
            if jest == bylo or abs(jest - bylo) <= LUZ.get(n, 0) * abs(bylo):
                bez += 1
            else:
                jak = "inaczej" if lepiej == INFO else "lepiej" if (jest < bylo) == (lepiej == MNIEJ) else "gorzej"
                zmiany.append((jak, t.nazwa, n, bylo, jest))
        zmiany += [("nowe", t.nazwa, n, None, x) for n, (x, _) in t.zmierzone.items() if n not in dawne]
    kolejnosc = ["gorzej", "zniknęło", "inaczej", "lepiej", "nowe"]
    return sorted(zmiany, key=lambda z: kolejnosc.index(z[0])), bez


def opisz_porownanie(lista, zapis, pelne=False):
    mierzone = [t for t in lista if t.zmierzone]
    znane = [t for t in mierzone if t.nazwa in zapis]
    if not mierzone:
        return []
    if not znane:
        return ["Nie ma z czym porównać. Zapamiętanie tych liczb: python rebase/sprawdz.py --zapisz"]
    zmiany, bez = porownaj(lista, zapis)
    daty = sorted({zapis[t.nazwa]["zapisano"] for t in znane})
    ile = {}
    for z in zmiany:
        ile[z[0]] = ile.get(z[0], 0) + 1
    linie = [f"Porównanie z zapisem z {' - '.join(dict.fromkeys((daty[0], daty[-1])))}: " + ", ".join([f"{k} {n}" for k, n in ile.items()] + [f"bez zmian {bez}"])]
    ile_linii = len(zmiany) if pelne else 15
    for jak, test, n, bylo, jest in zmiany[:ile_linii]:
        a, b = ("-" if x is None else f"{x:g}" for x in (bylo, jest))
        linie.append(f"  {jak:<9} {test}: {n}  {a} -> {b}")
    if len(zmiany) > ile_linii:
        linie.append(f"  ... i {len(zmiany) - ile_linii} innych, wszystkie są w logu")
    if brak := [t.nazwa for t in lista if t.liczby and not t.zmierzone and t.nazwa in zapis]:
        linie.append("  bez porównania: " + ", ".join(brak))
    return linie


def zapisz(lista, zapis):
    teraz = datetime.now().strftime("%Y-%m-%d %H:%M")
    dobre = [t for t in lista if t.zmierzone]
    for t in dobre:
        zapis[t.nazwa] = {"zapisano": teraz, "liczby": {n: x for n, (x, _) in t.zmierzone.items()}}
    if dobre:
        ZAPIS.write_text(json.dumps(zapis, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    reszta = [t.nazwa for t in lista if t.liczby and not t.zmierzone]
    print(f"Zapisano liczby z {len(dobre)} testów w {krotko(ZAPIS)}." + (f" Bez zmian w zapisie: {', '.join(reszta)}." if reszta else ""))


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("grupy", nargs="*", metavar="grupa", help="jazda, rust, lua, logger; bez tego wszystkie")
    a.add_argument("--zapisz", action="store_true", help="zapamiętaj liczby z tego uruchomienia")
    a = a.parse_args()
    wszystkie = testy()
    grupy = list(dict.fromkeys(t.grupa for t in wszystkie))
    if zle := [g for g in a.grupy if g not in grupy]:
        sys.exit(f"Nie ma grupy: {', '.join(zle)}. Są: {', '.join(grupy)}.")
    if a.zapisz and os.environ.get("VEHICLE"):
        sys.exit("VEHICLE podstawia inną wersję fizyki, więc nie zapisuję jej liczb. Uruchom bez --zapisz.")
    lista = [t for t in wszystkie if not a.grupy or t.grupa in a.grupy]
    z = {g: [t for t in lista if t.grupa == g] for g in grupy}
    WYNIKI.mkdir(exist_ok=True)
    start = time.perf_counter()
    # jazda: niezależne, naraz. lua: po kolei, bo oba testy piszą out/used.tsv
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pula:
        prace = [pula.submit(uruchom, t) for t in z["jazda"]] + [pula.submit(lambda: [uruchom(t) for t in z["lua"]])]
        prace += grupa_rust(z["rust"], pula)
        for p in prace:
            p.result()
    grupa_logger(z["logger"])

    szer = max(len(t.nazwa) for t in lista)
    tabela = [f"{'grupa':<8}{'test':<{szer + 2}}{'wynik':<11}{'czas':>7}"]
    tabela += [f"{t.grupa:<8}{t.nazwa:<{szer + 2}}{t.wynik:<11}{f'{t.czas:.1f} s' if t.czas else '-':>7}  {t.powod}".rstrip() for t in lista]
    zapis = json.loads(ZAPIS.read_text(encoding="utf-8")) if ZAPIS.exists() else {}
    log = WYNIKI / f"{datetime.now():%Y%m%d-%H%M%S}.log"
    log.write_text("\n".join(tabela + opisz_porownanie(lista, zapis, pelne=True)) + "".join(
        f"\n\n===== {t.grupa} / {t.nazwa}: {t.wynik} {t.powod}\n{t.wyjscie}" for t in lista), encoding="utf-8")
    for stary in sorted(WYNIKI.glob("*.log"))[:-20]:
        stary.unlink()

    print("\n".join(tabela))
    ile = {w: sum(t.wynik == w for t in lista) for w in ("zaliczony", "zmierzony", "pominięty", "PADŁ")}
    print(f"\nzaliczone {ile['zaliczony']}, zmierzone {ile['zmierzony']} (bez progu), pominięte {ile['pominięty']}, padły {ile['PADŁ']}; razem {time.perf_counter() - start:.0f} s")
    print("\n".join(opisz_porownanie(lista, zapis)))
    if a.zapisz:
        zapisz(lista, zapis)
    print(f"Pełny log: {log}")
    return 1 if ile["PADŁ"] else 3 if ile["pominięty"] == len(lista) else 0


if __name__ == "__main__":
    sys.exit(main())
