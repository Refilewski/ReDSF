-- The engine's side for the game's own scripts: their loader, the roads, the start of a session, the player's car, and what is not built.
-- It stands on rebase/missions/{vec,engine,world}.lua, which the tools use too. Loaded after them by mod.rs.
-- Parts of pull request 13 by masterpasta2009 (Lewis Vigus).
local I = engine.impl
local compile, trace, hook, gc = loadstring, debug.traceback, debug.sethook, collectgarbage
local standard = { debug = debug, string = string, math = math, table = table }
function require(name) return assert(standard[name], "no module " .. tostring(name)) end
-- The game sets the pause of the collector so low that Lua 5.1.2 never comes back from a step
function collectgarbage(what, value) if what == "setpause" then return 200 end return gc(what or "collect", value or 0) end
print = function() end
world.say = print

---------------------------------------------------------------- what is not built
-- A function that only shows, plays or writes something down may be missing: the rules of a mission do not change by it, and it is counted in `missing`.
-- Every other one stops the mission with its name. Nothing is ever said to have worked that did not.
missing = {}
local strict = false
local harmless = {
  -- pictures and words on the screen; what the HUD of ReDSF needs is taken from the scripts below
  Menu = true, minimap = true, EBoard = true, HUD = true, Hud = true, RouteArrowsManager = true, feedback = true,
  -- sound and voices
  Sound = true, OneShotSound = true, Commentary = true, Music = true, Radio = true, SoundEvent = true,
  -- statistics, online presence, prizes of the shop
  GameplayTracking = true, Presence = true, RichPresence = true, Achievements = true, Trophies = true, NetworkLog = true, UPlay = true, Uplay = true,
}
-- Single functions. They tell the engine something (which car to watch, what to load, a name for the log) and give nothing back that a rule uses
local harmlessOnes = {}
for name in ([[
  GameVehicleResource.setHiddenFromAIs GameVehicleResource.setTrail GameVehicleResource.setTrailColour GameVehicleResource.spoolOccupants
  PatrollingVehicleManager.Enable PatrollingVehicleManager.SetVehicleToWatch SuspiciousVehicleManager.Enable SuspiciousVehicleManager.SetVehicleToWatch TrafficEventsManager.SetEnable
  VehicleLodSpooler.RequestVehicle civilianTraffic.RemoveVehicleFromCarrier spoolsystem.SetSpoolCentreAttachment InteractiveIconsManager.addIcon PIP.Deactivate
  localPlayerManagerReflection.setBlockWagglePrompt localPlayerManagerReflection.setCurrentVehicle localPlayerManagerReflection.setInZap localPlayerManagerReflection.setWaggleStickPrompt
  localPlayerManagerReflection.setWreckedAutoZap localPlayerManagerReflection.update
  vehicleManagerCoreReflection.registerVehicle vehicleManagerCoreReflection.setIsLocal vehicleManagerCoreReflection.synchNetworkVars vehicleManagerCoreReflection.update
  scoringSystem.SetGameVehicle scoringSystem.SetDareDriftBarProgression scoringSystem.SetDareJumpBarProgression
  zapcontroller.exitZapCB zapcontroller.setZapSlowMotionMultiplier Chase.EnableHud Getaway.EnableHud PatrollingVehicleManager.EnableHud SuspiciousVehicleManager.EnableHud
  ProfileSettings.TriggerAutoSave
]]):gmatch("%S+") do harmlessOnes[name] = true end
-- What is known without being built: one player, no replay, and no chase that the scripts lead (the police of ReDSF is its own, police.rs)
local function never() return false end
for _, name in ipairs { "Network.isOnlineGame", "Network.isSplitScreenMode", "ReplaySystem.IsPlayingBack", "Chase.IsAChaser", "Chase.IsAChaseActive", "Getaway.IsAGetawayActive" } do
  local lib, f = name:match("(.+)%.(.+)")
  I[lib] = I[lib] or {}
  I[lib][f] = never
end
local miles = missionMiles
I.ProfileSettings.DisplayInMPH = function() return miles end
-- Each hint is remembered by its number; world.lua keeps only the last one. Not written to the disk
local shown = {}
I.ProfileSettings.SetToolTipShown = function(id) shown[id] = true end
I.ProfileSettings.GetToolTipShown = function(id) return shown[id] or false end
I.zapcontroller.GetTargetedGameVehicle = function() return nil end -- cars picked in Shift are not told to the scripts before the player sits in them
function engine.unbuilt(full)
  missing[full] = (missing[full] or 0) + 1
  if strict and not harmless[full:match("^[^.]+")] and not harmlessOnes[full] then error("not built in ReDSF: " .. full, 3) end
end
function mission_missing()
  local out = {}
  for name in pairs(missing) do out[#out + 1] = name end
  for name in pairs(engine.unknown) do out[#out + 1] = "unknown " .. name end
  table.sort(out)
  return out
end
-- world.lua pretends some things so that the tools can run whole missions without an engine: cars that drive themselves, cutscenes that end, things that stand nowhere.
-- While a session starts they help; from then on they count as not built.
local function no_pretending()
  for _, lib in ipairs { "ActiveLifeAI", "Cutscene", "PropSystem", "Spawn" } do
    for name in pairs(I[lib] or {}) do I[lib][name] = nil end
  end
  strict = true
end

---------------------------------------------------------------- the scripts' own loader
local packages = {}
for key, bytes in pairs(missionChunks) do
  local pkg, path = key:match("^([^:]+):(.+)$")
  local files = packages[pkg] or {}
  packages[pkg] = files
  files[path] = bytes
  files[path:match("^common/(.+)$") or path:match("^modes/[^/]+/(.+)$") or path] = bytes
end
for pkg, files in pairs(packages) do
  local mode = pkg:match("^scripts(.+)$")
  if mode and not files["filelist.lua"] then files["filelist.lua"] = files[mode .. "filelist.lua"] end
end
missionChunks = nil
local open
I.ScriptLoader = {
  ri_openScriptPackage = function(path)
    open = path:lower():match("(scripts[%w_]+)%.fchunk")
    if not open or not packages[open] then error("no package of scripts " .. tostring(path)) end
  end,
  ri_closeScriptPackage = function() open = nil end,
  ri_scriptPackageLoaded = function() return open ~= nil end,
  ri_loadfile = function(name)
    local path = name:lower():gsub("\\", "/"):gsub("^media/luascripts/", ""):gsub("/+", "/")
    local bytes = open and packages[open][path] or packages.scriptsluascripts[path]
    if not bytes then return "no script " .. path, nil end
    local f, err = compile(bytes, "@" .. path)
    return err, f
  end,
}
engine.install()
MediaPath = "Media\\"

-- An error in a script stops the step that it happened in, and the step tells Rust
local broken
function protect(what, f, ...)
  local args = { ... }
  local budget = 50
  hook(function() budget = budget - 1; if budget < 0 then hook(); error("a loop without an end", 2) end end, "", 1000000)
  local good, err = xpcall(function() return f(unpack(args)) end, function(e) return trace(tostring(e), 2) end)
  hook()
  if not good and not broken then broken = what .. ": " .. err end
  return good
end
local function check() if broken then local e = broken; broken = nil; error(e, 0) end end
function loadfile(path) local err, f = ScriptLoader.ri_loadfile(path); return f, err end
function open_script(path)
  local f, err = loadfile(MediaPath .. "LuaScripts\\" .. path)
  if not f then error(err) end
  return protect(path, f)
end
loadstring, load = nil, nil

---------------------------------------------------------------- the city (world.rs)
I.physics.LineCheck = function(p)
  local at, way, far = p.Position, p.Heading, p.Length or 0
  if not at or not way then error("LineCheck without a place or a direction") end
  local hit, d, x, y, z = missionLineCheck(at.x, at.y, at.z, way.x, way.y, way.z, far)
  return { Hit = hit, Intercept = d, Normal = vec.vector(x, y, z, 0), Position = vec.vector(at.x + way.x * d, at.y + way.y * d, at.z + way.z * d, 1) }
end
local atlas = I.Atlas
atlas.ClosestRoadIndexAndDistanceAlong = function(p) return missionRoadClosest(p.x, p.y, p.z) end
atlas.RoadLength = function(id) return (missionRoadInfo(id)) end
atlas.AverageRoadWidth = function(id) return (select(2, missionRoadInfo(id))) end
atlas.DoesRoadHaveDrivingLanes = function(id) return select(3, missionRoadInfo(id)) ~= 0 end
atlas.RoadPositionAtDistanceAlong = function(id, s) local x, y, z = missionRoadAt(id, s); return vec.vector(x, y, z, 1) end
atlas.RoadTransformationAtDistanceAlongAndDistanceAcross = function(id, s, across)
  local x, y, z, a, b, c = missionRoadAt(id, s)
  local m = vec.matrix()
  m[0], m[1], m[2] = vec.vector(c, 0, -a, 0), vec.vector(0, 1, 0, 0), vec.vector(a, b, c, 0)
  m[3] = vec.vector(x + c * (across or 0), y, z - a * (across or 0), 1)
  return m
end
atlas.TableOfExitsAtExtremityOfRoadIndex = function(id, side) return missionRoadExits(id, side == "End" and 1 or 0) end
-- Lines of the scripts that ask about a car they have not yet: no car is near nothing
for _, name in ipairs { "withinSweptRadius", "withinRadius" } do
  local near = I.GameVehicleResource[name]
  local second = name == "withinRadius" and 2 or 3
  I.GameVehicleResource[name] = function(...)
    if not (...) or not (select(second, ...)) then return false end
    return near(...)
  end
end
local camera = I.CameraSystem.CreateCamera
I.CameraSystem.CreateCamera = function(...)
  local c = camera(...)
  function c:newBehaviour(name) self.behaviour = name end
  function c:deleteBehaviour() self.behaviour = nil end
  return c
end

---------------------------------------------------------------- the player's car
-- It is driven by Rust: here it only stands where the physics put it
world.drive = function() local gv = mission_car(); if gv then I.player.position = gv.position end end
world.player_target = nil
function mission_car() return localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle end
local function pose(gv, x, y, z, heading, speed, damage)
  world.set_pose(gv, vec.vector(x, y, z, 1), heading)
  -- metres a second, all of them: the scripts turn displayedSpeed into miles themselves (daregoals.lua multiplies it by 2.236)
  gv.speed, gv.speedAlongHeading, gv.displayedSpeed, gv.damage = speed, speed, speed, damage
  gv.velocity[0], gv.velocity[1], gv.velocity[2] = math.sin(heading) * speed, 0, math.cos(heading) * speed
end
local function seat(gv)
  local vehicle = vehicleManager.vehiclesByGameVehicle[gv] or vehicleManager.registerVehicle { gameVehicle = gv }
  if not localPlayer.inZap then localPlayer:SetZapLevel(1, nil, true) end
  localPlayer:SetZapLevel(0, vehicle, true, { disableZapFlash = true, playerInstigated = true })
  world.tick()
  check()
  if mission_car() ~= gv then error("the player did not get into the car") end
end
-- Another car under the player, as after Shift
function mission_take(model, x, y, z, heading, speed, damage)
  local here = mission_car()
  if here and not localPlayer.inZap and here.model_id == model then return pose(here, x, y, z, heading, speed, damage) end
  local gv = I.GameVehicleResource.create { Model_Id = model, Position = vec.vector(x, y, z, 1), Heading = heading }
  pose(gv, x, y, z, heading, speed, damage)
  seat(gv)
end
function mission_rise() if not localPlayer.inZap then localPlayer:SetZapLevel(1, nil, true); world.tick(); check() end end
local pads, controls = I.controller.getPad, {}
I.controller.getPad = function(...)
  local p = pads(...)
  function p:status(button)
    local v = controls[button] or 0
    if math.abs(v) > 0.01 then return "Pressed", v end
    return "None", 0
  end
  return p
end
-- boost, ram: whether they work at this moment, not whether the button is held
local working = {}
I.AbilityController.isAbilityActive = function(name)
  if working[name] == nil then error("not built in ReDSF: ability " .. tostring(name)) end
  return working[name]
end
function mission_input(gas, brake, steer, hand, boost, ram)
  working.nitro, working.ram = boost, ram
  controls.Vehicle_Accelerate, controls.Vehicle_Reverse, controls.Vehicle_Brake, controls.Vehicle_Steer = gas, brake, brake, steer
  controls.Vehicle_HandBrake, controls.Activate_Boost, controls.Activate_Ram = hand and 1 or 0, boost and 1 or 0, ram and 1 or 0
end

---------------------------------------------------------------- blows
-- GameVehicleResource.RegisterCollisionCallback{gameVehicle, callbackFunction, minimumForce, typeOfHit}: a blow is told when it is strong enough and of that kind (Driver.exe 0x62C9F0).
-- What the callback gets: 0x62D040. Four of its fields are not built: reading one stops the mission.
local unheard = { ObjectPreColVelocity = true, CollidedObjectPreColVelocity = true, WhereIHit = true, GameVehicleResponsibleForCollision = true }
local listeners = {}
I.GameVehicleResource.RegisterCollisionCallback = function(s)
  if type(s.callbackFunction) ~= "function" then error("a collision callback without a function") end
  listeners[s] = { car = s.gameVehicle, tell = s.callbackFunction, least = s.minimumForce or 0, kind = s.typeOfHit }
  return 0
end
I.GameVehicleResource.UnRegisterCollisionCallback = function(s) listeners[s] = nil end
local strangers = setmetatable({}, { __mode = "v" })
-- kind: Vehicle or Static; force: N s; up, along: height of the push in the world and on the car's own axis; side: where the car was hit
function mission_blow(kind, force, up, along, side, id, model)
  local mine = mission_car()
  if not mine then return end
  local other
  if kind == "Vehicle" then
    other = strangers[id]
    if not other then
      other = world.object("GameVehicle", { uid = -id, model_id = model, damage = 0, isValid = true, owner = "Traffic" })
      strangers[id] = other
    end
  end
  local now = {}
  for s, l in pairs(listeners) do
    if l.car == mine and force >= l.least and (not l.kind or l.kind == kind) then now[#now + 1] = l end
  end
  for _, l in ipairs(now) do
    local told = { GameVehicle = mine, CollidedGameVehicle = other, Force = force, Time = world.time, Type = kind, WhereIWasHit = side, CollidedNormalY = up, CollidedNormalDotVehicleY = along }
    setmetatable(told, { __index = function(_, name) if unheard[name] then error("not built in ReDSF: collision field " .. name, 2) end end })
    protect("a blow", l.tell, told)
  end
  check()
end

---------------------------------------------------------------- drifts and jumps
-- The engine counts them and calls these functions of scoring.lua: 0x788160, 0x787800
function mission_drift(state, far)
  if state == "start" then scoringDriftStart(0) elseif state == "on" then scoringDriftCallback(0, far) else scoringDriftEnd(0, far) end
end
function mission_jump(state, far)
  if state == "start" then scoringAirTimeStart(0) elseif state == "on" then scoringAirTimeDistanceCallback { localID = 0, Distance = far } else scoringAirTimeEnd { localID = 0, Distance = far } end
end

---------------------------------------------------------------- start and step
-- A session of the single player game starts with its first mission. It is only needed to have a player in a car, and then it is taken away
function mission_boot()
  if not open_script("loadfiles.lua") then check() end
  flagGameReadyForLaunch("", nil, nil)
  local good = 0
  for _ = 1, 10800 do
    world.tick()
    check()
    local _, mission = next(challengeSystem and challengeSystem.instances or {})
    good = mission and mission_car() and good + 1 or 0
    if good >= 240 then
      mission_clear()
      no_pretending()
      missing, engine.unknown = {}, engine.unknown
      for name in pairs(engine.unknown) do engine.unknown[name] = nil end
      return true
    end
  end
  error("the game's scripts did not start a session")
end
function mission_clear() for _, mission in pairs(challengeSystem.instances) do mission:delete() end end
-- One step of 1/120 s
function mission_step(x, y, z, heading, speed, damage)
  local gv = mission_car()
  if gv then pose(gv, x, y, z, heading, speed, damage) end
  world.tick()
  check()
end
