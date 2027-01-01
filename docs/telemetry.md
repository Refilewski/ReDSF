# Crash reports and numbers from ReDSF

The user's wish of 2026-12-28: anonymous telemetry through a webhook to Discord, only with a yes on the first screen, and crash logs too.
**State: on since 2026-12-28** (the user's yes), in every build after 0.1.2; players have it since 0.1.2 r1 (2026-12-28).

`telemetry.rs` in the program → `worker.mjs` on Cloudflare → webhook → a hidden channel on Discord.

**Why not straight to the webhook:** the address of a webhook is enough to write anything into the channel and to delete the webhook. In a program that everybody can download it can be read out, and this repository is public. So the address is a secret of the worker, which also checks what comes and limits how often.

## What is sent

| Choice (`config/telemetry.txt` beside the program) | What | When |
|---|---|---|
| not chosen yet, `nothing` | nothing | |
| `crashes` | the log of a start that ended with a crash, a mistake or a hang; version, system | a mistake of ours: at once; a crash in a library or a driver, or a hang: at the next start, up to three logs |
| `all` | the same, and: version, system, graphics card with driver, style and quality, size, minutes, fps | when the program ends as it should |

- The question is `Page::Tell` in `menu.rs`, before the first screen, until it is answered; later under About. "Send nothing" is chosen first, so Enter without reading is a no.
- Logs from before the yes are never sent. Two exceptions, each for one log only: after a crash ReDSF asks whether that log may be sent (`after.rs`; not when crash reports go by themselves, off under About, Logs and crashes), and there the log of now can be sent by hand. Of a log over 180 KB the beginning and the end go.
- **Taken out of a log** (`clean`): every folder of a path (only the last part stays), the names of the user and of the computer. What stays: names of files and mods, pads and wheels, what was done in the menu, the time of the start. Since 2026-12-29 also: whether the code of ReDSF is the original, the SHA-256 of the program, which mods are on or off, which of the game's files differ, known mod files beside the game, Vulkan layers (overlays).
- There is no number for a user or a computer, so nobody can count users, only drives. Cloudflare sees the internet address, as every server does; the worker uses it only for the limit and does not pass it on.
- What was sent is written into the log ("sent to the author of ReDSF").
- Sent by the system's `curl`. Without it nothing is sent and nothing breaks.

## Where it runs

1. Discord: `#reports` under STAFF, seen only by staff, in it the webhook "ReDSF reports". Its address stands nowhere but in the worker. When it leaks: delete the webhook, make a new one, put it into `WEBHOOK`.
2. Cloudflare, the user's account: the worker `redsf-reports` from `worker.mjs` (main module, logs of requests off) with the secret `WEBHOOK` and two rate limits, `EACH` (5 in 60 s) and `ALL` (20 in 60 s; Discord takes about 30 in a minute for a channel).
3. Its address is `TO` in `../engine/src/telemetry.rs`; it is no secret. A change of `worker.mjs` counts only after it was uploaded again: keep the bindings.

`faq.md` says what is sent, and so does the note of the packages in `../rebase/release.py`.

Tests: `node check.mjs` (the worker), `cargo test` (what is taken out), `../engine/check_telemetry.py` (the question, a drive, a crash, a crash from before, against a stand-in; `DSF_TELEMETRY` is its address). Tests beside the screen (`DSF_ASIDE`) never send to the real one.
