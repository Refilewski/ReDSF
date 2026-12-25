"""Asembler fragmentu Driver.exe przez dumpbin z Visual Studio (gra tylko do odczytu).
python asm.py 0x8C0DF0 [koniec albo +dlugosc]"""
import glob, os, re, subprocess, sys
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXE = os.path.join(ROOT, "Driver San Francisco", "Driver.exe")

def dumpbin():
    vs = os.path.join(os.environ["ProgramFiles(x86)"], "Microsoft Visual Studio", "Installer", "vswhere.exe")
    base = subprocess.run([vs, "-latest", "-products", "*", "-property", "installationPath"], capture_output=True, text=True).stdout.strip()
    return sorted(glob.glob(base + r"\VC\Tools\MSVC\*\bin\Hostx64\x86\dumpbin.exe"))[-1]

def dis(start, end):
    out = subprocess.run([dumpbin(), "/nologo", "/disasm:nobytes", f"/range:0x{start:X},0x{end:X}", EXE], capture_output=True, text=True, errors="replace").stdout
    return [l.strip() for l in out.splitlines() if re.match(r"\s+[0-9A-F]{8}:", l)]

if __name__ == "__main__":
    a = int(sys.argv[1], 0)
    e = sys.argv[2] if len(sys.argv) > 2 else "+0x400"
    print("\n".join(dis(a, a + int(e[1:], 0) if e[0] == "+" else int(e, 0))))
