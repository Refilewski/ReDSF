-- The game's side of the comparison. bridge.py sends it, the game's Lua runs it; nothing is written to the disk.
-- The order of making a car, and the camera: driversf-forza, tools/game/lua/dsfcars/clonetest.lua (MIT). Axes: x left, y up, z forward; heading in degrees, forward = (sin, 0, cos), as in our engine.
local D = rawget(_G, "DSF") or {}
rawset(_G, "DSF", D)

local function v(x, y, z, w) return vec.vector(x, y, z, w or 0) end
local function trio(a) return string.format("%.5f %.5f %.5f", a.x, a.y, a.z) end
local function rows(m) return trio(m[0]) .. " " .. trio(m[1]) .. " " .. trio(m[2]) .. " " .. trio(m[3]) end
-- A value or a description of the error: one missing field must not spoil the whole description
local function try(f, ...)
	local r = { pcall(f, ...) }
	if r[1] then return r[2] end
	return "error:" .. string.gsub(tostring(r[2]), "%s+", "_")
end
local function car() return type(localPlayer) == "table" and localPlayer.currentVehicle or nil end
local function need()
	local c = car()
	if not c then error("the player is not in a car now (Shift, menu or a cutscene)", 0) end
	return c
end
-- A matrix of the game made from our axes: the vectors are replaced in a matrix from setYRotation
local function matrix(x, y, z, p)
	local m = setYRotation(math.atan2(z.x, z.z))
	m[0], m[1], m[2], m[3] = x, y, z, p
	return m
end
D.matrix, D.try, D.car, D.rows = matrix, try, car, rows

function D.state()
	local c, out = car(), {}
	local function put(k, f) out[#out + 1] = k .. " " .. tostring(try(f)) end
	put("shift", function() return localPlayer.inZap end)
	put("time", function() return simulation.getSpeed() end)
	put("camera", function() return rows(game_camera.matrix) end)
	put("fov", function() return game_camera.fov end)
	put("view", function() return localPlayer.cameraMode end)
	if c then
		put("car", function() return c.model_id end)
		put("pose", function() return rows(c.matrix) end)
		put("speed", function() return c.speed end)
		put("heading", function() local z = c.matrix[2] return math.deg(math.atan2(z.x, z.z)) end)
	end
	return table.concat(out, "\n")
end

-- A teleport to the place of the car in our engine. The game loads the surroundings first, the car moves after that.
function D.teleport(x, y, z, deg)
	local c, h = need(), math.rad(deg)
	pcall(function() CityLockManager.CityLockState = "completelyUnlocked" CityLockManager.CityLockActive = true end)
	local m = setYRotation(h)
	m[3] = v(x, y, z, 1)
	D.arrived = nil
	c.velocity = v(0, 0, 0)
	c:teleportToMatrix(m, function() end, function() end, function() D.arrived = true end)
	return "ok"
end
-- Without the fade and the waiting: to a place that is already loaded
function D.put(x, y, z, deg)
	try(GameVehicleResource.resetDamage, { gameVehicle = need().gameVehicle })
	local c = need()
	local m = setYRotation(math.rad(deg))
	m[3] = v(x, y, z, 1)
	c:teleport(m)
	c.velocity = v(0, 0, 0)
	return rows(c.matrix)
end

-- Without a given paint the game picks a random one, so it is always given.
-- A car for the player: load the model, put it next to the present one, change over, delete the old one.
-- When the player is in Shift, the camera comes down over a street and the car appears under it. D.step does the steps, D.car_progress tells how far it is.
function D.change_car(id, paint)
	local c = car()
	if c and not localPlayer.inZap and c.model_id == id and D.mine and D.mine.car == c.gameVehicle and D.mine.paint == paint then D.a = { stage = "ready" } return "ok" end
	D.a = { id = id, paint = paint, stage = "loading", n = 0, old = c }
	TrafficSpooler.RequestMissionVehicle(id)
	if localPlayer.inZap then localPlayer:SetZapLevel(1, nil, false, { forcedOut = true }) end
	addUserUpdateFunction("dsf_car", function() local ok, e = pcall(D.step) if not ok then D.a.stage = "error " .. tostring(e) removeUserUpdateFunction("dsf_car") end end, 1)
	return "ok"
end
function D.step()
	local a = D.a
	a.n = a.n + 1
	if a.n > 60000 then error("too long: " .. a.stage, 0) end -- steps, not seconds: files load no faster when the clock runs faster. pair.py waits 25 real seconds
	if a.stage == "loading" and TrafficSpooler.IsMissionVehicleLoaded(a.id) then
		local p, deg = nil, 0
		if localPlayer.inZap then
			if zapcontroller.getClosestCameraZapLevel(localPlayer.localID) > 1.05 or a.n < 30 then return end
			p = zapcontroller.ZapCameraGetTargetPos()
			p = v(p.x, p.y + 1, p.z, 1)
		else
			local m = car().matrix
			p, deg = v(m[3].x + m[0].x * 4, m[3].y + 0.5, m[3].z + m[0].z * 4, 1), math.deg(math.atan2(m[2].x, m[2].z))
			localPlayer:SetZapLevel(1, nil, false, { forcedOut = true })
		end
		a.new = vehicleManager.spawnVehicle({ modelID = a.id, position = p, heading = deg, initialVelocity = 0, snapToTerrain = true, shader = { [0] = a.paint } })
		if not a.new then error("the game did not make the car " .. a.id, 0) end
		pcall(function() for i = 1, 3 do GameVehicleResource.setCharacterSpoolingEntityIndex(a.new.gameVehicle, i, "-1") end end)
		a.stage = "changing"
		localPlayer:ZapIntoVehicle(a.new.gameVehicle, false, false, false, nil, { disableZapFlash = true })
	elseif a.stage == "changing" and car() and car().gameVehicle == a.new.gameVehicle and not localPlayer.inZap then
		pcall(function() if a.old and not a.old:getTaskObject() then a.old:delete() end end)
		a.stage, D.mine = "ready", { car = a.new.gameVehicle, paint = a.paint }
		removeUserUpdateFunction("dsf_car")
	end
end
-- The mood that the game has now
function D.mood() return tostring(moodSystem.moodStack[moodSystem.moodStack.n].name) end
function D.car_progress() return D.a and D.a.stage or "nothing" end

-- An empty street and a clean screen. The game puts its menu flags back, so they are held every frame.
local function cars(on)
	try(civilianTraffic.setTrafficOnOff, on)
	try(function() ParkedVehicles.SetEnabled(on) end)
	try(function() InterestingVehicleManager.Enable(on) end)
	local c = car()
	if c and not on then try(GameVehicleResource.ClearAreaOfVehicles, c.position, 250) end
end
-- The same switch as "Toggle Pedestrians" in the menu of the game's makers
local function people(on) try(on and characterManager.EnablePeds or characterManager.DisablePeds) end
-- Off for good, separately for cars (moving and parked) and pedestrians; nil = no change
function D.traffic(a, p)
	if a ~= nil then D.no_cars = not a cars(a) end
	if p ~= nil then D.no_people = not p people(p) end
	return (D.no_cars and "cars off" or "cars on") .. ", " .. (D.no_people and "pedestrians off" or "pedestrians on") .. ", " .. D.pursuits()
end
-- Police pursuits: patrols and suspicious cars, the same switches as in the game's missions. The game turns them on again itself (garage, challenge, end of a pursuit), so this is repeated about every second.
local function pursuits(on)
	try(felony_patrollingVehicleManager.enablePatrollingVehicles, on)
	try(felony_suspiciousVehicleManager.enableSuspiciousVehicles, on)
end
-- That second was long enough for a siren and a police car (seen by the user, 2026-12-30), so a pursuit of the free drive does not even begin: patrols and suspicious cars start it with startFelony
-- (which also switches the damage of the car off, so it has to be stopped before that), anybody else with Start. Those of missions begin as always, and D.chase goes past it
local begin = rawget(_G, "DSF_begin") or not rawget(_G, "Getaway") and {} or { Getaway = Getaway.Start, Chase = Chase.Start, patrol = felony_patrollingVehicleManager.startFelony, suspicious = felony_suspiciousVehicleManager.startFelony }
rawset(_G, "DSF_begin", begin)
local function refused(free) if free and not DSF.with_pursuits then DSF.refused = (DSF.refused or 0) + 1 return true end end
for name, start in pairs({ Getaway = begin.Getaway, Chase = begin.Chase }) do
	rawset(_G[name], "Start", function(a, b, kind, ...) if not refused(kind == "Freedrive") then return start(a, b, kind, ...) end end)
end
for name, start in pairs({ felony_patrollingVehicleManager = begin.patrol, felony_suspiciousVehicleManager = begin.suspicious }) do
	rawset(_G[name], "startFelony", function(...) if not refused(not try(localPlayer.getTaskObject, localPlayer)) then return start(...) end end)
end
local function under_way() return try(Getaway.IsAGetawayActive) == true or try(Chase.IsAChaseActive) == true end
function D.pursuits(on)
	if on ~= nil then
		D.with_pursuits = on
		removeUserUpdateFunction("dsf_pursuits")
		pursuits(on)
		if not on then
			local function stop() if under_way() then try(Getaway.StopAll) try(Chase.StopAll) end end
			stop()
			addUserUpdateFunction("dsf_pursuits", function() if localPlayer and not localPlayer.inCutscene then try(PatrollingVehicleManager.Enable, false) pursuits(false) stop() end end, 30)
		end
	end
	return (D.with_pursuits and "pursuits on" or "pursuits off") .. (under_way() and " (one is under way)" or "")
end
-- For photos and drives: no traffic and nothing written on the screen, then back to what was set
function D.quiet(on)
	cars(not on and not D.no_cars)
	people(not on and not D.no_people)
	if on then
		addUserUpdateFunction("dsf_quiet", function() Menu.HideUI = 1 Menu.ShowHUD = 0 end, 1)
	else
		removeUserUpdateFunction("dsf_quiet")
		Menu.HideUI = 0
		Menu.ShowHUD = 1
	end
	return "ok"
end
-- For scenes (both.py): the values that only Lua knows, in the words of a .play script
function D.look()
	local p, out = localPlayer, {}
	local function put(k, f) local x = try(f) if x == true then x = 1 elseif not x then x = 0 end out[#out + 1] = k .. "=" .. tostring(x) end
	put("shift", function() return p.inZap end)
	put("car", function() return p.currentVehicle and p.currentVehicle.model_id end)
	put("level", function() return p.inZap and zapcontroller.getTargetZapLevel(p.localID) end)
	put("boost", function() return p.abilityPoints end)
	put("up", function() return p.currentVehicle and p.currentVehicle.gameVehicle.matrix[1].y end)
	put("righting", function() return p.selfRighting end)
	put("boosting", function() return AbilityController.isAbilityActive("nitro") end)
	put("ram", function() return abilities.ram.getState(p.localID) end)
	put("chase", function() return Getaway.IsAGetawayActive() end)
	put("cops", function() return p.currentVehicle and Getaway.IsBeingChased(p.currentVehicle.gameVehicle) and Getaway.NumberOfChasers(p.currentVehicle.gameVehicle) end)
	put("aimed", function() local v = p.inZap and zapcontroller.GetTargetedGameVehicle(p.localID) return v and v.model_id end)
	-- the police cars of D.chase, seen from the player's car: metres ahead, metres to its left (the x axis), m/s, damage
	local c = D.after and p.currentVehicle
	if c then
		local m = c.gameVehicle.matrix
		for i, one in ipairs(D.after) do
			try(function()
				local q, w = one.position, c.gameVehicle.position
				local x, z = q.x - w.x, q.z - w.z
				if x * x + z * z > 1e6 then return end -- gone: its place reads 0, 0
				local f = one.velocity
				out[#out + 1] = string.format("c%dz=%.2f c%dx=%.2f c%dv=%.2f c%dd=%.3f", i, x * m[2].x + z * m[2].z, i, x * m[0].x + z * m[0].z, i, math.sqrt(f.x * f.x + f.z * f.z), i, one.damage)
			end)
		end
	end
	return table.concat(out, " ")
end
-- The same way as the key goes (controllerinterface.lua of the game), so it also costs what it costs. startAbility alone is free
function D.ability(name, on)
	local c = car()
	if not c or not on and not c.abilityActive then return "nothing to do" end
	if on then c:triggerAbility(function() end, name, localPlayer.localID) return "pressed" end
	c:stopAbility(localPlayer.localID)
	return "let go"
end
-- Shift as with the key: up, or down into the car that is meant
function D.shift()
	local p = localPlayer
	if not p.inZap then p:SetZapLevel(1) return "up" end
	local v = zapcontroller.GetTargetedGameVehicle(p.localID)
	if not v then error("no car is meant", 0) end
	p:ZapIntoVehicle(v, false, false, false)
	return "into " .. tostring(v.model_id)
end
-- Turned about its own length by so many degrees, and a metre higher, as `roll` of play.rs
function D.roll(x)
	local c = need()
	local m, a = c.matrix, math.rad(x)
	local s, k = math.sin(a), math.cos(a)
	local r, u, z, p = m[0], m[1], m[2], m[3]
	local w = c.velocity
	w = v(w.x, w.y, w.z)
	c:teleport(matrix(v(r.x * k + u.x * s, r.y * k + u.y * s, r.z * k + u.z * s), v(u.x * k - r.x * s, u.y * k - r.y * s, u.z * k - r.z * s), v(z.x, z.y, z.z), v(p.x, p.y + 1, p.z, 1)))
	c.velocity = w -- a teleport alone stops it
	return "ok"
end
function D.speed(x)
	local c = need()
	local z = c.matrix[2]
	c.velocity = v(z.x * x, z.y * x, z.z * x)
	return "ok"
end
-- Police cars from behind: the order of the makers' own test function (debug.lua of the game, spawnChaser), in our words
function D.chase(n)
	local mine, all = need().gameVehicle, {}
	removeUserUpdateFunction("dsf_pursuits")
	for i = 1, n do all[i] = { modelID = 271 } end
	local made = Spawn.Spawn({ type = "BehindVehicle", vehicle = mine, direction = "with", position = "randomLane", vehicles = all })
	begin.Getaway(mine, nil, "Freedrive", nil)
	local k = 0
	D.after = {}
	-- the game tells its scripts of each car that joins, also of those that it makes itself
	local told = rawget(_G, "DSF_chaserAdded") or felony_getaway.chaserAdded
	rawset(_G, "DSF_chaserAdded", told)
	felony_getaway.chaserAdded = function(a, one, ...) if D.after then table.insert(D.after, one) end return told(a, one, ...) end
	for _, one in ipairs(made or {}) do
		vehicleManager.registerVehicle({ gameVehicle = one })
		Getaway.AddChaser(mine, one)
		k = k + 1
	end
	return k .. " cars"
end
-- Everything that an earlier scene may have left behind
function D.fresh()
	try(Getaway.StopAll)
	try(Chase.StopAll)
	D.mine, D.after = nil, nil
	try(function() localPlayer.abilityPoints = 100 end)
	return "ok"
end
function D.time(x) simulation.setSpeed(x) return tostring(simulation.getSpeed()) end

-- Debug views like those of the game's makers (their moods AmbientOnly, LightingOnly, TextureOnly), but on the present mood.
-- D.moods: the table moodList from the game's moods.lua, sent by pair.py. A field that is nil keeps the game's value.
function D.view(changes)
	local top = moodSystem.moodStack[moodSystem.moodStack.n]
	if not changes then
		Mood.removeMood("dsf_view", 0)
		Mood.removeMood("dsf_viewIC", 0)
		return top.name
	end
	for i, key in ipairs({ "main", "incar" }) do
		local name
		for k, m in pairs(D.moods) do if rawequal(moodSystem[k], top[key]) or moodSystem[k] == top[key] then name = k end end
		if not name then error("unknown mood " .. tostring(top.name), 0) end
		local t = {}
		for k, x in pairs(D.moods[name].lighting) do t[k] = x end
		for k, x in pairs(changes) do t[k] = x end
		if i == 1 then Mood.addMoodUserDefined(Mood.new(t), "dsf_view", 1, 0, -1) else Mood.addMoodInCar(Mood.new(t), "dsf_viewIC", 1, 0, -1) end
	end
	return top.name
end

-- A camera of our own: from where and in which direction. The field of view stays from the game's camera unless given.
function D.eye(ex, ey, ez, dx, dy, dz, fov)
	local n = math.sqrt(dx * dx + dy * dy + dz * dz)
	local zx, zy, zz = -dx / n, -dy / n, -dz / n
	n = math.sqrt(zx * zx + zz * zz)
	local xx, xz = zz / n, -zx / n
	local m = matrix(v(xx, 0, xz), v(zy * xz, zz * xx - zx * xz, -zy * xx), v(zx, zy, zz), v(ex, ey, ez, 1))
	if not D.camera then
		D.camera = CameraSystem.CreateCamera()
		D.camera.fov = game_camera.fov
	end
	D.camera.matrix = m
	if fov then D.camera.fov = fov end
	game_camera.viewport = nil
	D.camera.viewport = 0
	CameraSystem.EnableLuaDebugCameras(true)
	return rows(D.camera.matrix)
end
function D.eye_off()
	if not D.camera then return "ok" end
	CameraSystem.EnableLuaDebugCameras(false)
	D.camera.viewport = nil
	game_camera.viewport = 0
	pcall(function() D.camera:delete() end)
	D.camera = nil
	return "ok"
end
if rawget(_G, "addUserUpdateFunction") then D.pursuits(D.with_pursuits or false) end -- off by default, so that the police do not spoil comparisons
return "ok"
