"""Makes the files for a release on GitHub: python rebase/release.py -> rebase/engine/target/ReDSF-<version>-windows-x64.zip

The program, SDL3.dll for pads, NRD.dll and nvngx_dlss.dll with NVIDIA's licence, a note, our licence (LICENSE.md) and those of others. The version is in engine/Cargo.toml (and Cargo.lock). A small release after 0.1.2 is 0.1.2-r1, tag v0.1.2-r1, title "ReDSF 0.1.2 r1"; not "+r1", which the telemetry server refuses.
--others FOLDER: also packs the programs for other systems that GitHub built (gh run download RUN -D FOLDER; see .github/workflows/build.yml).
It stops when anything of the game or of this computer would get inside.
"""
import argparse, hashlib, io, json, re, subprocess, sys, tarfile, zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent; ENGINE = HERE / "engine"; EXE = ENGINE / "target/public/release/ReDSF.exe"; SDL = ENGINE / "third_party/SDL3"; NRD = ENGINE / "nr/NRD.dll"; DLSS = ENGINE / "nr/sdk/nvngx_dlss.dll"; NVIDIA = [ENGINE / f"nr/sdk/{n} licence.txt" for n in ("DLSS", "NRD")]
# 310.9.16 from github.com/NVIDIA/DLSS, tag v310.9.16, lib/Windows_x86_64/rel; never the one from the folder dev
DLSS_SUM = "d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e"
NOTE = """ReDSF {v} (ReDriver San Francisco), {system}
A fan-made engine for the PC version of Driver: San Francisco (1.04). Not connected with Ubisoft.

This is an early version: much is missing, and most of what is new in it has only been tested by programs. {state}

You need your own copy of the game: none of it is in this file.
{steps}
Another folder later: Esc, About, "Choose the folder of the game".

{needs}
Only the beginning of the story is there: three missions and some activities.
ReDSF asks once whether it may send crash reports and a few numbers to its author. Without a yes it sends nothing; later: Esc, About.
At a start it asks GitHub whether there is a newer version, and downloads it only after a yes. Off: Esc, About, "Look for new versions".
For your own use only: do not publish it, sell it or use its code for something else (ReDSF-LICENCE.txt).
When something is wrong: the folder "logs" beside the program has a file for every start.
"""
STEPS = """1. Put all files in a folder of their own, for example {place}. ReDSF keeps its settings there.
2. Start {name}. If it does not find the game, choose the folder with Driver.exe{by}. ReDSF only reads it and changes nothing in it.
3. Enter: drive. Esc: menu (style, quality, cars, places, keys)."""
WINDOWS = "Needs Windows 10 or 11 (64-bit) and a graphics card with Vulkan 1.2 or newer and a new driver. The Modern style also needs ray tracing.{more}\nWindows may warn that it does not know the program: it is not signed."
LINUX = "Needs a system from 2022 or later (glibc 2.35) and a graphics driver with Vulkan 1.2 or newer and libxkbcommon (X11: also libxkbcommon-x11). The Modern style also needs ray tracing. Pads and sound need SDL3 (libsdl3), the window for choosing a folder needs a desktop portal."
SYSTEMS = { # folder of GitHub: system, Rust's name of it, what is known, how to start, what it needs
    "windows-x64": ("Windows x64", "x86_64-pc-windows-msvc", "It was made and tried on a Radeon RX 9070; 0.1.3 also ran on a GeForce RTX 4080.", STEPS.format(place="C:\\Games\\ReDSF", name="ReDSF.exe", by=""), WINDOWS.format(more="""

nvngx_dlss.dll is NVIDIA's DLSS, for GeForce RTX, not tried by us: choose it under Graphics, Anti-aliasing. ReDSF runs without the file too.
NRD.dll is NVIDIA's denoiser, for Custom, Advanced. It is off, and ReDSF runs without the file too. This software contains NVIDIA DLSS and NVIDIA RTX NRD; the licence is in NVIDIA-LICENCE.txt.""")),
    "windows-arm64": ("Windows ARM64", "aarch64-pc-windows-msvc", "It was built on a computer with an ordinary processor, so nobody has started it yet. Please say whether it works. Pads need an SDL3.dll for ARM64 beside it (github.com/libsdl-org/SDL).", STEPS.format(place="C:\\Games\\ReDSF", name="ReDSF.exe", by=""), WINDOWS.format(more="")),
    "linux-x64": ("Linux x64", "x86_64-unknown-linux-gnu", "0.1.3 ran on a laptop with an Intel HD Graphics 630; otherwise it was only tried in Debian under WSL. Please say whether it works.", STEPS.format(place="~/ReDSF", name="./ReDSF", by=", or set DSF_GAME_DIR to it"), LINUX),
    "linux-arm64": ("Linux ARM64", "aarch64-unknown-linux-gnu", "It was built on GitHub's machines and passes the tests there that need no game, but nobody has driven with it yet. Please say whether it works.", STEPS.format(place="~/ReDSF", name="./ReDSF", by=", or set DSF_GAME_DIR to it"), LINUX)}


def version(): return re.search(r'(?m)^version = "([^"]+)"', (ENGINE / "Cargo.toml").read_text("utf8"))[1]


def crates(target):
    """The licences of everything from crates.io that is built in, each text once"""
    tree = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target], cwd=ENGINE, check=True, capture_output=True, text=True, encoding="utf8").stdout); texts, names = {}, []
    kinds = {n["id"]: [d["pkg"] for d in n["deps"] if any(k["kind"] is None for k in d["dep_kinds"])] for n in tree["resolve"]["nodes"]}; root = tree["resolve"]["root"]; used, todo = set(), [root]
    while todo:
        if (p := todo.pop()) not in used: used.add(p); todo += kinds[p]
    used |= {p["id"] for p in tree["packages"] if p["name"].startswith("luau0-src")}  # only a tool of the build for cargo, but Luau itself lies in it and is built in
    for p in sorted((p for p in tree["packages"] if p["id"] in used and p["id"] != root), key=lambda p: p["name"]):
        name = f"{p['name']} {p['version']}"; names.append(f"{name} ({p['license']})")
        for f in sorted(Path(p["manifest_path"]).parent.glob("*")):
            if f.is_file() and re.match(r"(?i)(licen[cs]e|copying|copyright|notice)", f.name): texts.setdefault(f.read_text("utf8", "replace").replace("\r", "").strip(), []).append(name)
    return "Libraries from crates.io, built in\n\n" + "\n".join(names) + "".join(f"\n\n---- {', '.join(dict.fromkeys(n))}\n\n{t}" for t, n in texts.items())


def licences(target, sdl):
    own = "\n\n".join(f"{n}\nused for {w}\n\n{(HERE / 'lib' / d / 'LICENSE').read_text('utf8').strip()}" for n, w, d in (("driversf-forza, github.com/xob0t/driversf-forza", "reading the cars", "driversf-forza"), ("worldlod from dsf-enhanced, github.com/xob0t/dsf-enhanced", "reading the city", "worldlod")))
    return (own + ("\n\nSDL3, github.com/libsdl-org/SDL\nused for pads\n\n" + (SDL / "LICENSE.txt").read_text("utf8").strip() if sdl else "") + "\n\n" + crates(target) + "\n").replace("\r", "")


def checked(f):
    data = f.read_bytes()
    for what in (Path.home().name.encode(), str(HERE.parents[1].name).encode()):
        if what in data or what.decode().encode("utf-16-le") in data: sys.exit(f"{f} has a trace of this computer in it: {what.decode()}")
    if len(data) > 60 << 20: sys.exit(f"{f} is too large ({len(data) >> 20} MB): are files of the game inside?")
    return data


def dlss():
    data = checked(DLSS)
    if hashlib.sha256(data).hexdigest() != DLSS_SUM: sys.exit(f"{DLSS} is not the file that was checked")
    return data


def pack(key, files):
    """files: name in the package, content"""
    system, target, state, steps, needs = SYSTEMS[key]; v = version(); files = [*files, ("README.txt", NOTE.format(v=v, system=system, state=state, steps=steps, needs=needs).encode()), ("ReDSF-LICENCE.txt", (HERE / "LICENSE.md").read_bytes()), ("LICENCES.txt", licences(target, any(n == "SDL3.dll" for n, _ in files)).encode())]
    if key.startswith("windows"):
        out = ENGINE / f"target/ReDSF-{v}-{key}.zip"
        with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for n, d in files: z.writestr(n, d.replace(b"\r", b"").replace(b"\n", b"\r\n") if n.endswith(".txt") else d)
    else:
        out = ENGINE / f"target/ReDSF-{v}-{key}.tar.gz"
        with tarfile.open(out, "w:gz") as z:
            for n, d in files: i = tarfile.TarInfo(f"ReDSF/{n}"); i.size = len(d); i.mode = 0o755 if n == "ReDSF" else 0o644; z.addfile(i, io.BytesIO(d))
    print(f"{out}\n  {out.stat().st_size / 1e6:.1f} MB: {', '.join(n for n, _ in files)}")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); a.add_argument("--others", type=Path); a = a.parse_args()
    subprocess.run(["pwsh", "-NoProfile", "-File", str(ENGINE / "build.ps1"), "-Public"], check=True)
    pack("windows-x64", [("ReDSF.exe", checked(EXE)), ("mod.bat", (HERE / "sdk/mod.bat").read_bytes()), ("SDL3.dll", (SDL / "SDL3.dll").read_bytes()), ("NRD.dll", checked(NRD)), ("nvngx_dlss.dll", dlss()), ("NVIDIA-LICENCE.txt", b"\n\n\n".join(f.stem.encode() + b"\n\n" + f.read_bytes() for f in NVIDIA))])
    for key in SYSTEMS:
        if a.others and key != "windows-x64" and (d := a.others / key).is_dir(): f = d / ("ReDSF.exe" if key.startswith("windows") else "ReDSF"); pack(key, [(f.name, checked(f))])


if __name__ == "__main__": main()
