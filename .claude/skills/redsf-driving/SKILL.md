---
name: redsf-driving
description: Changes and measures how cars drive in ReDSF - physics, collisions, steering, damage, boost, ram, cameras behind the car. Use it for "fizyka", "jazda", "auto się dziwnie zachowuje", "skok", "kolizje", "ściana", "nagraj fizykę", "włącz logger", "sprawdź logi".
---

# Driving

Facts: `docs/physics.md`; how to compare: `docs/compare.md`; open points: `docs/tasks/driving.md`.

1. **Measure first.** `python rebase/try.py NAME` for ours alone, `python rebase/compare/both.py NAME` for both, `python rebase/compare/distances.py` for all saved distances in one table. The original differs from itself from run to run: compare the difference with that.
2. **Before a number of the game goes into the code** find its unit, its meaning and where `Driver.exe` uses it (skill `redsf-original`). Traps: damping is a coefficient, not a fraction; the middle of the wheel is not where the tyre touches; suspension travel differs down and up; the game counts in float32 (`0.2f` is not `0.2`); controls may work only in the next beat.
3. **Change one constant at a time**, drive the same script again.
4. Then `python rebase/test.py --changed`.

**Recording by hand**, when a script cannot do it: the user starts `rebase/record.bat` and drives the Challenger, F8 puts a mark before each try. Then MCP `dsf-physics` (`summary`, `series`, `events`) or `python rebase/physics/dsflog.py`. Before using the numbers: a step is about 40 ms, agreement 1, the car recognised. Fields with "?" are guesses.
