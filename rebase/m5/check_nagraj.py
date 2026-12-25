"""Test nagraj.py bez gry (po build.ps1), ok. 30 s: python check_nagraj.py

Grę udają cztery procesy Driver.exe: dwa bez silnika (jeden znika w trakcie podłączania, drugi żyje jeszcze, gdy rusza nowszy) i dwa z build.ps1, które „jeżdżą”.
"""
import contextlib, io, os, shutil, subprocess, sys, tempfile, threading, time
sys.dont_write_bytecode = True
import nagraj as n
sys.stdout.reconfigure(encoding="utf-8")
if n.procesy(): sys.exit("Driver.exe działa. Zamknij grę przed testem.")
CC = os.path.join(os.environ["ProgramFiles"], "Windhawk", "Compiler", "bin", "clang++.exe"); EXE = os.path.abspath(os.path.join(n.GRA, "Driver.exe"))
PRAWDZIWE = n.sesje(); n.PIERWSZY, n.START, n.PRZERWA, n.STOI = 1, 15, 4, 2
uruchom = n.uruchom

def przebieg():
    b = io.StringIO(); b.reconfigure = lambda **k: None
    with contextlib.redirect_stdout(b):
        try: kod = n.main()
        except SystemExit as e: kod = e.code
    return kod, b.getvalue()

with tempfile.TemporaryDirectory(prefix="dsf-nagraj-", ignore_cleanup_errors=True) as tmp:
    pusty, gra = os.path.join(tmp, "pusty"), os.path.join(tmp, "bin"); os.makedirs(pusty); os.makedirs(gra); dzieci = []
    # obraz od 0x400000 obejmuje 0xFE7228, więc attach.exe czyta tam zero: „silnik jeszcze nie ruszył”
    subprocess.run([CC, "--target=i686-w64-windows-gnu", "-O1", "-static", "-Wl,--image-base=0x400000,--disable-dynamicbase", "-o", os.path.join(pusty, "Driver.exe"), "-x", "c++", "-"],
                   input=b"#include <windows.h>\nvolatile char obraz[0xD00000]; int main() { Sleep(60000); return obraz[5]; }", check=True)
    for f in ("attach.exe", "dsf_logger.dll"): shutil.copy(os.path.join(n.BIN, f), gra)
    shutil.copy(os.path.join(n.BIN, "obj", "test.exe"), os.path.join(gra, "Driver.exe"))
    n.BIN, n.LOGI, n.ZAPISY = gra, os.path.join(tmp, "logs"), os.path.join(tmp, "zapisy")

    # start gry: bez zapisów odmowa, z zapisami najpierw kopia
    wlaczone = []; n.os.startfile = lambda p, cwd: wlaczone.append((p, cwd, os.listdir(os.path.join(n.GRA, "_backup"))))
    prawdziwa, n.GRA = n.GRA, os.path.join(tmp, "folder gry")
    kod, t = przebieg(); assert "Bez kopii" in str(kod) and not wlaczone, (kod, t)
    os.makedirs(n.ZAPISY); open(os.path.join(n.ZAPISY, "zapis.sav"), "w").close()
    n.START = 1; kod, t = przebieg(); n.START = 15
    assert kod == 1 and "nie uruchomiła" in t and len(wlaczone) == 1, (kod, t)
    p, cwd, kopie = wlaczone[0]; assert p.endswith("Driver.exe") and cwd == os.path.dirname(p) and len(kopie) == 1, wlaczone[0]
    assert os.listdir(os.path.join(n.GRA, "_backup", kopie[0])) == ["zapis.sav"], "kopia zapisów"
    print("OK    kopia zapisów przed startem, bez niej odmowa")

    def udawaj():
        bez = [os.path.join(pusty, "Driver.exe")]
        d = subprocess.Popen(bez, stdout=subprocess.DEVNULL); dzieci.append(d); time.sleep(3); d.kill(); d.wait(); time.sleep(1.5)
        stary = subprocess.Popen(bez, stdout=subprocess.DEVNULL); dzieci.append(stary); time.sleep(3)
        for _ in range(2):
            d = subprocess.Popen([os.path.join(gra, "Driver.exe"), EXE, os.path.join(gra, "dsf_logger.dll")], cwd=gra, stdout=subprocess.PIPE); dzieci.append(d); d.communicate(); stary.kill(); time.sleep(1.5)
    n.uruchom = lambda: threading.Thread(target=udawaj, daemon=True).start()
    try: kod, t = przebieg()
    finally:
        for d in dzieci:
            if d.poll() is None: d.kill()
    print(t)
    assert kod == 0 and [d.returncode for d in dzieci[2:]] == [0, 0], (kod, [d.returncode for d in dzieci])
    assert t.count("Ten proces gry zniknął") == 1, "porzucenie attach.exe, gdy proces znika"
    assert "Jest nowszy proces gry" in t, "porzucenie attach.exe, gdy gra rusza w nowszym procesie"
    assert t.count("Logger podłączony") == 2 and t.count("Nagrywam: ") == 2, "ponowne podłączenie"
    assert len(n.sesje()) == 2 and t.count("auto gracza 1500") == 2, "podsumowanie obu sesji"
    print("OK    pierwszy proces znika, logger podłącza się ponownie, podsumowanie")

    # gra już włączona: bez startu i bez kopii
    n.uruchom = lambda: sys.exit("nie wolno włączać drugiej gry")
    d = subprocess.Popen([os.path.join(gra, "Driver.exe"), EXE, os.path.join(gra, "dsf_logger.dll")], cwd=gra, stdout=subprocess.DEVNULL)
    try: time.sleep(.5); kod, t = przebieg(); d.wait(20)
    finally:
        if d.poll() is None: d.kill()
    assert kod == 0 and "Gra już działa" in t and len(n.sesje()) == 3, (kod, t)
    print("OK    podłączenie do gry, która już działa")
n.LOGI = os.path.join(n.HERE, "logs"); assert n.sesje() == PRAWDZIWE, "test ruszył prawdziwe nagrania"
print("OK")
