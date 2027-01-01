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
-- Single functions. They tell the engine something (which car to watch, what to load, a name for the log) and give nothing back that a rule uses.
-- LinkMinimapAnimationToTarget: two signs beat together, and that beat (Pulse) is not built
local harmlessOnes = {}
for name in ([[
  GameVehicleResource.setHiddenFromAIs GameVehicleResource.setTrail GameVehicleResource.clearTrail GameVehicleResource.setTrailColour GameVehicleResource.spoolOccupants
  PatrollingVehicleManager.Enable PatrollingVehicleManager.SetVehicleToWatch SuspiciousVehicleManager.Enable SuspiciousVehicleManager.SetVehicleToWatch TrafficEventsManager.SetEnable
  VehicleLodSpooler.RequestVehicle civilianTraffic.RemoveVehicleFromCarrier spoolsystem.SetSpoolCentreAttachment InteractiveIconsManager.addIcon PIP.Deactivate Marker.LinkMinimapAnimationToTarget
  localPlayerManagerReflection.setBlockWagglePrompt localPlayerManagerReflection.setCurrentVehicle localPlayerManagerReflection.setInZap localPlayerManagerReflection.setWaggleStickPrompt
  localPlayerManagerReflection.setWreckedAutoZap localPlayerManagerReflection.update
  vehicleManagerCoreReflection.registerVehicle vehicleManagerCoreReflection.setIsLocal vehicleManagerCoreReflection.synchNetworkVars vehicleManagerCoreReflection.update
  scoringSystem.SetGameVehicle scoringSystem.SetDareDriftBarProgression scoringSystem.SetDareJumpBarProgression
  zapcontroller.exitZapCB zapcontroller.setZapSlowMotionMultiplier Chase.EnableHud Getaway.EnableHud PatrollingVehicleManager.EnableHud SuspiciousVehicleManager.EnableHud
  ProfileSettings.TriggerAutoSave GameVehicleResource.registerParentPreDeletionCallback GameVehicleResource.unregisterParentPreDeletionCallback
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
-- For campaign.lua: from now on what is not built stops the mission, except for these names and libraries
function mission_strict(looked)
  for name in pairs(looked) do if name:find(".", 1, true) then harmlessOnes[name] = true else harmless[name] = true end end
  missing, strict = {}, true
end
-- Between two missions only screens and loading run: what is missing there is noted and goes by
function mission_lenient() strict = false end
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
  -- Session record used by scoring.lua:333. ProfileSettings in the
  -- standalone tools otherwise defaults unrecognised records to false.
  profile.LongestOvertakeChain = 0
  -- 0x641020 seeds from the performance counter. This display effect
  -- (feedbacksystemfunctions.lua:2066) uses our simulation clock instead.
  I.framework.seed = function() math.randomseed(world.step) end
  I.framework.random = math.random -- 0x641050, inclusive integer range
  mission_watches()
  mission_shift()
  -- daresystemmanager.lua:199 asks to put the player behind the wheel.
  -- This is a request to the renderer, distinct from the actual view read back
  -- from Game on every step. Never satisfy a camera condition with the request.
  setActiveCamera = function(name, player)
    if name ~= "DriverEye" and name ~= "ThrillCam" or player ~= 0 then error("not built in ReDSF: setActiveCamera " .. tostring(name)) end
    missionCamera = name
  end
  -- thrillcamability.lua puts the Thrill Cam into the cycle of the key for the camera; that cycle is Game's own
  insertCameraMode, blockCameraMode = function() end, function() end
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
campaign_check = check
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
world.drive = function()
  local gv = mission_car()
  if gv and not localPlayer.inZap then
    -- The goal at daregoals.lua:956 reads the player's own position.
    -- This vector is separate from the vehicle manager's position cache.
    I.player.position = gv.position
    for i = 0, 3 do localPlayer.position[i] = gv.position[i] end
  end
end
world.player_target = nil
function mission_car() return localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle end
-- 0x7A64F0 calls updatePositionCaches. The script vehicle and the native
-- resource have separate scalar fields even when their position vectors alias.
I.GameVehicleResource.position = function(gv, out)
  for i = 0, 3 do out[i] = gv.position[i] end
end
I.GameVehicleResource.transform = function(gv, out)
  for i = 0, 3 do out[i] = gv.matrix[i] end
end
I.GameVehicleResource.getHeadingSpeedDamage = function(gv) -- 0x650720
  return gv.heading, gv.speed, gv.damage
end
local function pose(gv, x, y, z, heading, speed, damage, shown, top, off, camera, flow)
  world.set_pose(gv, vec.vector(x, y, z, 1), heading)
  -- metres a second, all of them: the scripts turn displayedSpeed into miles themselves (daregoals.lua multiplies it by 2.236)
  gv.speed, gv.speedAlongHeading, gv.displayedSpeed, gv.damage = speed, speed, shown, damage
  gv.displayedTopSpeed, gv.isOffRoad, gv.withTrafficFlow = top, off, flow
  localPlayer.cameraMode = camera
  gv.velocity[0], gv.velocity[1], gv.velocity[2] = math.sin(heading) * speed, 0, math.cos(heading) * speed
  if vehicleManager.vehiclesByGameVehicle[gv] then vehicleManager.updatePositionCaches(gv) end
end
local function seat(gv)
  local vehicle = vehicleManager.vehiclesByGameVehicle[gv] or vehicleManager.registerVehicle { gameVehicle = gv }
  if not localPlayer.inZap then localPlayer:SetZapLevel(1, nil, true) end
  localPlayer:SetZapLevel(0, vehicle, true, { disableZapFlash = true, playerInstigated = true })
  world.tick()
  check()
  if mission_car() ~= gv then error("the player did not get into the car") end
end
-- daregoals.lua:465 and :1107 compare vehicle objects, not models. When
-- the old car joins traffic it gets a fresh number (Traffic::adopt).
local parked, previous, returning = {}, nil, nil
-- zapcore.lua:331 releases the extra simulation area on return to the
-- same car. Game::home already restores the traffic and pedestrian hubs.
-- Only this specific transfer has a counterpart in ReDSF (0x656770).
function mission_shift()
  I.GameVehicleResource.removeVehicleSimulationArea = function(gv)
    if gv ~= returning or gv == nil then error("not built in ReDSF: removeVehicleSimulationArea outside Shift return") end
    returning = nil
  end
end
-- A taxi that the player used for a jump can be excluded until it leaves
-- traffic (daregoals.lua:1635). Driver.exe 0x6533B0 / 0x653420.
local deletions = {}
I.GameVehicleResource.RegisterDeletionCallback = function(car, f)
  deletions[car] = deletions[car] or {}
  deletions[car][f] = true
end
I.GameVehicleResource.UnRegisterDeletionCallback = function(car, f)
  if deletions[car] then deletions[car][f] = nil end
end
local function gone(car)
  if car then
    for f in pairs(deletions[car] or {}) do protect("car removed", f, car) end
    deletions[car] = nil
    check()
  end
end
function mission_gone(id) gone(parked[id]); parked[id] = nil end
function mission_reset_cars() parked, previous, deletions = {}, nil, {} end
function mission_take(model, leaving, entering, x, y, z, heading, ...)
  local here = previous or mission_car()
  previous = nil
  if leaving and here then parked[leaving] = here elseif entering then gone(here) end
  local gv
  if entering then
    gv, parked[entering] = parked[entering], nil
    if gv and gv.model_id ~= model then error("traffic car changed its model") end
  elseif here and here.model_id == model then
    if not localPlayer.inZap then return pose(here, x, y, z, heading, ...) end
    gv = here
  end
  gv = gv or I.GameVehicleResource.create { Model_Id = model, Position = vec.vector(x, y, z, 1), Heading = heading }
  pose(gv, x, y, z, heading, ...)
  if here == gv then returning = gv end
  seat(gv)
  returning = nil
end
function mission_rise() if not localPlayer.inZap then previous = mission_car(); localPlayer:SetZapLevel(1, nil, true); world.tick(); check() end end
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
local working = { nitro = false, ram = false }
I.AbilityController.isAbilityActive = function(name)
  if working[name] == nil then error("not built in ReDSF: ability " .. tostring(name)) end
  return working[name]
end
function mission_input(gas, brake, steer, hand, boost, ram)
  working.nitro, working.ram = boost, ram
  controls.Vehicle_Accelerate, controls.Vehicle_Reverse, controls.Vehicle_Brake, controls.Vehicle_Steer = gas, brake, brake, steer
  controls.Vehicle_HandBrake, controls.Activate_Boost, controls.Activate_Ram = hand and 1 or 0, boost and 1 or 0, ram and 1 or 0
end
function mission_look(back) controls.Camera_LookUp = back and 1 or 0 end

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
-- towed: on the car that hangs on his
function mission_blow(kind, force, up, along, side, id, model, towed)
  local mine = mission_car()
  if mine and towed then mine = mine.childVehicle end
  if not mine then return end
  local other
  if kind == "Vehicle" then
    -- a car of a mission of its own: CAST in campaign.rs
    other = strangers[id] or tonumber(id) > 2 ^ 40 and world.vehicles[id - 2 ^ 40]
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

-- Driver.exe 0x678B20 reads the balance, 0x5088F0 credits driving as kind 2.
-- The dare needs only its increase (daregoals.lua:2484). Keep driving income
-- separate from the save so collecting a token cannot start the timer.
function mission_income(amount) profile.Willpower = profile.Willpower + amount end

-- PropSystem.AddWatch 0x669E80, RemoveWatch 0x6685C0, prop smash 0x58D230.
-- The unfiltered goal (daregoals.lua:920) tests the car and, for alleys, the road.
local watches, targets, groups = {}, {}, {}
-- proptypes.lua supplies 64-bit model UIDs as text (LoadLookupTable
-- 0x66A120). Only resolve names referenced by the player's actual goals.
function mission_prop_types()
  targets, groups = {}, {}
  local list = {}
  for _, dare in pairs(daresByUID) do
    for _, chain in ipairs(dare.goals or {}) do
      for _, goal in ipairs(chain) do
        local data = goal.params and goal.params.propData
        if data and data.name then
          local names = propGroup[data.name] or { data.name }
          groups[data.name] = names
          for _, name in ipairs(names) do
            local kind = assert(propType[name], "unknown prop type " .. name)
            list[#list + 1] = { name, kind.modelUID }
          end
        end
      end
    end
  end
  return list
end
function mission_prop(which, name, cell, x, y, z, standing)
  targets[which] = { name = name, cell = cell, at = vec.vector(x, y, z, 1), standing = standing }
end
function mission_targets_ready(data)
  if not data or not groups[data.name] then return false end
  for _, name in ipairs(groups[data.name]) do
    for _, p in pairs(targets) do if p.name == name and p.standing then return true end end
  end
  return false
end
function mission_watches()
  I.PropSystem.AddWatch = function(callback, filter)
    if not filter then watches[callback] = true; return end
    if not filter.name or not propType[filter.name] then error("not built in ReDSF: PropSystem.AddWatch filter") end
    local names = watches[callback] or {}
    names[filter.name] = true
    watches[callback] = names
  end
  -- 0x647210. The goal's callback at daregoals.lua:877 creates the marks.
  I.PropSystem.FindStaticProps = function(callback, query)
    if not query.position or not query.radius or not propType[query.name] then error("not built in ReDSF: PropSystem.FindStaticProps filter") end
    for i, p in pairs(targets) do
      if p.standing and p.name == query.name and (p.at - query.position):length() <= query.radius then
        callback(query.context, i, p.cell, nil, nil, p.at)
      end
    end
  end
  I.PropSystem.RemoveWatch = function(callback)
    if callback then watches[callback] = nil else watches = {} end
  end
end
function mission_smash(which)
  local car = mission_car()
  if not car or localPlayer.inZap then return end
  local target = targets[which]
  if target then target.standing = false end
  for callback, names in pairs(watches) do
    if names == true or (target and names[target.name]) then
      protect("prop smash", callback, false, car, which, target and target.cell)
    end
  end
  check()
end

-- Driver.exe 0x789BD0 and 0x789AD0. scoring.lua:273 applies the relative
-- speed, off-road, crash and Shift checks before the dare sees an overtake.
function mission_pass(speed, same, aside)
  playerHasOvertaken { localID = 0, VehicleSpeed = speed, WithTrafficFlow = same, VehicleProximity = aside }
end
-- 0x7896F0 checks speed on leaving the deck. The scripts can change the
-- threshold via 0x78B650. This is separate from flying over another car.
local riding
function mission_board(id, model)
  riding = { localID = 0, VehicleID = model, GameVehicle = strangers[id] }
  scoringRidingCarStarted(riding)
end
function mission_leave_deck(flying, speed, relative)
  if not riding then error("leaving a deck without contact") end
  local minimum = scoringSystem.jumpOffMinRelativeSpeed
  if type(minimum) ~= "number" or minimum <= 0 then minimum = 13.5 end
  if flying and speed > 22.5 and relative > minimum then scoringJumpedOffVehicle(riding) end
  scoringRidingCarEnded(riding)
  riding = nil
end
function mission_over(model) scoringJumpedCar { localID = 0, VehicleID = model } end
-- 0x78BFC0. The barrel-roll goal only needs the landing notification.
function mission_roll(angle, wheels) scoringBarrelRoll { angleTurned = angle, landedWheels = wheels } end
-- Under a trailer and out again: 0x78D3E0 names the one that pulls it
function mission_under(id, model)
  local lead = strangers[id] or world.object("GameVehicle", { uid = -id, model_id = model, damage = 0, isValid = true, owner = "Traffic" })
  strangers[id] = lead
  scoringPlayerUnderTrailer { Time = world.time, GameVehicle = lead }
end
function mission_out() scoringPlayerUnderTrailerExit { Time = world.time } end
-- What hangs on the player's car. id nil: nothing. artic: a trailer on its tractor.
-- A car is hooked up or let go while he sits in it: the scripts are told by their own callbacks (vehiclemanagercore.lua:406, :449). What hung on it before he got in is only known
local hooks, seated = setmetatable({}, { __mode = "k" }), nil
function mission_tow(id, model, artic)
  local lead = mission_car()
  if not lead then return end
  local was, same = hooks[lead], seated == lead
  seated = lead
  if was and was.id == id then return end
  local vehicle = vehicleManager.vehiclesByGameVehicle[lead]
  if was then
    hooks[lead] = nil
    lead.towedVehicle, lead.childVehicle, lead.isTowing = false, false, false
    was.car.isBeingTowed, was.car.towingVehicle, was.car.parentVehicle = false, false, false
    protect("let go", unhookCallback, lead, was.car)
  end
  if id then
    local car = world.object("GameVehicle", { uid = -id, model_id = model, damage = 0, isValid = true, owner = "Traffic", isArtic = artic, isBeingTowed = true, towingVehicle = lead, parentVehicle = lead, towedVehicle = false, childVehicle = false })
    hooks[lead] = { id = id, car = car }
    lead.towedVehicle, lead.childVehicle, lead.isTowing, lead.isArtic = car, car, true, artic
    if same and not artic then protect("hooked up", hookupCallback, lead, car) elseif vehicle then vehicle.isTowing = true end
  end
  check()
end
function mission_pose(...) local gv = mission_car(); if gv then pose(gv, ...) end end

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
function mission_step(...)
  local gv = mission_car()
  if gv then pose(gv, ...) end
  world.tick()
  check()
end
