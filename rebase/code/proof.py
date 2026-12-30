"""Evidence in names.txt. Run proof.py [check] or proof.py set NAME seen "recording".
For tested append file.rs:function after the evidence. Use set NAME read to reset.
DSF_NAMES selects a scratch list. Rust paths start at rebase, never beside the list.
"""
import argparse, datetime, hashlib, json, os, re, subprocess, sys, tempfile
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
NAMES = Path(os.environ.get("DSF_NAMES") or HERE / "names.txt")
ROOT = HERE.parent
STATES = ("read", "seen", "tested")


def key(line):
    w = line.partition(";")[0].partition("#")[0].split()
    if not w: return
    if len(w) < 2: raise ValueError("supply a name and location")
    if w[0].startswith("0x"):
        args = iter(w[2:])
        for arg in args:
            if arg == "=" and next(args, None): continue
            if not re.fullmatch(r"[^=]+=[^=]+", arg): raise ValueError("use = object or argument=object")
        return f"{w[1]}@{int(w[0],16):#x}"
    if w[1] == "=":
        if len(w) != 3: raise ValueError("supply the object after =")
        return
    if w[1].startswith("+"):
        if len(w) != 3: raise ValueError("supply the field name")
        return f"{w[0]}.{w[2]}@+{int(w[1],16):#x}"
    if not re.fullmatch(r"(?:0x[0-9a-fA-F]+|game\+(?:0x)?[0-9a-fA-F]+)", w[1]) or not (len(w) == 2 or len(w) == 4 and w[2] == "in"):
        raise ValueError("expected an object address or game+offset and optional in PLACE")
    return f"{w[0]}@{w[1]}"


def digest(ref):
    file, _, fn = ref.rpartition(":")
    path = (ROOT / file).resolve()
    if Path(file).is_absolute() or not path.is_relative_to(ROOT) or not file.endswith(".rs") or not fn.isidentifier():
        raise ValueError("use a Rust file under rebase, e.g. engine/src/vehicle.rs:law")
    cmd = ["cargo", "run", "--quiet", "--offline", "--locked", "--manifest-path",
           str(HERE / "proof_rust/Cargo.toml"), "--", fn]
    result = subprocess.run(cmd, input=path.read_bytes(), capture_output=True)
    if result.returncode:
        raise ValueError(result.stderr.decode(errors="replace").strip() or "check Cargo and the Rust source")
    return hashlib.sha256(result.stdout).hexdigest()


def parse(line):
    _, k, state, day, rest = line.split(None, 4)
    if datetime.date.fromisoformat(day).isoformat() != day: raise ValueError("use YYYY-MM-DD")
    evidence, end = json.JSONDecoder().raw_decode(rest)
    if not isinstance(evidence, str) or not evidence.strip(): raise ValueError("quote the recording or test")
    tail = rest[end:]
    if state == "seen" and not tail.strip(): return k, state, "", ""
    if state == "tested" and re.fullmatch(r"\s+\S+\s+[0-9a-f]{64}\s*", tail):
        return k, state, *tail.split()
    raise ValueError("use seen with evidence, or tested with evidence, file.rs:fn and hash")


def load(path=NAMES, only=None):
    raw = path.read_bytes()
    lines = raw.decode("utf-8-sig").splitlines(True)
    states, records, errors, fallen = {}, {}, [], {}
    for i, line in enumerate(lines):
        try:
            if line.lstrip().startswith("#proof"):
                if not line.lstrip().startswith(("#proof ", "#proof\t")): raise ValueError("expected #proof NAME ...")
                k, state, ref, old = parse(line)
                if k in records: raise ValueError(f"duplicate proof for {k}")
                records[k] = i, state, ref, old
            elif k := key(line): states[k] = "read"
        except ValueError as e: errors.append(f"{path}:{i+1}: {e}")
    for k, (i, state, ref, old) in records.items():
        where = f"{path}:{i+1}: {k}"
        if k not in states:
            errors.append(f"{where} has no matching name and location")
            continue
        if only and k != only: continue
        states[k] = state
        if ref:
            try:
                if digest(ref) != old: fallen[k] = f"{ref} changed"
            except (OSError, ValueError) as e:
                fallen[k] = str(e)
                errors.append(f"{where}: {e}")
            if k in fallen: states[k] = "seen"
    return raw, lines, states, records, errors, fallen


def annotated(text, path, name, address=None):
    if not name: return text
    if address is None:
        keys = [k for line in path.read_text(encoding="utf-8-sig").splitlines()
                if (k := key(line)) and k.split("@")[0] == name and not line.lstrip().startswith("0x")]
        if len(keys) != 1: return text
        k = keys[0]
    else: k = f"{name}@{address:#x}"
    head, sep, body = text.partition("\n")
    return head + label(path, k) + sep + body


def label(path, k):
    _, _, states, _, errors, fallen = load(path, k)
    if errors: return " [proof error: run proof.py check]"
    if k not in states: return ""
    return f" [{states[k]}" + ("; source changed]" if k in fallen else "]")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="action")
    sub.add_parser("check")
    s = sub.add_parser("set")
    s.add_argument("name")
    s.add_argument("state", choices=STATES)
    s.add_argument("evidence", nargs="?")
    s.add_argument("ref", nargs="?")
    s.add_argument("--date", default=datetime.date.today().isoformat())
    a = p.parse_args()
    raw, lines, states, records, errors, fallen = load(only="-" if a.action == "set" else None)
    for e in errors: print(e, file=sys.stderr)
    for k, why in fallen.items(): print(f"{k}: tested -> seen ({why})")
    if a.action != "set":
        counts = Counter(states.values())
        print(", ".join(f"{x} {counts[x]}" for x in STATES))
        return int(bool(errors))
    if errors: raise ValueError("repair the reported lines before setting proof")
    matches = [k for k in states if a.name in (k, k.split("@")[0])]
    if len(matches) != 1: raise ValueError("choose one of " + ", ".join(matches) if matches else f"check spelling of {a.name}")
    k = matches[0]
    if (a.state != "read") != bool(a.evidence) or (a.state == "tested") != bool(a.ref):
        raise ValueError("read takes nothing, seen takes evidence, tested takes evidence and file.rs:fn")
    nl = "\r\n" if b"\r\n" in raw else "\n"
    entry = ""
    if a.state != "read":
        entry = f"#proof {k} {a.state} {a.date} {json.dumps(a.evidence)}"
        if a.ref: entry += f" {a.ref} {digest(a.ref)}"
        parse(entry)
        entry += nl
    if k in records: lines[records[k][0]] = entry
    elif entry:
        if lines and not lines[-1].endswith(("\r", "\n")): lines.append(nl)
        lines.append(entry)
    data = "".join(lines).encode("utf-8-sig" if raw.startswith(b"\xef\xbb\xbf") else "utf-8")
    with tempfile.NamedTemporaryFile(dir=NAMES.parent, delete=False) as t:
        t.write(data)
    try:
        if NAMES.read_bytes() != raw: raise ValueError("names changed, retry set")
        os.replace(t.name, NAMES)
    finally:
        Path(t.name).unlink(missing_ok=True)
    print(entry.strip() or f"{k} read")


if __name__ == "__main__":
    try: sys.exit(main())
    except (OSError, ValueError) as e:
        sys.exit(str(e))
