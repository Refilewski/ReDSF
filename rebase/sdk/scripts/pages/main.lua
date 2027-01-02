-- Looks through every page of the game's own interface. P opens and closes it; the arrows or the mouse change the page, its scene and the size.
-- lua/pages.lua is the list, made from your game by mod.bat new "NAME" pages. What the names mean: mod.bat pages, docs/SDK.md, "The game's own pages"
local pages = require("pages")
local open, at, scene, half = false, 1, 1, false

-- many pages are empty until the scene that brings them in has run: menu_in, intro and the like
local function first(scenes)
	for i, n in scenes do
		n = string.lower(n)
		if string.find(n, "intro") or string.find(n, "_in$") or string.find(n, "^in_") then return i end
	end
	return table.find(scenes, "Main") or 1
end

local function short(t) return #t > 24 and "…" .. string.sub(t, -23) or t end

local function show()
	local path, scenes = pages[at][1], pages[at][2]
	redsf.set("ui.away", "look") -- the page before this one, with all its scenes
	redsf.set("ui.page", "look", path)
	if scenes[scene] and scenes[scene] ~= "Main" then redsf.set("ui.play", "look", scenes[scene], 0) end
	if half then redsf.set("ui.place", "look", 40, 120, 0.6) end
	redsf.set("ui.menu", "menu", short(string.match(path, "[^/]+$") or path))
	redsf.set("ui.row", "menu", "page", "Page", at .. " of " .. #pages)
	redsf.set("ui.row", "menu", "scene", "Scene", short(scenes[scene] or "-"))
	redsf.set("ui.row", "menu", "half", "Size", half and "small" or "as in the game")
	redsf.set("ui.row", "menu", "say", "Write its name into the log", "")
end

local function close()
	open = false
	redsf.set("hud", 1)
	redsf.set("ui.away", "look")
	redsf.set("ui.away", "menu")
end

redsf.on("key", function(e)
	if e.name ~= "P" then return end
	if open then close() else
		open, scene = true, first(pages[at][2])
		redsf.set("hud", 0)
		show()
	end
end)
redsf.on("ui.closed", close)
redsf.on("ui.row", function(e)
	local by = e.by == 0 and 1 or e.by
	if e.row == "page" then
		at = (at - 1 + by) % #pages + 1
		scene = first(pages[at][2])
	elseif e.row == "scene" then
		scene = (scene - 1 + by) % math.max(#pages[at][2], 1) + 1
	elseif e.row == "half" then
		half = not half
	else
		print(pages[at][1], pages[at][2][scene])
		return
	end
	show()
end)
print("press P for the pages of the game")
