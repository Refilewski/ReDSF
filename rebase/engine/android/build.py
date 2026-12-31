"""Makes ReDSF.apk: the engine for a phone with the game's files inside. It holds your own copy of the game, so it is only for you and is never given away.

    python android/build.py OUT.apk [--game FOLDER] [--extra FOLDER] [--no-cargo]

Needs: the Android SDK in ANDROID_HOME (platforms;android-36, build-tools, ndk), Java, `rustup target add aarch64-linux-android x86_64-linux-android`.
--extra: libraries for the phone that are not built here, as in PARTS below; without them the driver of the phone draws, which has to know Vulkan 1.3.
The key that signs it is made once and kept in ~/.android/redsf.keystore: an APK signed with another key does not install over this one.
"""
import argparse, os, shutil, struct, subprocess, sys, tempfile, time, zipfile, zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent; ENGINE = HERE.parent
SDK = Path(os.environ.get("ANDROID_HOME", "C:/Android/Sdk")); NDK = max((SDK / "ndk").iterdir()); TOOLS = max((SDK / "build-tools").iterdir()); JAR = max((SDK / "platforms").glob("android-*"), key=lambda p: float(p.name[8:])) / "android.jar"
HOST = {"win32": "windows-x86_64", "darwin": "darwin-x86_64"}.get(sys.platform, "linux-x86_64"); BIN = NDK / "toolchains/llvm/prebuilt" / HOST / "bin"; LEAST = 33
KINDS = {"arm64-v8a": "aarch64", "x86_64": "x86_64"}  # the second one is for the emulator
# Turnip (Mesa, MIT) and libadrenotools (BSD-2-Clause) with its two hooks: Adreno needs them, see docs/SYSTEMS.md, "ReDSF as an app for Android"
PARTS = ["libvulkan_freedreno.so", "libadrenotools.so", "libhook_impl.so", "libmain_hook.so"]
# What the engine reads. Films of the game are not among it
GAME = ["Driver.exe", "gameconfig.txt", "Install/san_francisco.dngc", "Install/MegaMesh.sp", "Install/dngvehicles.sp", "Install/skies.sp", "Install/character_global.fchunk", "Install/Challenges.sp", "Install/cutscenes.sp", "Install/WWiseAmbient.sp",
        *(f"media/{n}.fchunk" for n in ("Fonts", "GUI_SinglePlayer", "GUI_FrontEnd", "GUI_Permanent", "ScriptsLuaScripts", "SfxMisc", "SfxParticles", "san_franciscoAI", "WWiseCollisions", "NonCityGadgets")), "media/InputControlSet1.txt", "media/InputControlSet2.txt",
        *(f"Locale/{n}/global.fchunk" for n in ("English", "French", "German", "Italian", "Spanish", "Polish")), "media/WWiseDefault.pck"]
# How a phone begins; afterwards the menu decides
OWN = {"graphics.txt": "look=original\n[original]\nlevel=potato\n[console]\nlevel=potato\n[modern2]\nlevel=potato\n"}


def run(*a, **k):
    r = subprocess.run([str(x) for x in a], capture_output=True, text=True, encoding="utf-8", errors="replace", **k)
    if r.returncode: sys.exit(f"{Path(str(a[0])).name} failed:\n{(r.stdout + r.stderr)[-4000:]}")
    return r.stdout


def tool(name): return TOOLS / (name + (".bat" if sys.platform == "win32" and (TOOLS / (name + ".bat")).exists() else ".exe" if sys.platform == "win32" else ""))


def compiler(cpu):
    t = f"{cpu}-linux-android"; cc = BIN / (f"{t}{LEAST}-clang" + (".cmd" if sys.platform == "win32" else "")); u = t.replace("-", "_"); cxx = str(cc).replace("-clang", "-clang++")
    return {f"CC_{u}": str(cc), f"CXX_{u}": cxx, f"AR_{u}": str(BIN / ("llvm-ar" + (".exe" if sys.platform == "win32" else ""))), f"CARGO_TARGET_{u.upper()}_LINKER": str(cc)}


def engines():
    """All kinds in one go: cargo shares the processor among them"""
    env = {**os.environ, "CARGO_INCREMENTAL": "0"}; [env.update(compiler(c)) for c in KINDS.values()]
    run("cargo", "build", "--release", "--manifest-path", HERE / "Cargo.toml", *(x for c in KINDS.values() for x in ("--target", f"{c}-linux-android")), env=env)


class Zip:
    """Python's own zipfile turns to ZIP64 above 2 GB, and Android does not read that. Up to 4 GB the old way is enough. Nothing is compressed that is read in its place."""
    def __init__(self, path): self.f = open(path, "wb"); self.all = []

    def add(self, name, source, step=4, small=False):
        n = name.encode(); at = self.f.tell(); data = source if isinstance(source, bytes) else None; size = len(data) if data is not None else source.stat().st_size; pad = -(at + 30 + len(n)) % step; how = 0; packed = size
        if small: c = zlib.compressobj(9, zlib.DEFLATED, -15); crc = zlib.crc32(data); data = c.compress(data) + c.flush(); how, packed, pad = 8, len(data), 0
        head = lambda crc: struct.pack("<HHHHHIIIHH", 20, 0x800, how, 0, 0x5A21, crc, packed, size, len(n), pad)
        self.f.write(b"PK\3\4" + head(crc if small else 0) + n + bytes(pad))
        if data is not None: self.f.write(data); crc = crc if small else zlib.crc32(data)
        else:
            crc = 0
            with open(source, "rb") as f:
                while b := f.read(1 << 24): crc = zlib.crc32(b, crc); self.f.write(b)
        end = self.f.tell(); self.f.seek(at + 4); self.f.write(head(crc)); self.f.seek(end); self.all.append((n, how, crc, packed, size, at))

    def close(self):
        at = self.f.tell(); assert at < 1 << 32, "4 GB is the most an APK can be"
        for n, how, crc, packed, size, start in self.all: self.f.write(b"PK\1\2" + struct.pack("<HHHHHHIIIHHHHHII", 20, 20, 0x800, how, 0, 0x5A21, crc, packed, size, len(n), 0, 0, 0, 0, 0, start) + n)
        self.f.write(b"PK\5\6" + struct.pack("<HHHHIIH", 0, 0, len(self.all), len(self.all), self.f.tell() - at, at, 0)); self.f.close()


def main():
    p = argparse.ArgumentParser(); p.add_argument("out", type=Path); p.add_argument("--game", type=Path, default=Path(os.environ.get("DSF_GAME_DIR", ENGINE.parents[1] / "Driver San Francisco"))); p.add_argument("--extra", type=Path); p.add_argument("--no-cargo", action="store_true"); a = p.parse_args(); began = time.time()
    kept = a.game / "_backup/oryginal-mapy/san_francisco.dngc"; files = [(n, kept if n.endswith(".dngc") and kept.is_file() else a.game / n) for n in GAME]; gone = [n for n, f in files if not f.is_file()]
    if gone: sys.exit(f"{a.game} lacks: {', '.join(gone)}")
    if a.out.resolve().is_relative_to(ENGINE.parents[1]): sys.exit("An APK with the game's files does not belong into the repository: choose a folder outside it")
    if not a.no_cargo: engines()
    with tempfile.TemporaryDirectory() as t:
        t = Path(t); (t / "res/drawable").mkdir(parents=True); shutil.copytree(HERE / "res", t / "res", dirs_exist_ok=True); shutil.copy(ENGINE.parents[1] / "docs/icon.png", t / "res/drawable/icon.png"); version = next(l.split('"')[1] for l in (ENGINE / "Cargo.toml").read_text(encoding="utf-8").splitlines() if l.startswith("version"))
        run("javac", "--release", "17", "-Xlint:-options", "-cp", JAR, "-d", t / "classes", *HERE.glob("java/**/*.java")); run(tool("d8"), "--release", "--min-api", LEAST, "--lib", JAR, "--output", t, *(t / "classes").rglob("*.class"))
        run(tool("aapt2"), "compile", "--dir", t / "res", "-o", t / "res.zip"); run(tool("aapt2"), "link", "-I", JAR, "--manifest", HERE / "AndroidManifest.xml", "--version-code", int(time.time() // 60 - 29_000_000), "--version-name", version, "-o", t / "linked.zip", t / "res.zip"); linked = zipfile.ZipFile(t / "linked.zip")
        z = Zip(t / "plain.apk"); z.add("AndroidManifest.xml", linked.read("AndroidManifest.xml"), small=True); z.add("resources.arsc", linked.read("resources.arsc")); z.add("classes.dex", t / "classes.dex")
        for n in linked.namelist():
            if n.startswith("res/"): z.add(n, linked.read(n))
        linked.close()
        for kind, cpu in KINDS.items():
            slim = t / f"{kind}.so"  # the names of the functions stay, for the log after a crash
            run(BIN / ("llvm-strip" + (".exe" if sys.platform == "win32" else "")), "--strip-debug", "-o", slim, HERE / f"target/{cpu}-linux-android/release/libredsf.so"); libs = [("libredsf.so", slim), ("libc++_shared.so", BIN.parent / f"sysroot/usr/lib/{cpu}-linux-android/libc++_shared.so")]
            if kind == "arm64-v8a" and a.extra: libs += [(n, a.extra / n) for n in PARTS]
            for n, f in libs: z.add(f"lib/{kind}/{n}", f.read_bytes(), small=True)
        for n, text in OWN.items(): z.add(f"assets/game/own/{n}", text.encode())
        for f in sorted((ENGINE / "target/release").glob("car-colours-*.png")): z.add(f"assets/game/own/{f.name}", f)
        for n, f in files: z.add(f"assets/game/{n}", f, 4096)
        z.close(); key = Path.home() / ".android/redsf.keystore"; word = "android"  # only so that it is no empty one: a key for the user's own phone protects nothing
        if not key.exists(): key.parent.mkdir(exist_ok=True); run("keytool", "-genkeypair", "-keystore", key, "-storepass", word, "-keypass", word, "-alias", "redsf", "-keyalg", "RSA", "-keysize", "2048", "-validity", "20000", "-dname", "CN=ReDSF")
        a.out.parent.mkdir(parents=True, exist_ok=True); run(tool("apksigner"), "sign", "--ks", key, "--ks-pass", f"pass:{word}", "--min-sdk-version", LEAST, "--alignment-preserved", "true", "--v4-signing-enabled", "false", "--out", a.out, t / "plain.apk")
    print(f"{a.out}: {a.out.stat().st_size >> 20} MB, version {version}, {time.time() - began:.0f} s"); print(run(tool("apksigner"), "verify", "--min-sdk-version", LEAST, "-v", a.out).splitlines()[0])


if __name__ == "__main__": main()
