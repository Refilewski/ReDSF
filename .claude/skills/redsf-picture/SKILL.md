---
name: redsf-picture
description: Changes how ReDSF looks - shaders, light, weather, materials, anti-aliasing, frame generation, speed of the graphics card, README pictures. Use it for "grafika", "wygląda źle", "za ciemno", "rozmazuje", "shader", "fps", "wydajność", "zdjęcia do readme".
---

# The engine's picture

Facts: `docs/PICTURE.md`; effects: `docs/GRAPHICS.md`; cards: `docs/SYSTEMS.md`. Original and Console are measured against the game; only Modern may be changed by taste, and there the warm, hazy mood stays and roads stay dry.

1. Before: `python rebase/compare/shots.py --save`.
2. Change it, start weak.
3. **Look** at the same views before and after: street, car from the front, hills, night in rain, bridge. Without a window: `ReDSF.exe --shot p.png --size 2560x1440 --place 1 --style "look=modern quality=max hour=night rain=1"`.
4. **Measure** the card's time: the same command with `--frames 60`, old and new in one session, at High, Ultra and Max.
5. `python rebase/compare/shots.py`: the 6 pictures of Original and Console must stay at 0.0000. When the change of Modern is right: `--save`.

An effect that is not seen from the chase camera is not worth its time.

**Smears or is soft** (FSR, DLSS, frame generation): check in this order: unit and sign of the motion vectors, the Y axis, reversed depth, camera matrices without jitter, sizes of textures in each frame, reset of the history after a teleport and a camera cut.

**Pictures from the game** come out too bright with Windows Auto HDR on: no good for comparing colours. Look at them at a third of the size; full size only for measuring.

**README pictures** only through `python rebase/compare/gallery.py`: it signs them and makes `slider.html`. Look at each one before it goes public.
