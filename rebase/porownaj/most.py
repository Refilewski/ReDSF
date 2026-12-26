"""Rozmowa z grą (przez dsf_most.dll) i z naszym silnikiem."""
import os, shutil, struct, subprocess, time

HERE = os.path.dirname(os.path.abspath(__file__))
PIPE = r"\\.\pipe\dsf-most"

class Blad(ValueError): pass

def ask(kind, data=b"", wait=2.0):
    """0 stan, 1 Lua, 2 obraz, 3 plan jazdy, 4 ślad jazdy, 5 menu, 6 bryła auta, 7 koniec, 8 cały stan auta takt po takcie, 9 obraz z konsoli."""
    end = time.time() + wait
    while True:
        try: f = open(PIPE, "r+b", buffering=0); break
        except OSError:                                   # potok zajety albo mostu nie ma
            if time.time() > end: raise Blad("Most nie działa: włącz grę i podepnij most.")
            time.sleep(.005)
    with f:
        f.write(struct.pack("<2I", kind, len(data)) + data)
        def read(n):
            b = b""
            while len(b) < n:
                k = f.read(n - len(b))
                if not k: raise Blad("Most przerwał rozmowę (gra się zamknęła?).")
                b += k
            return b
        bad, n = struct.unpack("<2I", read(8)); out = read(n)
    if bad: raise Blad(out.decode("utf-8", "replace"))
    return out

def lua(text): return ask(1, text.encode()).decode("utf-8", "replace")

def attach(wait=60, folder=os.path.join(HERE, "bin")):
    r = subprocess.run([os.path.join(folder, "podepnij.exe"), str(wait)], capture_output=True, text=True)
    if r.returncode: raise Blad(r.stdout.strip() or f"podepnij.exe: kod {r.returncode}")
    ask(0, wait=5); return r.stdout.strip()

class Silnik:
    """Nasz silnik bez okna: dsf.exe --remote. Polecenia: rebase/m6/src/remote.rs."""
    EXE = os.path.join(HERE, "..", "m6", "target", "release", "dsf.exe")
    def __init__(self):
        exe = self.EXE
        if not os.path.exists(exe): raise Blad("Brak dsf.exe: uruchom rebase/m6/build.ps1.")
        self.born = os.path.getmtime(exe)
        self.p = subprocess.Popen([exe, "--remote"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", creationflags=0x08000000)
        self.stan = self.answer()
    def answer(self):
        while True:                                       # inne wiersze to komunikaty, ostatni przed końcem to błąd
            l = self.p.stdout.readline()
            if not l: raise Blad(f"Nasz silnik się zamknął: {getattr(self, 'last', '')}")
            if l.startswith("ok "): return self.read(l[3:])
            if l.startswith("error "): raise Blad(f"Nasz silnik: {l[6:].strip()}")
            self.last = l.strip()
    def old(self):
        """Zamknął się albo jest już nowsza wersja programu."""
        try: return self.p.poll() is not None or os.path.getmtime(self.EXE) != self.born
        except OSError: return False                      # trwa budowanie
    def do(self, line):
        try: self.p.stdin.write(line + "\n"); self.p.stdin.flush()
        except OSError: pass
        self.stan = self.answer(); return self.stan
    @staticmethod
    def read(l):
        w, out, key = l.split(), {}, None
        for i, x in enumerate(w):
            if x == "name": out["name"] = " ".join(w[i + 1:]); break
            if x[0].isalpha() and x not in ("nan", "inf"): key = x; out[key] = []
            else: out[key].append(float(x))
        return {k: v[0] if isinstance(v, list) and len(v) == 1 else v for k, v in out.items()}
    def close(self):
        if self.p.poll() is None:
            try: self.p.stdin.write("quit\n"); self.p.stdin.flush(); self.p.wait(5)
            except (OSError, subprocess.TimeoutExpired): self.p.kill()

GRA = os.path.abspath(os.path.join(HERE, "..", "..", "Driver San Francisco"))
ZAPISY = os.path.join(os.path.expanduser("~"), "Documents", "Ubisoft", "Driver San Francisco")

def stop():
    """Zamyka grę: najpierw grzecznie, po 5 s na siłę (gra często nie reaguje na zamknięcie okna)."""
    if not running(): return "gra nie działa"
    subprocess.run(["taskkill", "/im", "Driver.exe"], capture_output=True); end = time.time() + 5
    while running():
        if time.time() > end: subprocess.run(["taskkill", "/f", "/im", "Driver.exe"], capture_output=True); time.sleep(1); break
        time.sleep(.3)
    return "gra zamknięta"
def running(): return "Driver.exe" in subprocess.run(["tasklist", "/fi", "imagename eq Driver.exe", "/nh"], capture_output=True, text=True).stdout
def start():
    """Kopia zapisów (autozapis raz przepadł), potem gra."""
    if running(): return "gra już działa"
    to = os.path.join(GRA, "_backup", "saves-przed-mostem-" + time.strftime("%Y-%m-%d-%H%M%S")); shutil.copytree(ZAPISY, to)
    subprocess.Popen([os.path.join(GRA, "Driver.exe")], cwd=GRA, creationflags=0x00000008, close_fds=True); return f"gra włączona, kopia zapisów: {to}"
def enter(limit=150, say=lambda s: None):
    """Od pulpitu do miasta: start, podpięcie, „Story” w menu i czekanie, aż gra pokaże miasto (na końcu widok Shift nad mapą)."""
    t0, said, sent = time.time(), None, False; note = start()
    while time.time() - t0 < limit:
        try:
            attach(1); page = ask(5).decode()
            if page != said: said = page; say(f"{time.time() - t0:.0f} s: {page}")
            if page == "etap 1 strona Main Menu" and not sent: time.sleep(.5); ask(5, b"graj"); sent = True
            elif page.startswith("etap 0 strona -") and lua(READY) == "true": return note
        except Blad: pass
        time.sleep(.5)
    raise Blad(f"Gra nie weszła do miasta w {limit} s, ostatnio: {said}")
READY = """local ok, r = pcall(function() local p = localPlayer
if p.inCutscene or p.zapTransition or p.teleporting or not game_camera then return false end
return p.inZap and zapcontroller.getClosestCameraZapLevel(p.localID) > 0 or p.isInControl and p.currentVehicle and true end) return tostring(ok and r)"""
