"""Nagranie fizyki z gry jednym kliknięciem (rebase/NAGRAJ.bat): kopia zapisów, start gry, logger, podsumowanie.

Uruchamia to użytkownik. Gdy gra już działa (np. z START-GRA.bat), skrypt tylko podłącza logger.
Driver.exe startuje dwa razy, dlatego skrypt pilnuje najnowszego procesu: gdy ten nie ma loggera, podłącza go.
Sam stojący log o niczym nie świadczy, bo logger nie pisze w menu głównym. Test bez gry: python check_nagraj.py
"""
import ctypes, os, shutil, subprocess, sys, time
sys.dont_write_bytecode = True
import dsflog
HERE = os.path.dirname(os.path.abspath(__file__))
BIN, LOGI = os.path.join(HERE, "bin"), os.path.join(HERE, "logs")   # attach.exe zawsze pisze do ..\logs obok bin
GRA = os.path.join(HERE, "..", "..", "Driver San Francisco")
ZAPISY = os.path.join(os.path.expanduser("~"), "Documents", "Ubisoft", "Driver San Francisco")
PIERWSZY = 25      # s; pierwszy proces znika po ok. 20 s, więc młodszego nie ruszamy
START = 600        # s; tyle czekamy na pierwszy proces gry
PRZERWA = 60       # s; tyle czekamy na drugi proces po zniknięciu pierwszego
KONIEC = 5         # s; tyle bez gry kończy nagranie, jeśli logger był podłączony, a gra działała dłużej niż PRZERWA
PROBY = 5          # tyle razy próbujemy podłączyć logger do jednego procesu
STOI = 60          # s bez nowych danych, po których o tym mówimy

k32 = ctypes.WinDLL("kernel32", use_last_error=True); H, D = ctypes.c_void_p, ctypes.c_uint32
k32.CreateToolhelp32Snapshot.restype = k32.OpenProcess.restype = H
class Proces(ctypes.Structure):
    _fields_ = [("size", D), ("uzycie", D), ("pid", D), ("heap", ctypes.c_size_t), ("modul", D), ("watki", D), ("rodzic", D), ("prio", ctypes.c_long), ("flagi", D), ("nazwa", ctypes.c_wchar * 260)]
class Modul(ctypes.Structure):
    _fields_ = [("size", D), ("id", D), ("pid", D), ("a", D), ("b", D), ("baza", H), ("rozmiar", D), ("uchwyt", H), ("nazwa", ctypes.c_wchar * 256), ("sciezka", ctypes.c_wchar * 260)]

def spis(typ, pid, rodzaj, nazwa):
    s = H(k32.CreateToolhelp32Snapshot(typ, pid)); o = []
    if s.value == H(-1).value: return o
    e = rodzaj(size=ctypes.sizeof(rodzaj)); jest = getattr(k32, nazwa + "32FirstW")(s, ctypes.byref(e))
    while jest: o.append((e.nazwa.lower(), e.pid)); jest = getattr(k32, nazwa + "32NextW")(s, ctypes.byref(e))
    k32.CloseHandle(s); return o

def wiek(pid):
    h = H(k32.OpenProcess(0x1000, False, pid)); t = [ctypes.c_uint64() for _ in range(4)]
    if not h: return None
    ok = k32.GetProcessTimes(h, *map(ctypes.byref, t)); k32.CloseHandle(h)
    return time.time() - (t[0].value / 1e7 - 11644473600) if ok and not t[1].value else None   # t[1]: koniec procesu

def procesy(exe="driver.exe"):
    """[(wiek w s, pid)], najnowszy pierwszy"""
    return sorted((w, p) for n, p in spis(2, 0, Proces, "Process") if n == exe and (w := wiek(p)) is not None)
def ma_logger(pid): return any(n == "dsf_logger.dll" for n, _ in spis(0x18, pid, Modul, "Module"))
def sesje(): return {f[:-7] for f in os.listdir(LOGI) if f.endswith(".dsflog")} if os.path.isdir(LOGI) else set()
def rozmiar(sesja):
    with open(os.path.join(LOGI, sesja + ".dsflog"), "rb") as f: return f.seek(0, 2)   # katalog podaje stary rozmiar otwartego pliku
def mow(t): print(f"  {time.strftime('%H:%M:%S')}  {t}", flush=True)

def podlacz(pid):
    """attach.exe czeka na silnik do 2 min, nawet gdy proces już zniknął albo gra ruszyła w nowszym. Wtedy go przerywamy."""
    a = subprocess.Popen([os.path.join(BIN, "attach.exe"), "5"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    while a.poll() is None:
        p = procesy()
        if not p or p[0][1] != pid: a.kill(); a.communicate(); mow("Jest nowszy proces gry." if p else "Ten proces gry zniknął. Czekam na następny."); return False
        time.sleep(.2)
    t = a.stdout.read().decode("ascii", "replace").strip(); a.stdout.close()
    if ma_logger(pid): return True
    mow(f"attach.exe: {t.splitlines()[-1] if t else f'kod {a.returncode}'}"); return False

def uruchom():
    if not os.path.isdir(ZAPISY): sys.exit(f"  Nie ma folderu zapisów: {ZAPISY}. Bez kopii nie włączam gry.")
    if procesy("dsf-dlss5-helper.exe"): sys.exit("  Działa jeszcze dsf-dlss5-helper z poprzedniej gry. Zamknij go i spróbuj ponownie.")
    kopia = os.path.join(GRA, "_backup", "saves-przed-nagraniem-" + time.strftime("%Y-%m-%d-%H%M%S"))
    shutil.copytree(ZAPISY, kopia); mow(f"Kopia zapisów: {os.path.normpath(kopia)}")
    os.startfile(os.path.normpath(os.path.join(GRA, "Driver.exe")), cwd=os.path.normpath(GRA)); mow("Uruchamiam grę.")

def pilnuj():
    """Wraca, gdy gra się skończy."""
    byly = sesje(); z_loggerem = set(); proby = {}; brak = time.time(); ostatni = 0; dlugo = False; sesja = None; bylo = urosl = 0
    while True:
        teraz = time.time(); p = procesy()
        if not p:
            if teraz - brak > (START if not ostatni else KONIEC if dlugo else PRZERWA): return bool(ostatni)
        else:
            w, pid = p[0]
            if pid != ostatni:
                mow(f"Gra działa (proces {pid}).{f' Logger podłączę za {PIERWSZY - w:.0f} s.' if w < PIERWSZY else ''}"); ostatni = pid
            if w >= PIERWSZY and pid not in z_loggerem and proby.get(pid, 0) < PROBY:
                if ma_logger(pid) or podlacz(pid): z_loggerem.add(pid); sesja = None; urosl = time.time(); mow("Logger podłączony. F8 w grze = znacznik.")
                else:
                    proby[pid] = proby.get(pid, 0) + 1
                    if proby[pid] == PROBY: mow(f"Logger nie dał się podłączyć {PROBY} razy. Ta gra NIE jest nagrywana.")
            dlugo = pid in z_loggerem and w > PRZERWA
            if pid in z_loggerem:
                if sesja is None and (nowe := sesje() - byly):
                    sesja = max(nowe); byly |= nowe; bylo = 0; mow(f"Nagrywam: {sesja}")
                if sesja:
                    r = rozmiar(sesja)
                    if r > bylo:
                        if urosl is None: mow("Log znowu rośnie.")
                        bylo, urosl = r, teraz
                    elif urosl and teraz - urosl > STOI:
                        mow(f"Log nie rośnie od {STOI} s. W menu głównym to normalne; podczas jazdy znaczy, że logger stanął."); urosl = None
            brak = time.time()   # dopiero tu: podlacz mógł czekać dłużej niż PRZERWA
        time.sleep(1)

def podsumuj(nowe):
    dsflog.LOGS = LOGI; print()
    if not nowe: print("  Nie powstało żadne nagranie."); return 1
    dobre = 0
    for s in sorted(nowe):
        if not rozmiar(s): print(f"  {s}: pusty log, gra zniknęła zaraz po podłączeniu."); continue
        try: log = dsflog.load(s); jazda = bool(log.at[dsflog.PLAYER]); t = dsflog.summary(s) if jazda else "; ".join(z for _, z in log.events() if z.startswith(("BLAD", "ZGUBIONE", "koniec")))
        except Exception as e: print(f"  {s}: nie da się odczytać ({type(e).__name__}: {e})"); continue
        dobre += jazda; print(t + "\n" if jazda else f"  {s}: bez jazdy. {t}")
    print("  Nagrane sesje: " + ", ".join(sorted(nowe))); return 0 if dobre else 1

def main():
    sys.stdout.reconfigure(encoding="utf-8")
    for f in ("attach.exe", "dsf_logger.dll"):
        if not os.path.exists(os.path.join(BIN, f)): sys.exit(f"  Brak {f}. Najpierw uruchom rebase\\m5\\build.ps1.")
    przed = sesje()
    if procesy(): mow("Gra już działa, więc tylko podłączam logger (bez kopii zapisów).")
    else: uruchom()
    print("  Zostaw to okno otwarte. Podsumowanie pokaże się po wyjściu z gry (Ctrl+C: od razu, gra i logger działają dalej).", flush=True)
    try:
        if not pilnuj(): mow("Gra się nie uruchomiła.")
    except KeyboardInterrupt: pass
    return podsumuj(sesje() - przed)

if __name__ == "__main__": sys.exit(main())
