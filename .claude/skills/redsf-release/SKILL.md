---
name: redsf-release
description: Makes a release of ReDSF on this computer and puts it on GitHub, step by step. Only when the user asks for a release - "wydanie", "wydaj", "release", "nowa wersja dla graczy", "zbuduj paczki".
---

# A release

Only at the user's word; they say when something is ready. Ask once for everything that goes out: commit, push, release, Discord.

**Every release is an alpha or a beta until everything works** (the user, 2027-01-01: "od teraz alphy bety itp normalnie", "normalny release będzie jak wszystko będzie działać"): `0.2.0-alpha`, `0.2.0-alpha.2`, `0.2.0-beta`. A plain number only when the user says that everything works. On GitHub they are the latest release, not `--prerelease`: the updater asks only for the latest, so players would get nothing else.

**GitHub builds nothing for now** (the user, 2026-12-31). Start no workflow. When the user says there is time again: Actions, "build", then `gh run download RUN -D FOLDER`.

1. Version in `rebase/engine/Cargo.toml` and `Cargo.lock`. `python tools/dev.py check`, then `python rebase/test.py` with all groups, one after another when the computer is slow.
2. **Commit and push before the build**, otherwise the logs of the release call its code MODIFIED (`origin.rs`).
3. Build:

| System | Here |
|---|---|
| Windows x64 | `python rebase/release.py` builds and packs it |
| Windows ARM64 | `rebase/engine/build.ps1 -Arm -Public` (without `-Public` the name of the user's account is inside, and the packer stops), then copy `target/public/aarch64-pc-windows-msvc/release/ReDSF.exe` to `FOLDER/windows-arm64/` |
| Linux x64 | after the tag is on GitHub, with Docker Desktop running (Ubuntu 22.04 and the image `redsf-linux:22.04` are on this computer since 2026-12-31; else `docker build -t redsf-linux:22.04 rebase/engine/linux`): `docker run --rm -v ENGINE/linux:/dock:ro -v ENGINE/target/spv:/spv:ro -v FOLDER/linux-x64:/out redsf-linux:22.04 bash /dock/build.sh v<version>`, whole paths, in Git Bash with `MSYS_NO_PATHCONV=1`. Then `gh release upload` |
| Linux ARM64 | no compiler for it here yet: leave it out and say so |

   `python rebase/release.py --others FOLDER` packs what is in the folder. It stops when anything of the game or of this computer would get inside.
4. `python rebase/engine/check_first_start.py`, and start the packed program once.
5. `gh release create v<version> <files>`, with notes that say what does not work, what was not tried and which systems are missing. A player whose system has no file in the release gets no update.
6. `python tools/redsf_bot.py --send`: `#download` on Discord follows the latest release.
7. A line in `docs/DONE.md`.

Never the packed program with the game inside (`--pack`), `hd/` or `nr/`.
