"""Packages of scripts media/Scripts*.fchunk: SCRR > SCRH (count), SCRC (list), SCRS (bytecode).

    python scripts.py [package]     list of the packages, or of the scripts in one; unpacks all of them to out/bytecode/ (not in the repository: files of the game)

SCRC: records of 12 bytes {u32 offset in SCRS, u64 hash of the name}. Every script is plain Lua 5.1 bytecode ("LuaQ")
with 32-bit floats as numbers; the path of its source is written inside.
"""
import struct, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
from paths import ARCHIVE, GAME
from dsfworld.formats.chnk import read_chunk

OUT = HERE / "out"
PREFIX = "r:\\resources\\luascripts\\"


def packages(): return sorted(p.stem for p in (GAME / "media").glob("Scripts*.fchunk"))


def read_package(name):
    """[(path of the source in small letters, bytecode)] in the order of the file"""
    with (GAME / f"media/{name}.fchunk").open("rb") as f:
        part = {}
        for c in next(e for e in read_chunk(f).entries if e.tag == "SCRR").children: f.seek(c.offset); part[c.tag] = f.read(c.size)
    starts = [struct.unpack_from("<I", part["SCRC"], 12 * i)[0] for i in range(struct.unpack_from("<I", part["SCRH"], 4)[0])]
    code, out = part["SCRS"], []
    for a, b in zip(starts, [*starts[1:], len(code)]):
        chunk = code[a:b]; assert chunk[:4] == b"\x1bLua", f"{name}: no LuaQ at {a:#x}"
        path = chunk[16:16 + struct.unpack_from("<I", chunk, 12)[0] - 1].decode("latin-1").lstrip("@").lower()
        out.append((path.removeprefix(PREFIX), chunk))
    return out


def unpack():
    """out/bytecode/ and its index.tsv, read by host.lua"""
    root = OUT / "bytecode"; index = root / "index.tsv"
    if index.exists(): return
    lines = []
    for p in packages():
        (root / p).mkdir(parents=True, exist_ok=True)
        for i, (path, code) in enumerate(read_package(p)):
            (root / p / f"{i:03}.luac").write_bytes(code)
            lines.append(f"{p}\t{path.split(chr(92) * 2, 1)[-1]}\t{i:03}")  # source: "common\\\\gamelogic\\x.lua"; a double backslash means the root of the package
    index.write_text("\n".join(lines) + "\n", encoding="latin-1", newline="\n")


def cars():
    """out/cars.tsv: number and name of every car, read by world.lua"""
    if (OUT / "cars.tsv").exists(): return
    from dsfforza.formats import vehicles
    rows = {v.spool_id: v.vehc.name for v in vehicles.load(ARCHIVE)[0] if v.kind == 0}
    (OUT / "cars.tsv").write_text("".join(f"{i}\t{n}\n" for i, n in sorted(rows.items())), encoding="utf-8")


if __name__ == "__main__":
    unpack()
    for p in packages():
        items = read_package(p); print(f"{p}: {len(items)}")
        if len(sys.argv) > 1 and sys.argv[1] in p:
            for path, code in items: print("   ", path, len(code), code[4:12].hex(" "))
