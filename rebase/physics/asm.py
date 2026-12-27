"""Assembly of a part of Driver.exe, read with Capstone: python asm.py 0x8C0DF0 [end or +length]

Behind a ; stands what the code reads from the file: a constant (= 0.5) or a text (= "..."). "variable": the value is known only in the running game (x32dbg).
"""
import functools, struct, sys
from pathlib import Path
import capstone, pefile
from capstone import x86
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "common"))
from paths import EXE

WRITE, RUN = 0x80000000, 0x20000000  # flags of a section


@functools.cache
def sections():
    """[(first address, bytes in the file, size in memory, flags)]"""
    pe = pefile.PE(EXE, fast_load=True); base = pe.OPTIONAL_HEADER.ImageBase
    return [(base + s.VirtualAddress, s.get_data(), max(s.Misc_VirtualSize, s.SizeOfRawData), s.Characteristics) for s in pe.sections]


def find(a): return next(((data, a - at, flags) for at, data, size, flags in sections() if at <= a < at + size), None)


def note(i):
    """What lies at the fixed address an instruction uses"""
    for o in i.operands:
        a = o.mem.disp & 0xFFFFFFFF if o.type == x86.X86_OP_MEM and not o.mem.base and not o.mem.index and not o.mem.segment else o.imm & 0xFFFFFFFF if o.type == x86.X86_OP_IMM and i.mnemonic in ("push", "mov") else None
        if a is None or not (place := find(a)): continue
        data, p, flags = place; mem = o.type == x86.X86_OP_MEM
        if flags & RUN: continue
        if flags & WRITE:
            if mem: return "variable"
            continue
        if not mem:
            s = data[p:p + 60].split(b"\0")[0]
            if len(s) > 3 and all(32 <= c < 127 for c in s): return f'= "{s.decode()}"'
            continue
        if p + o.size > len(data): continue
        real = i.mnemonic[0] == "f" and i.mnemonic[:2] != "fi" or i.mnemonic.endswith(("ss", "sd", "ps", "ss2sd", "sd2ss")); raw = data[p:p + o.size]
        if real and o.size in (4, 8): return f"= {struct.unpack('<f' if o.size == 4 else '<d', raw)[0]:.7g}"
        if o.size == 16 and (mask := {0x80000000: "the sign", 0x7FFFFFFF: "all but the sign"}.get(struct.unpack_from("<I", raw)[0])): return "mask: " + mask
        if real and o.size == 16: return "= " + ", ".join(f"{v:.7g}" for v in struct.unpack("<4f", raw))
        if o.size in (1, 2, 4): return f"= {int.from_bytes(raw, 'little'):#x}"
    return ""


def dis(start, end):
    place = find(start)
    if not place: return []
    data, p, _ = place; read = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32); read.detail = True; read.skipdata = True  # bytes that are not code do not stop it
    out = []
    for i in read.disasm(data[p:p + end - start], start):
        n = note(i) if i.id else ""; out.append(f"{i.address:08X}: {i.mnemonic:<11} {i.op_str}".rstrip() + (f"  ; {n}" if n else ""))
    return out


if __name__ == "__main__":
    a = int(sys.argv[1], 0); e = sys.argv[2] if len(sys.argv) > 2 else "+0x400"
    print("\n".join(dis(a, a + int(e[1:], 0) if e[0] == "+" else int(e, 0))))
