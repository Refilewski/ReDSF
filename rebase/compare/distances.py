"""python compare/distances.py [--game] [--save]
Replay all paired recordings offline. --game replaces them in the original first.
--save accepts the current distances into distances.json beside this file.
Exit 1 for regressions, 2 for errors or stale references (refresh with --save).
"""
import argparse, hashlib, json, math, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import both

SAVED = Path(__file__).with_suffix(".json")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def measure(file):
    paths = [both.OUT / (file.stem + suffix) for suffix in (".txt", "-2.txt")]
    missing = [p.name for p in paths if not p.exists()]
    if missing:
        return "missing " + ", ".join(missing)
    script = digest(file.read_bytes())
    s = both.read(file)
    recordings = [p.read_bytes() for p in paths]
    first, second = [both.rows(data.decode("utf-8").replace("\r\n", "\n"))[0] for data in recordings]
    for run in (first, second):
        if not run or (s["plate"] and min((r["y"] for r in run if "y" in r), default=0) < s["plate"] - 2):
            raise ValueError("empty run or car fell off plate, record again")
    ours, _ = both.ours(file, s, full=first[0]["full"])
    rows = {k: (abs(d), t, spread) for k, _, (t, _, _, d), _, spread in both.compared(first, ours, second)}
    if not rows or not all(math.isfinite(x) for row in rows.values() for x in row):
        raise ValueError("invalid comparison, check both runs and ReDSF output")
    if script != digest(file.read_bytes()) or any(p.read_bytes() != data for p, data in zip(paths, recordings)):
        raise ValueError("inputs changed during replay, retry")
    return dict(script=script, recordings=list(map(digest, recordings)), maximum={k: v[0] for k, v in rows.items()}), rows


def report(files, saved, save):
    current = {}
    worse = errors = stale = 0
    print("play                 value          maximum     at(s)      spread       saved  result")
    with ThreadPoolExecutor(max_workers=4) as pool:
        jobs = {f.stem: pool.submit(measure, f) for f in files}
        for name, job in jobs.items():
            old = saved.get(name)
            try:
                result = job.result()
            except (OSError, ValueError, both.Problem, KeyError, IndexError) as e:
                print(name, "error:", e)
                errors += 1
                continue
            if isinstance(result, str):
                print(name, result, "- use --game to record")
                errors += int(old is not None)
                continue
            entry, rows = result
            current[name] = entry
            changed = [key for key in ("script", "recordings") if old and entry[key] != old[key]]
            if changed:
                print(name, "changed:", ", ".join(changed), "- check inputs before --save")
                stale += 1
            previous = old["maximum"] if old and not changed else {}
            for key in sorted(previous.keys() - rows.keys()):
                print(name, key, "no longer measured, check replay")
                errors += 1
            for key, (peak, t, spread) in rows.items():
                base = previous.get(key)
                status = "changed" if changed else "new"
                if base is not None:
                    status = "worse" if peak > base + spread else "better" if peak < base else "same"
                    worse += status == "worse"
                number = "-" if base is None else f"{base:.7g}"
                print(f"{name:20} {key:10} {peak:12.7g} {t:9.2f} {spread:11.7g} {number:>11}  {status}")
    for name in sorted(saved.keys() - jobs.keys()):
        print(name, "script removed")
        stale += 1
    print(f"{len(current)}/{len(files)} plays measured, {worse} worse, {stale} changed, {errors} errors")
    if not current:
        raise ValueError("No paired recordings. Run with --game first.")
    if save and not errors:
        with tempfile.NamedTemporaryFile("w", dir=SAVED.parent, delete=False, encoding="utf-8") as tmp:
            json.dump(current, tmp, indent=2, allow_nan=False)
            tmp.write("\n")
        Path(tmp.name).replace(SAVED)
        print("Saved", SAVED)
    return 1 if worse else 2 if errors or (stale and not save) else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--save", action="store_true")
    parser.add_argument("--game", action="store_true")
    args = parser.parse_args()
    files = both.files([""])
    saved = json.loads(SAVED.read_text("utf-8")) if SAVED.exists() else {}
    if args.game:
        player = both.Both()
        failed = 0
        try:
            for file in files:
                try: both.read(file)
                except both.Problem as e: print("Only for ours:", e, flush=True); continue
                print("Recording", file.name, flush=True)
                try: both.one(player, file, only=True)
                except both.Problem as e: print("Not recorded:", file.name, e, flush=True); failed += 1
        finally:
            player.close()
        if failed: raise ValueError(f"{failed} plays were not recorded, their old recordings stand. Nothing saved.")
    return report(files, saved, args.save)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, both.Problem, KeyError, TypeError, AttributeError) as e:
        print(f"Check recordings and {SAVED.name}: {e}", file=sys.stderr)
        sys.exit(2)
