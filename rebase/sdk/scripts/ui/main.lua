-- A mod with an interface of its own: a board with the speed, and a menu that opens with U. Arrows, Enter and Esc, the mouse or the pad.
-- The screen is 720 high and redsf.get("ui.wide") wide. Everything there is: mod.bat names, docs/SDK.md, "An interface of its own"
local hours = { "day", "sunset", "night" }
local hour, slow, board = 1, false, true

-- pieces named "board.…" go away together with "board"
local function draw()
	if not board then
		redsf.set("ui.away", "board")
		return
	end
	local kmh = math.abs(redsf.get("car.speed")) * 3.6
	redsf.set("ui.panel", "board", 40, 360, 220, 64)
	redsf.set("ui.text", "board.speed", 56, 388, 18, string.format("%.0f km/h", kmh))
	redsf.set("ui.bar", "board.bar", 56, 400, 188, 8, kmh / 250)
	if kmh > 200 then redsf.set("ui.colour", "board.bar", 1, 0.25, 0.15, 1) else redsf.set("ui.colour", "board.bar", 1, 0.7, 0.1, 1) end
end

-- the same again changes the words of a row
local function rows()
	redsf.set("ui.row", "main", "hour", "Time of day", hours[hour])
	redsf.set("ui.row", "main", "slow", "Slow motion", slow and "on" or "off")
	redsf.set("ui.row", "main", "board", "Speed board", board and "on" or "off")
	redsf.set("ui.row", "main", "repair", "Repair the car", "")
	redsf.set("ui.row", "main", "close", "Close", "")
end

redsf.on("key", function(e)
	if e.name ~= "U" then return end
	redsf.set("ui.menu", "main", "My menu")
	rows()
end)

-- by: 0 Enter or a click, -1 left, 1 right (only rows with a value)
redsf.on("ui.row", function(e)
	if e.row == "hour" then
		hour = (hour - 1 + (e.by == 0 and 1 or e.by)) % #hours + 1
		redsf.set("style", "hour", hours[hour])
	elseif e.row == "slow" then
		slow = not slow
		redsf.set("world.pace", slow and 0.4 or 1)
	elseif e.row == "board" then
		board = not board
	elseif e.row == "repair" then
		redsf.set("car.repair")
		redsf.set("message", "As good as new", 2)
	elseif e.row == "close" then
		redsf.set("ui.away", "main")
		return
	end
	rows()
end)

redsf.on("step", draw)
print("press U for the menu")
