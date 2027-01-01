"""For check_window.py and check_telemetry.py: finds the window of a program that runs beside the screen and sends keys and mouse only to it; stand-ins for Discord and for our server."""
import _winapi, ctypes, http.server, json, struct, threading, time
from ctypes import wintypes

user = ctypes.windll.user32; user.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))  # otherwise Windows scales the places of the clicks
user.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, ctypes.c_size_t, ctypes.c_ssize_t)
UP, DOWN, LEFT, RIGHT, ENTER, ESC, F2, W, B, E, Z, SPACE, SHIFT, CTRL, ALT, M, TAB = 0x148, 0x150, 0x14B, 0x14D, 0x1C, 0x01, 0x3C, 0x11, 0x30, 0x12, 0x2C, 0x39, 0x2A, 0x1D, 0x38, 0x32, 0x0F
MAIN = ["Resume", "Shift", "Repair the car", "Back to start", "Cars", "Garages", "Places", "Dares", "Weather and traffic", "Photo and film", "Settings", "Mods", "About", "Exit"]  # the menu while driving
SETTINGS = ["Graphics", "Resolution and window", "Sound and music", "Controls", "View and instruments", "Language"]
bad = []


def check(what, ok, seen=""): print(f"{'ok    ' if ok else 'WRONG '} {what} {'' if ok else seen}", flush=True); ok or bad.append(what)


def window(pid):
    found = []; kind = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def see(h, _):
        p = wintypes.DWORD(); user.GetWindowThreadProcessId(h, ctypes.byref(p)); name = ctypes.create_unicode_buffer(64); user.GetClassNameW(h, name, 64)
        if p.value == pid and name.value == "dsf": found.append(h)
        return True
    user.EnumWindows(kind(see), 0); return found[0] if found else None


def title(h): t = ctypes.create_unicode_buffer(400); user.GetWindowTextW(h, t, 400); return t.value


def press(h, *keys, hold=.03):
    for k in keys:
        l = (k & 0xFF) << 16 | (k >> 8 & 1) << 24 | 1; user.PostMessageW(h, 0x100, 0, l); time.sleep(hold); user.PostMessageW(h, 0x101, 0, l | 3 << 30); time.sleep(.05)


def menu(h, row):
    """Opens a page from the city; a page of the settings needs one ESC more on the way back"""
    press(h, ESC, *[DOWN] * MAIN.index("Settings" if row in SETTINGS else row), ENTER)
    if row in SETTINGS: press(h, *[DOWN] * SETTINGS.index(row), ENTER)
    time.sleep(.2)


def click(h, x, y): at = y << 16 | x; user.PostMessageW(h, 0x200, 0, at); user.PostMessageW(h, 0x201, 1, at); user.PostMessageW(h, 0x202, 0, at); time.sleep(.15)


def point(h, x, y): user.PostMessageW(h, 0x200, 0, y << 16 | x); time.sleep(.15)


def discord(name, got):
    """Stands for Discord: takes the messages of the program and answers each"""
    pipe = _winapi.CreateNamedPipe(rf"\\.\pipe\{name}0", _winapi.PIPE_ACCESS_DUPLEX, _winapi.PIPE_WAIT, 1, 65536, 65536, 0, _winapi.NULL); _winapi.ConnectNamedPipe(pipe, overlapped=False)
    try:
        while True:
            kind, size = struct.unpack("<II", _winapi.ReadFile(pipe, 8)[0]); got.append((kind, json.loads(_winapi.ReadFile(pipe, size)[0]))); a = b'{"cmd":"DISPATCH","evt":"READY"}'; _winapi.WriteFile(pipe, struct.pack("<II", 1, len(a)) + a)
    except OSError: pass  # the program has ended


def author(got):
    """Stands for the server that takes crash reports and numbers (../telemetry/worker.mjs)"""
    class Take(http.server.BaseHTTPRequestHandler):
        def do_POST(self): got.append(json.loads(self.rfile.read(int(self.headers["Content-Length"])))); self.send_response(200); self.send_header("Content-Length", "0"); self.end_headers()
        def log_message(self, *_): pass
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Take); threading.Thread(target=s.serve_forever, daemon=True).start(); return f"http://127.0.0.1:{s.server_port}/"


def until(what, seconds=10):
    end = time.time() + seconds
    while time.time() < end and not what(): time.sleep(.1)
    return what()
