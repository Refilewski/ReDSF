# Part of driversf-forza

By xob0t, https://github.com/xob0t/driversf-forza, MIT (`LICENSE`). Our source-code copy is from 6 December 2026, cut down on 2026-12-27; the code files that are left are unchanged, except `convert/forza2dsf/__init__.py`, which is empty.

- `src/dsfforza/`: 23 modules that read the cars of the game. Used by `rebase/engine/reference/cars.py` (`check_data.py` compares the engine with it), `rebase/physics/dsflog.py` and `rebase/missions/scripts.py`.
  Some of their functions import modules that are no longer here (porting cars from Forza); our scripts do not call them.
- `research/`: notes about the game itself. They may name files of the project that are no longer here. Existing research files refreshed from upstream on 2026-12-30 (commit 0bdf436); other upstream documents are available in the separate research checkout.
- `tools/game/lua/dsfcars/clonetest.lua`: how to make a car in the running game, the source for `rebase/compare/game.lua`.

The whole copy is in the git history: `git show 11a3d25:rebase/lib/driversf-forza/<file>`.
