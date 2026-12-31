"""Every Direct3D call of the original, written down by apitrace (MIT, https://github.com/apitrace/apitrace): what is drawn, in which order, with which shaders and numbers.

  python draws.py record NAME [seconds]    starts the game (copy of the saves, no sound), goes into the city, records so many seconds there (3) and closes the game. About a minute, 300 MB
  python draws.py show NAME [FRAME]        the frame as a list: each target with its draws, shaders and textures; without a number the last whole one.
  python draws.py picture NAME [FRAME]     the frame as a picture, drawn again from the recording without the game, about 20 s
  python draws.py after NAME CALL [CALL]   what lies in the target after these draws (numbers from calls), as pictures
  python draws.py calls NAME FROM TO       the calls themselves with all their numbers (the shaders as assembler where they are made)

The game starts itself a second time through Ubisoft's launcher, so apitrace cannot simply start it: the second process is held at its first instruction until apitrace is in it. The recording never goes into the game's folder.
apitrace: unpack apitrace-*-win32.7z into %USERPROFILE%/apitrace (or DSF_APITRACE). Its own player (d3dretrace, 15.0.1) falls when the game's film writes into textures it locked long before, so these writes are left out: the film itself stays black or old in the pictures.
Recordings lie in out/draws: they hold the game's textures and shaders, never publish them.
"""
import ctypes, os, re, subprocess, sys, time
from collections import Counter
from pathlib import Path

import psutil
HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import bridge, game
from paths import EXE

OUT = HERE / "out/draws"; HOME = Path(os.environ.get("DSF_APITRACE") or Path.home() / "apitrace")
k32 = ctypes.WinDLL("kernel32"); ptr, size = ctypes.c_void_p, ctypes.c_size_t; k32.OpenProcess.restype = ptr; k32.OpenProcess.argtypes = ctypes.c_uint32, ctypes.c_int, ctypes.c_uint32
k32.VirtualProtectEx.argtypes = ptr, ptr, size, ctypes.c_uint32, ptr; k32.ReadProcessMemory.argtypes = k32.WriteProcessMemory.argtypes = ptr, ptr, ptr, size, ptr; k32.FlushInstructionCache.argtypes = ptr, ptr, size; k32.CloseHandle.argtypes = ptr,


def tool(name, bits=32):
    found = sorted(HOME.glob(f"apitrace-*-win{bits}/{name}"))
    if not found: raise ValueError(f"{name} is not in {HOME}: unpack apitrace-*-win{bits}.7z there")
    return found[-1]


class Held:
    """A new process that turns in a circle at its first instruction: Windows has loaded its libraries, the program itself has done nothing yet. (One that is stopped at its birth holds the lock of the loader, and nothing can get in)"""
    def __init__(self, pid, exe):
        import pefile
        h = pefile.PE(exe, fast_load=True).OPTIONAL_HEADER; self.at = h.ImageBase + h.AddressOfEntryPoint; self.h = k32.OpenProcess(0x1F0FFF, False, pid); self.was = ctypes.create_string_buffer(2)
        if not self.h or not k32.ReadProcessMemory(self.h, self.at, self.was, 2, None) or not self.put(b"\xEB\xFE"): raise OSError(f"process {pid} cannot be held")

    def put(self, b): old = ctypes.c_uint32(); return k32.VirtualProtectEx(self.h, self.at, 2, 0x40, ctypes.byref(old)) and k32.WriteProcessMemory(self.h, self.at, b, 2, None) and k32.FlushInstructionCache(self.h, self.at, 2)
    def go(self): self.put(self.was.raw); k32.CloseHandle(self.h)


def tell_file(pid, file):
    """apitrace asks the program's environment where to write"""
    import frida
    s = frida.attach(pid); c = s.create_script("""const k = Process.getModuleByName('kernel32.dll'), set = new NativeFunction(k.getExportByName('SetEnvironmentVariableA'), 'int', ['pointer', 'pointer'], 'stdcall');
        const name = Memory.allocUtf8String('TRACE_FILE'), value = Memory.allocUtf8String(%r); rpc.exports = {go: () => set(name, value)};""" % Path(file).as_posix()); c.load()
    if not c.exports_sync.go(): raise OSError("the game does not take the name of the recording")
    s.detach()


def record(name, seconds=3., say=print):
    file = OUT / f"{name}.trace"; OUT.mkdir(parents=True, exist_ok=True); inject, wrapper = tool("bin/inject.exe"), tool("lib/wrappers/d3d9.dll")
    if not file.as_posix().isascii(): raise ValueError("the path of the recording may only have English letters")
    if game.running(): raise ValueError("the game runs already: it can only be recorded from its start")
    file.unlink(missing_ok=True); [file.with_suffix(x).unlink(missing_ok=True) for x in (".frames", ".left")]; say(f"copy of the saves: {game.start('before-draws')}"); end = time.time() + 60; first = None; helper = None
    try:
        while helper is None:
            if time.time() > end: raise OSError("the game did not start its second process in 60 s")
            for _, pid in game.processes():
                if first in (None, pid): first = pid; continue
                held = Held(pid, EXE)
                try:
                    time.sleep(.4); tell_file(pid, file); helper = subprocess.Popen([inject, "-D", wrapper, str(pid)], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)  # it waits for a key, then it would take apitrace out again: so its input stays open
                    until = time.time() + 10
                    while not game.has_library(pid, "injectee_iat.dll"):
                        if time.time() > until or helper.poll() is not None: raise OSError("apitrace did not get into the game")
                        time.sleep(.05)
                    time.sleep(.3)
                finally: held.go()
                break
            time.sleep(.01)
        bridge.enter(60, say); time.sleep(seconds)
    finally:
        say(game.stop())
        if helper: helper.kill()
    if not file.is_file() or file.stat().st_size < 1e6: raise OSError("nothing was recorded")
    say(f"{file}: {file.stat().st_size / 1e6:.0f} MB"); return file


def dump(file, *calls, only=None):
    p = subprocess.Popen([tool("bin/apitrace.exe", 64), "dump", "--color=never", *([f"--calls={calls[0]}-{calls[1]}"] if calls else []), *([f"--grep={only}"] if only else []), file], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8", errors="replace")
    with p.stdout as f: yield from f


def frames(file):
    """Numbers of the calls at which the frames end"""
    kept = file.with_suffix(".frames")
    if not kept.is_file(): kept.write_text("\n".join(l.split(" ", 1)[0] for l in dump(file, only="Present") if "IDirect3DDevice9::Present(" in l), "utf-8")
    return [int(x) for x in kept.read_text("utf-8").split()]


def listed(lines):
    """A frame as text: one line for every stretch of draws into the same target"""
    out, target, shader, textures, draws, triangles, pairs, first = [], "?", {}, {}, 0, 0, Counter(), None
    def close():
        if draws: out.append(f"{first:>8}  target {target}: {draws} draws, {triangles} triangles, {len(pairs)} pairs of shaders, most {'/'.join(pairs.most_common(1)[0][0])}, textures at the end {' '.join(textures[k] for k in sorted(textures)) or '-'}")
    for l in lines:
        m = re.match(r"(\d+) (?:IDirect3DDevice9::)(\w+)\((.*)", l)
        if not m: continue
        n, call, rest = int(m[1]), m[2], m[3]; arg = lambda k: (re.search(rf"\b{k} = (\w+)", rest) or [0, "?"])[1]
        if call == "SetRenderTarget" and arg("RenderTargetIndex") == "0" and arg("pRenderTarget") != target: close(); target, draws, triangles, pairs, first = arg("pRenderTarget"), 0, 0, Counter(), None
        elif call in ("SetVertexShader", "SetPixelShader"): shader[call] = arg("pShader")
        elif call == "SetTexture":
            if (t := arg("pTexture")) in ("NULL", "0x0"): textures.pop(int(arg("Stage")), None)
            else: textures[int(arg("Stage"))] = t
        elif call.startswith("Draw"): draws += 1; triangles += int(arg("primCount") if arg("primCount") != "?" else arg("PrimitiveCount")); pairs[shader.get("SetVertexShader", "-"), shader.get("SetPixelShader", "-")] += 1; first = first or n
    close(); return out


def unlocked(lines):
    """Numbers of the writes into a surface that is given back without having been locked since the game asked for it (another one may have had its address before)"""
    locked, last = set(), None
    for l in lines:
        if m := re.match(r"(\d+) memcpy\(", l): last = m[1]; continue
        if m := re.search(r"::GetSurfaceLevel\(.*ppSurfaceLevel = &(\w+)", l): locked.discard(m[1]); continue
        if not (m := re.match(r"\d+ IDirect3DSurface9::(LockRect|UnlockRect)\(this = (\w+)", l)): last = None; continue
        if m[1] == "LockRect": locked.add(m[2])
        elif m[2] in locked: locked.discard(m[2])
        elif last: yield last
        last = None


def pictures(file, calls):
    """The target after each of these calls, as files"""
    to = OUT / file.stem; to.mkdir(exist_ok=True); left = file.with_suffix(".left")
    if not left.is_file(): left.write_text("\n".join(unlocked(dump(file, only="Lock|Unlock|memcpy|GetSurfaceLevel"))), "utf-8")
    made = [to / f"{c:010}.png" for c in calls]; [p.unlink(missing_ok=True) for p in made]; ignore = [f"--ignore-calls=@{left}"] if left.stat().st_size else []
    r = subprocess.run([tool("bin/d3dretrace.exe", 64), "--headless", *ignore, f"--snapshot-prefix={to.as_posix()}/", f"--snapshot={','.join(map(str, calls))}", file], capture_output=True, text=True, errors="replace", timeout=300)
    if r.returncode or not all(p.is_file() for p in made): raise OSError(f"the player ended with {r.returncode}, pictures {sum(p.is_file() for p in made)} of {len(made)}: {r.stderr[-600:]}")
    return made


def main(a):
    what, file = a[0] if a else "", OUT / f"{a[1]}.trace" if len(a) > 1 else None
    if what == "record" and file: record(a[1], float(a[2]) if len(a) > 2 else 3.); return
    if what not in ("show", "picture", "after", "calls") or not file or what == "calls" and len(a) != 4 or what == "after" and len(a) < 3: raise SystemExit(__doc__)
    if not file.is_file(): raise ValueError(f"no recording {a[1]}; there are: {', '.join(p.stem for p in OUT.glob('*.trace')) or 'none'}")
    if what == "calls": sys.stdout.writelines(dump(file, int(a[2]), int(a[3]))); return
    if what == "after": print(*pictures(file, [int(x) for x in a[2:]]), sep="\n"); return
    ends = frames(file); n = int(a[2]) if len(a) > 2 else len(ends) - 2
    if not 0 < n < len(ends): raise ValueError(f"frames 1 to {len(ends) - 1}")
    if what == "picture": print(*pictures(file, [ends[n]])); return
    print(f"frame {n} of {len(ends)}: calls {ends[n - 1] + 1} to {ends[n]}", *listed(dump(file, ends[n - 1] + 1, ends[n])), sep="\n")


if __name__ == "__main__":
    try: main(sys.argv[1:])
    except (ValueError, OSError) as e: raise SystemExit(str(e))
