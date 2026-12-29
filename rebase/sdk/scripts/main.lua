-- A first script: a counter for jumps, slow motion in the air, rain by night on a key, a boost that never runs dry after a hard hit.
-- What can be read, changed and heard of: mod.bat names. The language is Luau, a Lua: https://luau.org
local best = tonumber(redsf.kept("best")) or 0 -- kept from one start to the next
local hits, night = 0, false

local function show()
	redsf.set("text", "best", 40, 120, 18, string.format("Longest jump %.2f s    hits %d", best, hits))
	redsf.set("text.colour", "best", 1, 0.8, 0.2, 1)
end

redsf.on("air", function() redsf.set("world.pace", 0.6) end)

redsf.on("landed", function(e)
	redsf.set("world.pace", 1)
	redsf.set("message", string.format("%.2f s in the air", e.time), 2)
	if e.time > best then
		best = e.time
		redsf.keep("best", best)
	end
	show()
end)

redsf.on("hit", function(e)
	hits = hits + 1
	if e.force > 5 then redsf.set("boost.points", redsf.get("boost.full")) end
	show()
end)

redsf.on("key", function(e)
	if e.name ~= "N" then return end
	night = not night
	if night then
		redsf.set("style", "hour", "night")
		redsf.set("style", "weather", "rain")
	else
		redsf.set("style.back")
	end
end)

-- once a picture; dt: seconds since the last one
redsf.on("step", function(dt)
	if redsf.get("car.wheels") > 0 then redsf.set("world.pace", 1) end
end)

show()
print("the first script runs, ReDSF scripts", redsf.version)
