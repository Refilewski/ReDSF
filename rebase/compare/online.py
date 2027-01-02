"""Two real --try processes on loopback. Run after building release.
With --lan, the guest finds the game in the menu's list instead of being told the address.
With --race, both play a whole Sprint Race of five rounds (three minutes).
With --race --late, a third one comes in the middle of it and leaves again.
With --skills, the guest uses the abilities (two minutes: the charge takes its 45 s).
With --pure, both play a Pure Race (a minute).
With --blow, the guest drives into the host.
With --loss, relay complete snapshots with delay, loss and reordering.
This simulates lost snapshots above TCP, not TCP retransmission timing.
"""
from pathlib import Path
import os
import socket
import subprocess
import sys
import threading
import time

HERE = Path(__file__).resolve().parent
ENGINE = HERE.parent / "engine"
sys.path.insert(0, str(HERE.parent / "common"))
import mute

LOCAL = "127.0.0.1"
EXE = Path(os.environ.get("CARGO_TARGET_DIR") or ENGINE / "target") / "release" / ("ReDSF.exe" if sys.platform == "win32" else "ReDSF")


RACE = "--race" in sys.argv
KIND = "race_" if RACE else "skills_" if "--skills" in sys.argv else "blow_" if "--blow" in sys.argv else "pure_" if "--pure" in sys.argv else ""


def start(role, port):
    return subprocess.Popen([EXE, "--mods", "", "--try", HERE / f"online_{KIND}{role}.play",
                             "--host" if role == "host" else "--join", f"{LOCAL}:{port}", "--wait-peer"],
                            cwd=ENGINE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, encoding="utf-8", errors="replace")


def relay(source, target, stats):
    def read(n):
        buf = bytearray()
        while len(buf) < n:
            part = source.recv(n - len(buf))
            if not part:
                raise EOFError
            buf.extend(part)
        return bytes(buf)

    held = None
    try:
        while True:
            size = read(2)
            n = int.from_bytes(size, "little")
            if not 0 < n <= 8192:
                raise ValueError(n)
            frame = size + read(n)
            if frame[2] in (2, 3):  # cars, and the state of a race
                stats[0] += 1
                if stats[0] % 11 == 0:
                    stats[1] += 1
                    continue
                if stats[0] % 13 == 0 and not held:
                    held = frame
                    continue
                time.sleep(0.070 if stats[0] % 7 == 0 else 0.020)
            target.sendall(frame)
            if held:
                target.sendall(held)
                stats[2] += 1
                held = None
    except (EOFError, OSError):
        try:
            target.shutdown(socket.SHUT_WR)
        except OSError:
            pass


def check(child):
    out, _ = child.communicate(timeout=240 if KIND else 18)
    print(out, end="")
    if child.returncode or "good " not in out:
        raise RuntimeError(f"player exited with {child.returncode}")


def lan():
    players = [subprocess.Popen([EXE, "--mods", "", "--try", HERE / f"online_lan_{r}.play"], stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, text=True, encoding="utf-8") for r in ("host", "guest")]
    try:
        for p in reversed(players): check(p)
    finally:
        for p in players:
            if p.poll() is None: p.kill(); p.wait()


def main():
    mute.mine()
    if "--lan" in sys.argv: return lan()
    with socket.socket() as reserve:
        reserve.bind((LOCAL, 0))
        port = reserve.getsockname()[1]
    failed = []
    children = [start("host", port)]
    wires = []
    try:
        host = children[0]
        ready = threading.Event()

        def wait_for_host():
            for line in host.stdout:
                if "network ready" in line:
                    ready.set()
                    return
                print(line, end="")
            failed.append("host stopped before opening the room")
            ready.set()

        reader = threading.Thread(target=wait_for_host, daemon=True)
        reader.start()
        if not ready.wait(16) or failed:
            raise RuntimeError(failed or "host load timeout")
        reader.join()
        loss = "--loss" in sys.argv
        with socket.socket() as listener:
            if loss:
                listener.bind((LOCAL, 0))
                listener.listen(1)
                listener.settimeout(12)
            children.append(start("guest", listener.getsockname()[1] if loss else port))
            if loss:
                guest, _ = listener.accept()
                wires.append(guest)
                server = socket.create_connection((LOCAL, port), timeout=12)
                wires.append(server)
                stats = [[0, 0, 0], [0, 0, 0]]
                for i in range(2):
                    threading.Thread(target=relay, args=(wires[i], wires[1-i], stats[i]), daemon=True).start()
            if "--late" in sys.argv:
                time.sleep(25)
                children.append(start("late", port))
                check(children[2])
            check(children[1])
            check(host)
            if loss:
                print("received, dropped, reordered in each direction", stats)
                if min(map(min, stats)) < 2:
                    raise RuntimeError("relay did not perturb enough snapshots")
    except Exception:
        for child in children:
            if child.poll() is not None and not child.stdout.closed:
                print(child.stdout.read())
        raise
    finally:
        for s in wires:
            s.close()
        for child in children:
            if child.poll() is None:
                child.kill()
                child.wait()


if __name__ == "__main__":
    main()
