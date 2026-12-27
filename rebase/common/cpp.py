"""32-bit programs and libraries, like the game: the compiler of Visual Studio (C++ tools) and the Windows SDK."""
import os, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

AT_GAME, ABOVE_GAME = 0x400000, 0x20000000  # base: where Driver.exe itself lies, and a place that leaves its addresses free
FLAGS = ("/nologo", "/std:c++20", "/O2", "/MT", "/EHsc", "/utf-8", "/W3", "/DUNICODE", "/DNOMINMAX", "/D_UNICODE", "/D_CRT_SECURE_NO_WARNINGS", f"/I{Path(__file__).parent}")


def newest(folder, pattern, what):
    found = sorted(Path(folder).glob(pattern))
    if not found: raise SystemExit(f"No {what} in {folder}.")
    return found[-1]


def tools():
    """(cl.exe, environment)"""
    vc = newest(Path(os.environ["ProgramFiles"]) / "Microsoft Visual Studio", "*/*/VC/Tools/MSVC/*", "C++ tools of Visual Studio")
    kits = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10"; sdk = newest(kits / "Include", "10.*/um/windows.h", "Windows SDK (winget install Microsoft.WindowsSDK.10.0.26100)").parents[1]
    env = {**os.environ, "INCLUDE": ";".join(map(str, (vc / "include", *(sdk / n for n in ("ucrt", "um", "shared"))))), "LIB": ";".join(map(str, (vc / "lib/x86", *(kits / "Lib" / sdk.name / n / "x86" for n in ("ucrt", "um")))))}
    return vc / "bin/Hostx64/x86/cl.exe", env


def build(out, *files, base=None, flags=(), source=None):
    """One program, or a library when the name does not end with .exe. files: sources and .lib; source: C++ text instead of a file"""
    out = Path(out); out.parent.mkdir(parents=True, exist_ok=True); cl, env = tools()
    with tempfile.TemporaryDirectory(prefix="dsf-build-", ignore_cleanup_errors=True) as tmp:
        if source: (text := Path(tmp) / f"{out.stem}.cpp").write_text(source, "utf-8"); files = (text, *files)
        link = ["/MACHINE:X86", "/INCREMENTAL:NO", f"/IMPLIB:{tmp}\\out.lib", *([f"/BASE:{base:#x}", "/DYNAMICBASE:NO"] if base else [])]
        p = subprocess.run([cl, *FLAGS, *flags, *([] if out.suffix == ".exe" else ["/LD"]), f"/Fo{tmp}\\", f"/Fe{out}", *files, "/link", *link], env=env, capture_output=True, text=True, errors="replace")
    if told := "\n".join(l for l in p.stdout.splitlines() if "error" in l or "warning" in l): print(told)
    if p.returncode: raise SystemExit(f"Compiling {out.name} failed.")


def build_all(*jobs):
    """Several at the same time: dictionaries with the arguments of build, `files` is a list"""
    with ThreadPoolExecutor() as pool: list(pool.map(lambda j: build(j.pop("out"), *j.pop("files"), **j), [dict(j) for j in jobs]))
