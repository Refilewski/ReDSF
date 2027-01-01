"""Tries the update without the internet: python check_update.py [ReDSF.exe]

A made-up GitHub on this computer has release 9.9.9, whose package holds the same program and marked files. A copy of the program in an empty folder updates itself, goes back, refuses a damaged package, and only tells when there is nothing for this system or when it was built from the source.
The last part does it in the window (needs the game): the first screen asks, a yes puts the new version in place and starts it.
"""
import ctypes, hashlib, http.server, io, json, os, re, shutil, subprocess, sys, tempfile, threading, time, zipfile
from ctypes import wintypes
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import mute
from paths import GAME

EXE = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "target/release/ReDSF.exe"; KEY = "windows-x64"; bad = []; asked = []; site = {}
NOW = re.search(r'(?m)^version = "([^"]+)"', (HERE / "Cargo.toml").read_text("utf8"))[1]


def check(what, ok, seen=""): print(f"{'ok    ' if ok else 'WRONG '} {what} {'' if ok else seen}", flush=True); ok or bad.append(what)


class Site(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self): asked.append((self.path, dict(self.headers))); data = site.get(self.path); self.send_response(200 if data else 404); self.send_header("Content-Length", str(len(data or b""))); self.end_headers(); self.wfile.write(data or b"")


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site); threading.Thread(target=server.serve_forever, daemon=True).start(); AT = f"http://127.0.0.1:{server.server_port}"
box = io.BytesIO()
with zipfile.ZipFile(box, "w", zipfile.ZIP_DEFLATED, compresslevel=1) as z: z.write(EXE, "ReDSF.exe"); z.writestr("README.txt", "new"); z.writestr("more.txt", "new")
PACKAGE = box.getvalue()


def release(version="9.9.9", key=KEY, data=PACKAGE, digest=None):
    name = f"ReDSF-{version}-{key}.zip"; site.clear(); site["/" + name] = data
    site["/latest"] = json.dumps({"tag_name": f"v{version}", "assets": [{"name": name, "browser_download_url": f"{AT}/{name}", "size": len(PACKAGE), "digest": digest or "sha256:" + hashlib.sha256(PACKAGE).hexdigest()}]}).encode()


def folder(d): (d / "config").mkdir(parents=True); shutil.copy(EXE, d / "ReDSF.exe"); (d / "README.txt").write_text("old"); (d / "config/graphics.txt").write_text("mine"); return d
def env(**more): return {k: v for k, v in os.environ.items() if not k.startswith("DSF_")} | {"DSF_ASIDE": "1", "DSF_UPDATE": AT + "/latest"} | more
def run(d, *a): p = subprocess.run([d / "ReDSF.exe", "--update", *a], env=env(), cwd=d, capture_output=True, text=True, encoding="utf8", timeout=120); return p.returncode, p.stdout + p.stderr
def state(d): return [(d / f).read_text() if (d / f).is_file() else "-" for f in ("README.txt", "more.txt", "config/graphics.txt", "previous-version/README.txt", "previous-version/version.txt")]


user = ctypes.windll.user32; ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM); user.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, ctypes.c_size_t, ctypes.c_ssize_t)


def windows(d):
    """Windows of programs that were started from this folder: (window, program, title)"""
    found = []; kernel = ctypes.windll.kernel32; kernel.OpenProcess.restype = wintypes.HANDLE
    def see(h, _):
        b = ctypes.create_unicode_buffer(600); user.GetClassNameW(h, b, 64)
        if b.value != "dsf" or not user.IsWindowVisible(h): return True
        p = wintypes.DWORD(); user.GetWindowThreadProcessId(h, ctypes.byref(p)); k = wintypes.HANDLE(kernel.OpenProcess(0x1000, False, p.value)); n = wintypes.DWORD(600)
        if k and kernel.QueryFullProcessImageNameW(k, 0, b, ctypes.byref(n)) and Path(b.value).parent.samefile(d): t = ctypes.create_unicode_buffer(600); user.GetWindowTextW(h, t, 600); found.append((h, p.value, t.value))
        kernel.CloseHandle(k); return True
    user.EnumWindows(ENUM(see), 0); return found


def wait(what, seconds):
    end = time.time() + seconds
    while time.time() < end:
        if r := what(): return r
        time.sleep(.1)


mute.mine()  # rule 3 of AGENTS.md
with tempfile.TemporaryDirectory(prefix="dsf-update-", ignore_cleanup_errors=True) as tmp:
    tmp = Path(tmp).resolve(); d = folder(tmp / "a"); release(NOW); r = run(d); check("the same version: nothing to do", r[0] == 0 and "newest" in r[1], r)
    release("0.0.1"); r = run(d); check("an older one: nothing to do", r[0] == 0 and "newest" in r[1], r)
    release(key="linux-x64"); r = run(d); check("no package for this system: only says so", r[0] == 0 and "no package" in r[1] and state(d)[0] == "old", r)
    release(data=PACKAGE[:-1] + b"x"); r = run(d); check("a damaged package is refused", r[0] and "not the one of the release" in r[1] and state(d)[0] == "old" and not (d / "update").exists(), r)
    site.clear(); r = run(d); check("no answer: an error, nothing changed", r[0] and state(d)[0] == "old", r)
    release(); asked.clear(); r = run(d); s = state(d); check("updates itself, settings stay", r[0] == 0 and s == ["new", "new", "mine", "old", NOW] and not (d / "update").exists(), (r, s))
    check("sends nothing but the question", all(h.get("User-Agent") == "ReDSF" and not {"Cookie", "Authorization", "Referer"} & set(h) for _, h in asked) and len(asked) == 2, asked)
    r = run(d, "back"); s = state(d); check("goes back, and a version without the folders finds the settings", r[0] == 0 and s[0] == "old" and s[2:] == ["mine", "new", NOW] and (d / "graphics.txt").is_file() and (d / "graphics.txt").read_text() == "mine", (r, s)); r = run(d, "back"); check("and forward again", r[0] == 0 and state(d)[0] == "new", r)
    (tmp / "Cargo.toml").write_text(""); r = run(folder(tmp / "b")); check("built from the source: only says so", r[0] == 0 and "another way" in r[1] and state(tmp / "b")[0] == "old", r); (tmp / "Cargo.toml").unlink()

    if (GAME / "Install/san_francisco.dngc").is_file():
        d = folder(tmp / "w"); (d / "game-folder.txt").write_text(str(GAME), "utf8"); (d / "car-colours-150.png").write_bytes(b""); (d / "telemetry.txt").write_text("nothing"); p = subprocess.Popen([d / "ReDSF.exe"], env=env(DSF_SAFE="0"), cwd=d); logs = lambda: "".join(f.read_text("utf8", "replace") for f in (d / "logs").glob("*.log"))
        try:
            h = wait(lambda: next((w for w in windows(d) if "fps" in w[2]), None), 60); check("the window draws", h); check("it has found the new version", wait(lambda: "9.9.9" in logs(), 20)); time.sleep(1)
            # "No" is chosen first; one up is "Yes"
            for k in (0x26, 0x0D): user.PostMessageW(h[0], 0x100, k, 1 | user.MapVirtualKeyW(k, 0) << 16 | (k == 0x26) << 24); time.sleep(.1); user.PostMessageW(h[0], 0x101, k, 1 | user.MapVirtualKeyW(k, 0) << 16 | (k == 0x26) << 24 | 3 << 30); time.sleep(.3)
            new = wait(lambda: next((w for w in windows(d) if w[1] != p.pid and "fps" in w[2]), None), 60); check("settings beside the program moved into config", (d / "config/game-folder.txt").is_file() and not (d / "game-folder.txt").exists()); check("a yes updates it, and the new one starts by itself", new and state(d)[0] == "new", (state(d), logs()[-1500:])); check("the old one has ended well", wait(lambda: p.poll() is not None, 15) and p.poll() == 0, p.poll())
        finally:
            for w in windows(d): user.PostMessageW(w[0], 0x10, 0, 0)
            if not wait(lambda: not windows(d), 15):
                for w in windows(d): subprocess.run(["taskkill", "/F", "/PID", str(w[1])], capture_output=True)
            if p.poll() is None: p.kill(); p.wait()
    else: print("left out: the window, there is no game here")
print("OK" if not bad else f"{len(bad)} wrong"); sys.exit(bool(bad))
