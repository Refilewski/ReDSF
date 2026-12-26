-- Polecenia porównywania po stronie gry. Wysyła je most.py, wykonuje Lua gry; nic nie trafia na dysk.
-- Kolejność tworzenia auta i kamera: driversf-forza, tools/game/lua/dsfcars/clonetest.lua (MIT). Osie: x lewo, y góra, z przód; kierunek w stopniach, przód = (sin, 0, cos), jak w m6.
local D = rawget(_G, "DSF") or {}
rawset(_G, "DSF", D)

local function v(x, y, z, w) return vec.vector(x, y, z, w or 0) end
local function trio(a) return string.format("%.5f %.5f %.5f", a.x, a.y, a.z) end
local function rows(m) return trio(m[0]) .. " " .. trio(m[1]) .. " " .. trio(m[2]) .. " " .. trio(m[3]) end
-- Wartość albo opis błędu: brak jednego pola nie ma psuć całego opisu
local function try(f, ...)
	local r = { pcall(f, ...) }
	if r[1] then return r[2] end
	return "blad:" .. string.gsub(tostring(r[2]), "%s+", "_")
end
local function car() return type(localPlayer) == "table" and localPlayer.currentVehicle or nil end
local function need()
	local c = car()
	if not c then error("gracz nie siedzi teraz w aucie (Shift, menu albo scenka)", 0) end
	return c
end
-- Macierz gry zrobiona z naszych osi: wektory podmienione w macierzy z setYRotation
local function matrix(x, y, z, p)
	local m = setYRotation(math.atan2(z.x, z.z))
	m[0], m[1], m[2], m[3] = x, y, z, p
	return m
end
D.matrix, D.try, D.car, D.rows = matrix, try, car, rows

function D.stan()
	local c, out = car(), {}
	local function put(k, f) out[#out + 1] = k .. " " .. tostring(try(f)) end
	put("shift", function() return localPlayer.inZap end)
	put("czas", function() return simulation.getSpeed() end)
	put("kamera", function() return rows(game_camera.matrix) end)
	put("fov", function() return game_camera.fov end)
	put("widok", function() return localPlayer.cameraMode end)
	if c then
		put("car", function() return c.model_id end)
		put("pose", function() return rows(c.matrix) end)
		put("speed", function() return c.speed end)
		put("heading", function() local z = c.matrix[2] return math.deg(math.atan2(z.x, z.z)) end)
	end
	return table.concat(out, "\n")
end

-- Teleport tam, gdzie stoi auto w naszym silniku. Najpierw gra ma wczytać okolicę, dopiero potem auto rusza.
function D.teleport(x, y, z, deg)
	local c, h = need(), math.rad(deg)
	pcall(function() CityLockManager.CityLockState = "completelyUnlocked" CityLockManager.CityLockActive = true end)
	local m = setYRotation(h)
	m[3] = v(x, y, z, 1)
	D.gotowe = nil
	c.velocity = v(0, 0, 0)
	c:teleportToMatrix(m, function() end, function() end, function() D.gotowe = true end)
	return "ok"
end
-- Bez ściemnienia i bez czekania: na miejsce, które jest już wczytane
function D.ustaw(x, y, z, deg)
	try(GameVehicleResource.resetDamage, { gameVehicle = need().gameVehicle })
	local c = need()
	local m = setYRotation(math.rad(deg))
	m[3] = v(x, y, z, 1)
	c:teleport(m)
	c.velocity = v(0, 0, 0)
	return rows(c.matrix)
end

-- Bez podanego lakieru gra losuje, dlatego podajemy go zawsze.
-- Auto dla gracza: wczytanie modelu, postawienie obok obecnego, przesiadka, skasowanie poprzedniego.
-- Gdy gracz jest w Shifcie: kamera zjeżdża nad ulicę i auto staje pod nią. Kolejne kroki robi D.krok, postęp podaje D.auto_stan.
function D.auto(id, paint)
	local c = car()
	if c and not localPlayer.inZap and c.model_id == id and D.mam and D.mam.auto == c.gameVehicle and D.mam.lakier == paint then D.a = { stan = "gotowe" } return "ok" end
	D.a = { id = id, paint = paint, stan = "wczytuje", n = 0, stare = c }
	TrafficSpooler.RequestMissionVehicle(id)
	if localPlayer.inZap then localPlayer:SetZapLevel(1, nil, false, { forcedOut = true }) end
	addUserUpdateFunction("dsf_auto", function() local ok, e = pcall(D.krok) if not ok then D.a.stan = "blad " .. tostring(e) removeUserUpdateFunction("dsf_auto") end end, 1)
	return "ok"
end
function D.krok()
	local a = D.a
	a.n = a.n + 1
	if a.n > 1200 then error("za długo: " .. a.stan, 0) end
	if a.stan == "wczytuje" and TrafficSpooler.IsMissionVehicleLoaded(a.id) then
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
		a.nowe = vehicleManager.spawnVehicle({ modelID = a.id, position = p, heading = deg, initialVelocity = 0, snapToTerrain = true, shader = { [0] = a.paint } })
		if not a.nowe then error("gra nie postawiła auta " .. a.id, 0) end
		pcall(function() for i = 1, 3 do GameVehicleResource.setCharacterSpoolingEntityIndex(a.nowe.gameVehicle, i, "-1") end end)
		a.stan = "przesiadka"
		localPlayer:ZapIntoVehicle(a.nowe.gameVehicle, false, false, false, nil, { disableZapFlash = true })
	elseif a.stan == "przesiadka" and car() and car().gameVehicle == a.nowe.gameVehicle and not localPlayer.inZap then
		pcall(function() if a.stare and not a.stare:getTaskObject() then a.stare:delete() end end)
		a.stan, D.mam = "gotowe", { auto = a.nowe.gameVehicle, lakier = a.paint }
		removeUserUpdateFunction("dsf_auto")
	end
end
-- Nazwa nastroju, który gra ma teraz ustawiony
function D.nastroj() return tostring(moodSystem.moodStack[moodSystem.moodStack.n].name) end
function D.auto_stan() return D.a and D.a.stan or "nic" end

-- Pusta ulica i czysty ekran. Flagi menu gra sama przywraca, więc trzymamy je co klatkę.
local function auta(on)
	try(civilianTraffic.setTrafficOnOff, on)
	try(function() ParkedVehicles.SetEnabled(on) end)
	try(function() InterestingVehicleManager.Enable(on) end)
	local c = car()
	if c and not on then try(GameVehicleResource.ClearAreaOfVehicles, c.position, 250) end
end
-- Ten sam przełącznik co „Toggle Pedestrians” w menu twórców gry
local function piesi(on) try(on and characterManager.EnablePeds or characterManager.DisablePeds) end
-- Wyłącznik na stałe, osobno dla aut (jadących i zaparkowanych) i dla przechodniów; nil = bez zmian
function D.ruch(a, p)
	if a ~= nil then D.bez_aut = not a auta(a) end
	if p ~= nil then D.bez_pieszych = not p piesi(p) end
	return (D.bez_aut and "auta wyłączone" or "auta włączone") .. ", " .. (D.bez_pieszych and "przechodnie wyłączeni" or "przechodnie włączeni") .. ", " .. D.poscigi()
end
-- Pościgi policji: patrole i podejrzane auta te same przełączniki co w misjach gry. Gra sama je znów włącza (garaż, wyzwanie, koniec pościgu), więc co ok. sekundę pilnujemy.
local function poscigi(on)
	try(felony_patrollingVehicleManager.enablePatrollingVehicles, on)
	try(felony_suspiciousVehicleManager.enableSuspiciousVehicles, on)
end
local function trwa() return try(Getaway.IsAGetawayActive) == true or try(Chase.IsAChaseActive) == true end
function D.poscigi(on)
	if on ~= nil then
		D.z_poscigami = on
		removeUserUpdateFunction("dsf_poscigi")
		poscigi(on)
		if not on then
			local function stop() if trwa() then try(Getaway.StopAll) try(Chase.StopAll) end end
			stop()
			addUserUpdateFunction("dsf_poscigi", function() if localPlayer and not localPlayer.inCutscene then try(PatrollingVehicleManager.Enable, false) poscigi(false) stop() end end, 30)
		end
	end
	return (D.z_poscigami and "pościgi włączone" or "pościgi wyłączone") .. (trwa() and " (jeden trwa)" or "")
end
-- Na czas zdjęć i przejazdów: bez ruchu i bez napisów na ekranie, potem wraca to, co było ustawione
function D.cisza(on)
	auta(not on and not D.bez_aut)
	piesi(not on and not D.bez_pieszych)
	if on then
		addUserUpdateFunction("dsf_cisza", function() Menu.HideUI = 1 Menu.ShowHUD = 0 end, 1)
	else
		removeUserUpdateFunction("dsf_cisza")
		Menu.HideUI = 0
		Menu.ShowHUD = 1
	end
	return "ok"
end
function D.czas(x) simulation.setSpeed(x) return tostring(simulation.getSpeed()) end

-- Widoki debug jak u twórców gry (ich nastroje AmbientOnly, LightingOnly, TextureOnly), ale na nastroju, który teraz trwa.
-- D.nastroje: tabela moodList z pliku gry moods.lua, wczytuje ją most.py. Pole = nil zostawia wartość gry.
function D.widok(zmiany)
	local top = moodSystem.moodStack[moodSystem.moodStack.n]
	if not zmiany then
		Mood.removeMood("dsf_widok", 0)
		Mood.removeMood("dsf_widokIC", 0)
		return top.name
	end
	for i, key in ipairs({ "main", "incar" }) do
		local name
		for k, m in pairs(D.nastroje) do if rawequal(moodSystem[k], top[key]) or moodSystem[k] == top[key] then name = k end end
		if not name then error("nie znam nastroju " .. tostring(top.name), 0) end
		local t = {}
		for k, x in pairs(D.nastroje[name].lighting) do t[k] = x end
		for k, x in pairs(zmiany) do t[k] = x end
		if i == 1 then Mood.addMoodUserDefined(Mood.new(t), "dsf_widok", 1, 0, -1) else Mood.addMoodInCar(Mood.new(t), "dsf_widokIC", 1, 0, -1) end
	end
	return top.name
end

-- Własna kamera: skąd, dokąd (kierunek). Pole widzenia zostaje z kamery gry, chyba że podane.
function D.oko(ex, ey, ez, dx, dy, dz, fov)
	local n = math.sqrt(dx * dx + dy * dy + dz * dz)
	local zx, zy, zz = -dx / n, -dy / n, -dz / n
	n = math.sqrt(zx * zx + zz * zz)
	local xx, xz = zz / n, -zx / n
	local m = matrix(v(xx, 0, xz), v(zy * xz, zz * xx - zx * xz, -zy * xx), v(zx, zy, zz), v(ex, ey, ez, 1))
	if not D.kamera then
		D.kamera = CameraSystem.CreateCamera()
		D.kamera.fov = game_camera.fov
	end
	D.kamera.matrix = m
	if fov then D.kamera.fov = fov end
	game_camera.viewport = nil
	D.kamera.viewport = 0
	CameraSystem.EnableLuaDebugCameras(true)
	return rows(D.kamera.matrix)
end
function D.oko_koniec()
	if not D.kamera then return "ok" end
	CameraSystem.EnableLuaDebugCameras(false)
	D.kamera.viewport = nil
	game_camera.viewport = 0
	pcall(function() D.kamera:delete() end)
	D.kamera = nil
	return "ok"
end
if rawget(_G, "addUserUpdateFunction") then D.poscigi(D.z_poscigami or false) end -- domyślnie wyłączone, żeby policja nie psuła porównań
return "ok"
