"""What a thing on the street costs the car: the same blow in the original game and in ours. The game must stand in the city; its car is put back afterwards.

    python rebase/compare/things.py [how many] [x z]

Ours looks for things that can be driven into on a free, flat way; the game then drives into the same ones. Damage: 0 new, 1 a wreck (`gameVehicle.damage`)."""
import math, struct, sys, time

import numpy as np

import bridge
from pair import Pair, STEP, track, plan, wait

FAR, SECONDS = 26, 3.2
# counts what the player's car knocks over, with the game's own watch on every kind of thing
WATCH = """rawset(_G, 'DSF_things', 0)
if not rawget(_G, 'DSF_watch') then rawset(_G, 'DSF_watch', function(_, g) if g == localPlayer.currentVehicle.gameVehicle then rawset(_G, 'DSF_things', DSF_things + 1) end end) for n in pairs(propType) do pcall(PropSystem.AddWatch, DSF_watch, { name = n }) end end"""


def ways(p, many, tall=.6):
    """Things and the ways to them: (place, height, material, start, heading, our damage, the speed ours loses at once)"""
    out = []; here = p.ours("where")["pose"][9:12]
    for n in range(0, 400, 4):
        if len(out) >= many: return
        p.ours(f"place {here[0]} {here[1] + 1} {here[2]} 0")
        try: *at, high, kind = p.ours(f"thing {n} {tall}")["thing"]
        except bridge.Problem: return
        for k in range(8):
            a = k * 45; s, c = math.sin(math.radians(a)), math.cos(math.radians(a)); x, z = at[0] - s * FAR, at[2] - c * FAR
            y = p.ours(f"place {x} {at[1] + 1.5} {z} {a}")["pose"][10]
            if abs(y - at[1]) > 1.5: continue
            was = p.ours("hurt")["hurt"][1]; rows = [p.ours("hurt")["hurt"]]
            for _ in range(96): p.ours("steps 8 1 0 0"); rows.append(p.ours("hurt")["hurt"])
            i = next((i for i, r in enumerate(rows) if r[1] > was), 0); lost = max((a[2] - b[2] for a, b in zip(rows[max(i - 2, 0):i + 2], rows[max(i - 1, 1):i + 3])), default=0.); total, fallen, speed = p.ours("hurt")["hurt"]; end = p.ours("where")["pose"][9:12]; gone = (end[0] - x) * s + (end[2] - z) * c
            if fallen > was and gone > FAR - 1 and float(total) < .02 and float(speed) > 5: yield at, high, kind, (x, y, z), a, float(total), lost; out.append(n); break


def main():
    many = int(sys.argv[1]) if len(sys.argv) > 1 else 6; p = Pair(); st = p.state(); was = p.body()["pose"]; car = int(float(st["car"])); hurt = lambda: float(p.lua("return string.format('%.7f', localPlayer.currentVehicle.gameVehicle.damage)"))
    print(f"the game's car {car} at {was[9]:.1f} {was[11]:.1f}, damage {hurt():.6f}")
    raw, n = plan(SECONDS, lambda t: (1., 0, 0, 0))
    try:
        p.car = (car, 0, 0); p.ours(f"car {car} 0 0"); x, z = map(float, sys.argv[2:4]) if len(sys.argv) > 3 else (was[9], was[11]); p.ours(f"road {x} {z}"); p.lua("return DSF.quiet(true)")
        for at, high, kind, start, a, ours, lost in ways(p, many):
            try: p.place_in_game(*start, a)
            except bridge.Problem as e: print("left out:", e); continue
            before = hurt(); p.lua(WATCH); bridge.ask(bridge.PLAN, raw + raw[-16:]); wait(lambda: len(bridge.ask(bridge.TRACK)) // STEP >= n + 1, 12, "the drive did not end"); t = track(bridge.ask(bridge.TRACK)[:(n + 1) * STEP], early=True); bridge.ask(bridge.PLAN)
            v = np.linalg.norm(t["vel"], axis=1); far = np.hypot(t["pos"][:, 0] - at[0], t["pos"][:, 2] - at[2]); near = int(far.argmin()); lo = max(near - 25, 1); drop = v[lo - 1:near + 5] - v[lo:near + 6]; i = int(drop.argmax())
            print(f"thing {at[0]:.1f} {at[2]:.1f}, {high:.1f} m, material {kind:.0f}: closest {far[near]:.1f} m | game: {v[lo - 1 + i]:.1f} m/s, loses {drop[i]:.2f} at once, damage {hurt() - before:.7f} | ours: loses {lost:.2f}, damage {ours:.7f} | knocked over in the game: {p.lua('return tostring(DSF_things)')}", flush=True)
    finally:
        try: p.car = (car, 0, 0); p.place_in_game(*was[9:12], math.degrees(math.atan2(was[6], was[8])))
        finally: p.lua("DSF.quiet(false) if rawget(_G, 'DSF_watch') then pcall(PropSystem.RemoveWatch, DSF_watch) rawset(_G, 'DSF_watch', nil) end"); p.close()


if __name__ == "__main__": main()
