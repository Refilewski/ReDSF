"""Run python test_proof.py beside proof.py. No game, database or recording needed."""
import os, subprocess, sys, tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(dir=here) as folder:
    names = Path(folder) / "names.txt"
    rust = Path(folder) / "sample.rs"
    ref = rust.relative_to(here.parent).as_posix() + ":law"

    def run(*args, code=0, want=""):
        r = subprocess.run([sys.executable, "-B", str(here / "proof.py"), *args],
                           env=dict(os.environ, DSF_NAMES=str(names)), capture_output=True, text=True)
        if r.returncode != code or want not in r.stdout + r.stderr:
            raise RuntimeError(f"{args}: expected {code}, {want!r}, got {r.returncode}: {r.stdout}{r.stderr}")

    original = b"0x123 a.b a1=obj ; old; remark\r\na +0x4 b\r\nobj 0x456\r\nobj+4* = a\r\n"
    names.write_bytes(original)
    run(want="read 3, seen 0, tested 0")
    run("set", "a.b", "seen", "drive", code=1, want="choose one")
    run("set", "a.b@+0x4", "seen", "drive")
    source = '/// docs\npub fn law() { let x = r#"} a b {"#; /* outer /* } */ */ }\nfn unrelated() {}'
    rust.write_text(source)
    run("set", "a.b@0x123", "tested", "check calls sample", ref, "--date", "2026-12-30")
    run("check", want="read 1, seen 1, tested 1")
    if not names.read_bytes().startswith(original): raise RuntimeError("legacy text changed")
    rust.write_text(source.replace("docs", "new").replace("let x = ", "let  x=/* } */").replace("unrelated", "other"))
    run(want="tested 1")
    rust.write_text(source.replace("a b", "ab"))
    run(want="tested -> seen")
    run("check", want="read 1, seen 2, tested 0")
    rust.write_text(source + "\nmod more { fn law() {} }")
    run("check", code=1, want="found 2")
    rust.write_text(source)
    run(want="tested 1")
    good = names.read_bytes()
    for bad in (good + b"0x123 broken =\n", good + b"bad line\n", good.replace(b"2026-12-30", b"2026-02-30"), good.rstrip()[:-1],
                good + good[len(original):], good.replace(b"a.b@+0x4", b"unknown@+0x4")):
        names.write_bytes(bad)
        run("check", code=1, want="names.txt:")
    names.write_bytes(good)
    for k in ("a.b@+0x4", "a.b@0x123"): run("set", k, "read")
    if names.read_bytes() != original: raise RuntimeError("reset failed")
    print("proof tests passed")
