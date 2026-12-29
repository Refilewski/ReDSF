# Post for r/ReverseEngineering (draft, 2026-12-29, not published)

Self-posts seem to be switched off there (read on a mirror of the page, to be checked on reddit.com): a link with a title, and the text as the first comment. The text alone fits the weekly questions thread and r/AskReverseEngineering.

**Link:** https://github.com/Refilewski/ReDSF/blob/main/docs/FORMATS.md

**Title:** Driver: San Francisco (2011, PC): notes on its file formats and Driver.exe, and five things I could not work out

**First comment:**

I am writing a new engine (Rust, Vulkan) that reads the files of your own PC copy of Driver: San Francisco. To make it drive like the original I have to know how the original does it, so much of the work is reverse engineering. The link goes to the notes on the file formats; each finding is marked as confirmed, taken from others, or a guess.

The target is Driver.exe 1.04: 32-bit, base 0x400000, no ASLR, Lua 5.1.2 inside, no symbols.

What exists so far:

- About 60,800 functions found, 23,500 of them tied to an object through vtables, constructors and shared pointers. Only a few hundred have a name that was checked.
- The running game's Lua state read from outside: 72,710 values, and 1,895 native functions with the developers' own names. Those names stop at the Lua border: gears, tyres and collisions have none.
- A tool that puts a one-byte trap on about 35,000 functions and lists which ones run for the first time when you do something, for example hit a wall.
- The original and the new engine driven with the same key presses and compared by numbers. Most drives into walls now end 0.05 to 1.3 m from the original's.

Where I am stuck:

1. **Sliding along a wall.** While the car moves on along a wall, the original turns it by about 8 deg/s per step, mine by 5. I suspect 0x894060, called from the contact callback 0x894600: it handles a contact at the corner of the car and writes +0x2FC of the changed contact. What does it do to the contact point?
2. **A factor of 0.577 in the ram ability.** The script asks for 30 m/s of extra speed, the car gets about 17.3, whatever its mass and the charge. 0.577 looks like 1/sqrt(3), but I have not found where it comes from. The step function is 0x7AB5B0; the push at +0x2C is mass times extra speed.
3. **When a traffic car decides to brake.** The parameters visible to Lua are empty, and I have not found the decision in the native code.
4. **What makes a pedestrian shout.** I know the sound event of each person, not what triggers it.
5. **IDs in subtitles.astd.** The file is opened in 0x496370. Small IDs go up in steps of a few, the later ones look like hashes. I do not know what is hashed or how.

An address, a hint or "you are looking in the wrong place" all help. Reply here or open an issue on GitHub.

Things you should know first:

- The engine is free for personal use but **not open source** (own licence in the repository). If you send code, that licence applies. Information needs no code.
- I work with AI (Claude), for the code and for the reverse engineering. Findings are checked against the files or the running game where possible; what was not checked is marked.
- The repository has no game files and no decompiled code. Please do not post any here either, and nothing from leaked SDKs or devkits.
- There are no missions or story in the engine yet.
- Many addresses were first documented by the driversf-forza project (MIT).

How the tools work: https://github.com/Refilewski/ReDSF/blob/main/docs/code.md
Names and addresses so far: https://github.com/Refilewski/ReDSF/blob/main/rebase/code/names.txt
