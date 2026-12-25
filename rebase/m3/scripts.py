"""Paczki skryptów media/Scripts*.fchunk: SCRR > SCRH (liczba), SCRC (spis), SCRS (bajtkod).

SCRC: rekordy 12 bajtów {u32 przesunięcie w SCRS, u64 skrót nazwy}. Każdy skrypt to zwykły
bajtkod Lua 5.1 ("LuaQ") z 32-bitowym float jako liczbą; w środku zapisana jest ścieżka źródła.
"""

import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "m2"))
import common  # noqa: E402
from dsfworld.formats.chnk import read_chunk  # noqa: E402

PREFIX = "r:\\resources\\luascripts\\"


def packages() -> list[str]:
    return sorted(p.stem for p in (common.GAME / "media").glob("Scripts*.fchunk"))


def read_package(name: str) -> list[tuple[str, bytes]]:
    """(ścieżka źródła małymi literami, bajtkod) w kolejności z pliku."""
    with (common.GAME / f"media/{name}.fchunk").open("rb") as f:
        root = next(e for e in read_chunk(f).entries if e.tag == "SCRR")
        part = {}
        for c in root.children:
            f.seek(c.offset)
            part[c.tag] = f.read(c.size)
    count = struct.unpack_from("<I", part["SCRH"], 4)[0]
    offsets = [struct.unpack_from("<I", part["SCRC"], 12 * i)[0] for i in range(count)]
    code, out = part["SCRS"], []
    for a, b in zip(offsets, [*offsets[1:], len(code)]):
        chunk = code[a:b]
        assert chunk[:4] == b"\x1bLua", f"{name}: brak LuaQ pod {a:#x}"
        size = struct.unpack_from("<I", chunk, 12)[0]
        path = chunk[16 : 16 + size - 1].decode("latin-1").lstrip("@").lower()
        out.append((path.removeprefix(PREFIX), chunk))
    return out


if __name__ == "__main__":
    for p in packages():
        items = read_package(p)
        print(f"{p}: {len(items)}")
        if len(sys.argv) > 1 and sys.argv[1] in p:
            for path, code in items:
                print("   ", path, len(code), code[4:12].hex(" "))
