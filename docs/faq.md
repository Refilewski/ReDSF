# Questions people ask about ReDSF

From the questions under the user's post on Reddit and the user's own answers there (2026-12-28), brought up to date for 0.1.9. No names of the people who asked. The bot puts each question into `#faq` on Discord as one message and corrects it when this file changes (`tools/redsf_bot.py`).

### Do I need the original game?

Yes: your own PC copy, version 1.04. ReDSF reads the city, the cars, the sounds and the music from it. No game files are in the download.

### Does it change my game? Can I still play the original?

It changes nothing. ReDSF is a program of its own that only reads the game's folder, so the original stays playable as before. Keep it installed: ReDSF needs those files.

### Is there a story mode? Will there be one?

There are no missions and no story yet. Since 0.1.9 all 80 small dares of the game can be played, run by its own scripts. The story is the hard part: the original script of the first mission already runs to its end, but separately and without graphics, and a whole game of cutscenes and mission logic comes after that. Realistically that is years of work, so I do not promise it.

### Was this made with AI?

Most of the code was written by an AI (Claude) that I direct. Without it this would not have been possible for me. What it produces is measured against the running game, and the results, the worst ones too, are in the README: https://github.com/Refilewski/ReDSF#-how-close-original-is

### What computer do I need?

A newer graphics card than the original: Vulkan 1.2 or newer with an up-to-date driver and about 2 GB of memory, on paper from GeForce GTX 900 or Radeon RX 400 on. The Modern look also needs ray tracing. Windows 10 or 11 in 64 bits, or Linux. It was measured only on a Radeon RX 9070 and the small Radeon inside a Ryzen; the rest is an estimate. The whole table: https://github.com/Refilewski/ReDSF#-download-and-start

### Does it run on NVIDIA or Intel cards?

Yes, on the ones it was tried on: 0.1.3 ran on a GeForce RTX 4080 (Modern with ray tracing, 2560x1440, 90 fps) and on an Intel HD Graphics 630 (Original at the lowest quality, 1920x1080, 25 fps). An RTX 5070 stopped at the start with 0.1.2 r1; whether 0.1.3 repaired it is not known yet. 0.1.8 ran on an RTX 3050 laptop under Linux at more than 50 fps (Modern, High, 1920x1080), but the card stopped once after a picture in the photo mode. On an RTX 5060 Ti and 5080 Modern was a white screen; 0.1.8 may have repaired it, nobody has confirmed that yet. If you see it, set Colour grade to Natural: that helped on the 5080. If you try it, please say how it went in the forum does-it-run, also when everything works.

### Do I need a processor with AVX2?

No, any 64-bit processor should start it. It was not tried on an old one, so how fast it is there is not known. The graphics card matters more.

### Does it work on Linux?

There is a Linux version since 0.1.2; the newest file for ARM64 is in 0.1.6. 0.1.8 ran on a laptop with a GeForce RTX 3050 at more than 50 fps (Modern, High, 1920x1080). The file of 0.1.9 was built but not tested. 0.1.3 runs on a laptop with an Intel HD Graphics 630: 25 fps in Original at the lowest quality, 1920x1080. In Debian under WSL, where the processor draws, white dots were seen on the road.

### Will there be a macOS version?

There is no download. Since 0.1.2 r1 the source has a renderer for Apple's Metal, written by naymapl and tried with the game on an M1; I have no Mac and cannot check it. Whoever has one can build it from the source for themselves.

### Do the cars drive as in the original?

They are meant to: the engine uses the game's own numbers for each car and was compared with the running game. In 24 drives with the same keys, in two Dodge Challengers and a van, our car was 0.6 m from the original one on the way and 1.5 m at the end (medians). After scraping along a wall it can be up to 10 m.

### Do rain and snow change the grip?

No, on the road they are only something to look at. The original game has no such weather, so there is nothing to compare with. If you want slippery roads as an option, say so in the forum ideas.

### It crashes. What can I do?

Start it again: after a crash it asks whether to turn on safe options. They leave out ray tracing and the extras of the graphics card, and your settings are kept. You can turn them off, and a detailed log on, under Esc, About. Please send the newest file from the folder `logs`.

### Does ReDSF send anything about me?

Only if you say yes. At the first start it asks, and "Send nothing" is chosen first; you can change it later under Esc, About. You can allow crash reports alone (the log of a start that ended badly, with the version and the system), or also a few numbers after a normal end: version, system, graphics card and driver, style and quality, size of the picture, minutes and fps. Folders, your user name and the name of the computer are taken out of the logs, and there is no number that stands for you or your computer. Details: https://github.com/Refilewski/ReDSF/blob/main/docs/telemetry.md

### Does ReDSF update itself?

Since 0.1.4, on Windows and Linux. At a start it asks GitHub whether there is a newer release, and the first screen asks you: Yes, No, or Never show again. Nothing is downloaded without a yes, and settings, saves and mods stay. GitHub sees your internet address, as with every visit; ReDSF sends nothing else for this. You can switch it off, or go back to the version before, under Esc, About. Where there is no finished build for your system (macOS), it only says that there is a new version on GitHub.

### Is it only the modern look?

No. **Original** is meant to be the picture of 2011, **Console** brings back the colours and the film grain that the PC version came without, and **Modern** has ray-traced light and other times of day. You can switch between them while driving.

### Can I use cars from Forza, or the DSForza mod?

The cars of that mod do not work here: it is made for the original game. Since 0.1.3 the engine takes cars that our own importer makes: https://github.com/Refilewski/UNI-ReDSF. It makes mods from the files of your own copies of Assetto Corsa, BeamNG.drive and Forza Horizon 2 (Xbox One), from car mods for GTA V, and from models you made yourself (.obj). The other Forzas are written but not tried on a real car. Encrypted files are not opened.
