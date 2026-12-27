"""One click to record the physics of the game (rebase/record.bat): a copy of the saves, the game, the logger, a summary.

The user starts it. When the game already runs (for example from START-GAME.bat), only the logger is attached.
Driver.exe starts twice, so the newest process is watched: when it has no logger, it gets one.
A log that does not grow proves nothing, because the logger does not write in the main menu. A test without the game: python check_record.py
"""
import subprocess, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent; sys.path.insert(0, str(HERE.parent / "common"))
import dsflog, game

BIN, LOGS = HERE / "bin", HERE / "logs"   # attach.exe always writes to ..\logs next to bin
FIRST = game.FIRST  # s; a younger process may be the first one, which goes away
START = 600         # s; how long to wait for the first process of the game
GAP = 60            # s; how long to wait for the second one after the first has gone
END = 5             # s without the game that end the recording, when the logger was attached and the game ran for longer than GAP
TRIES = 5           # how many times to try with one process
STILL = 60          # s without new data after which it is reported


def sessions(): return {p.stem for p in LOGS.glob("*.dsflog")}
def size(session):
    with open(LOGS / f"{session}.dsflog", "rb") as f: return f.seek(0, 2)   # the folder shows an old size of an open file
def say(t): print(f"  {time.strftime('%H:%M:%S')}  {t}", flush=True)
def has_logger(pid): return game.has_library(pid, "dsf_logger.dll")


def attach(pid):
    """attach.exe waits for the engine for up to 2 min, even when the process has gone or a newer one is running. Then it is stopped"""
    a = subprocess.Popen([BIN / "attach.exe", "5"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    while a.poll() is None:
        p = game.processes()
        if not p or p[0][1] != pid: a.kill(); a.communicate(); say("There is a newer process of the game." if p else "This process of the game has gone. Waiting for the next one."); return False
        time.sleep(.2)
    t = a.communicate()[0].decode("ascii", "replace").strip()
    if has_logger(pid): return True
    say(f"attach.exe: {t.splitlines()[-1] if t else f'code {a.returncode}'}"); return False


def start():
    try: say(f"Copy of the saves: {game.start('before-recording')}"); say("Starting the game.")
    except ValueError as e: sys.exit(f"  {e}")


def watch():
    """Comes back when the game ends"""
    before = sessions(); with_logger = set(); tries = {}; absent = time.time(); last = 0; long = False; session = None; was = grew = 0
    while True:
        now = time.time(); p = game.processes()
        if not p:
            if now - absent > (START if not last else END if long else GAP): return bool(last)
        else:
            age, pid = p[0]
            if pid != last:
                say(f"The game is running (process {pid}).{f' The logger comes in {FIRST - age:.0f} s.' if age < FIRST else ''}"); last = pid
            if age >= FIRST and pid not in with_logger and tries.get(pid, 0) < TRIES:
                if has_logger(pid) or attach(pid): with_logger.add(pid); session = None; grew = time.time(); say("Logger attached. F8 in the game = a mark.")
                else:
                    tries[pid] = tries.get(pid, 0) + 1
                    if tries[pid] == TRIES: say(f"The logger could not be attached {TRIES} times. This game is NOT being recorded.")
            long = pid in with_logger and age > GAP
            if pid in with_logger:
                if session is None and (new := sessions() - before):
                    session = max(new); before |= new; was = 0; say(f"Recording: {session}")
                if session:
                    s = size(session)
                    if s > was:
                        if grew is None: say("The recording grows again.")
                        was, grew = s, now
                    elif grew and now - grew > STILL:
                        say(f"The recording has not grown for {STILL} s. Normal in the main menu; while driving it means that the logger stopped."); grew = None
            absent = time.time()   # only here: attach may have waited longer than GAP
        time.sleep(1)


def summarise(new):
    dsflog.LOGS = str(LOGS); print(); good = 0
    if not new: print("  No recording was made."); return 1
    for s in sorted(new):
        if not size(s): print(f"  {s}: empty, the game went away right after attaching."); continue
        try: log = dsflog.load(s); drove = bool(log.at[dsflog.PLAYER]); t = dsflog.summary(s) if drove else "; ".join(e for _, e in log.events() if e.startswith(("ERROR", "LOST", "end")))
        except Exception as e: print(f"  {s}: cannot be read ({type(e).__name__}: {e})"); continue
        good += drove; print(t + "\n" if drove else f"  {s}: no driving. {t}")
    print("  Recorded sessions: " + ", ".join(sorted(new))); return 0 if good else 1


def main():
    for f in ("attach.exe", "dsf_logger.dll"):
        if not (BIN / f).exists(): sys.exit(f"  No {f}. First run rebase\\physics\\build.py.")
    before = sessions()
    if game.running(): say("The game is already running, so only the logger is attached (no copy of the saves).")
    else: start()
    print("  Leave this window open. A summary appears after you leave the game (Ctrl+C: at once, the game and the logger go on).", flush=True)
    try:
        if not watch(): say("The game did not start.")
    except KeyboardInterrupt: pass
    return summarise(sessions() - before)

if __name__ == "__main__": sys.exit(main())
