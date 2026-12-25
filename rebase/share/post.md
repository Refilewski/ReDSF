**Driver: San Francisco: test of a new fan-made engine, looking for opinions**

I'm testing whether a new engine for the PC version is worth doing. So far it's one HTML page with a piece of the city, six cars, and driving physics, a chase camera, the HUD and the picture effects modelled on the PC game (formulas studied in the game's exe and shaders, then checked against telemetry recorded while driving and against screenshots). Built with a lot of help from AI.

There are no game files in it. You need your own PC copy: open the page, choose your game folder, and it reads the cars and that piece of the city from there (about a minute, only the first time; it downloads a 10 MB reader, so you need internet once). Your browser may call this an "upload", but nothing leaves your computer and the game is not changed.

Not done yet: traffic, missions, sound, damage, reflections, most of the city, solid lampposts and trees. Collisions and the way the smoke moves are my own.

What I'd like to know:
1. Drive the same car here and in the game (Challenger or the ambulance). What feels different: grip, braking, handbrake, coming out of a slide?
2. How do reversing, U-turns and driving over kerbs feel?
3. Does the chase camera feel right? Any shaking or double image? Tell me your monitor's refresh rate.
4. Does the picture look like your game (film grain, dark frame, colors)? The effects follow the game with the PostProcess_Enable mod.
5. Does anyone have notes on the HUD scene ("Master" in the GUI files) or the particle settings in SfxParticles.fchunk?
6. Would you want this to go further, and what should come first?

Thanks to xob0t, whose driversf-forza and dsf-enhanced (both MIT) read the game's formats.
