-- The smallest world under the stand-ins: time, save, cars, player, spoolers, transitions.
-- Only what the scripts need to go on; the rest stays an empty stand-in from engine.lua.
dofile("vec.lua")
local I = engine.impl
local function lib(name) I[name] = I[name] or {}; return I[name] end
local STEP = 1 / 120

world = { time = 0, step = 0, vehicles = {}, nextId = 1, log = {}, controller = false }

function world.say(...)
  print(("[%7.2fs] "):format(world.time) .. table.concat({ ... }, " "))
end

-- Callbacks for later (the end of loading, of a fade, of a cutscene...).
local queue = {}
function world.after(seconds, f, ...)
  if f then queue[#queue + 1] = { at = world.time + seconds, f = f, args = { ... } } end
end

-- Objects of the engine have in scripts type() == "userdata".
function world.object(kind, fields)
  return setmetatable(fields or {}, {
    engine = kind,
    __index = function(_, k)
      engine.unknown[kind .. ":" .. tostring(k)] = true
      return nil
    end,
    __tostring = function(o) return kind .. ":" .. tostring(rawget(o, "uid")) end,
  })
end

---------------------------------------------------------------- start and session
local requests = {}
lib("initialise")
I.initialise.setInitData = function(config) world.say("ENGINE start of the configuration:", tostring(config.Name)) end
I.initialise.continueGame = function() requests.loadScripts = true end
I.initialise.launchGame = I.initialise.continueGame
I.initialise.scriptsLoaded = function() requests.launchScripts = true end
I.initialise.scriptsReady = function() requests.enterSession = true end
lib("Menu").getControllerPreset = function() return 0 end
-- Variables of the interface: Menu.SetVariable(menu, name, value).
local ui = {}
I.Menu.SetVariable = function(menu, name, v) ui[menu .. "/" .. name] = v end
I.Menu.GetVariable = function(menu, name) return ui[menu .. "/" .. name] or 0 end
lib("simulation").getSpeed = function() return world.speed or 1 end
I.simulation.setSpeed = function(v) world.speed = v end
lib("framework").random = function() return math.random() end
lib("GameVehicleResource").getEmergencyType = function() return 0 end
I.GameVehicleResource.interceptingTrailCount = function() return 0 end
I.GameVehicleResource.getLane = function() return 0, 2 end
lib("minimap").GetSpriteWidth = function() return 1 end
I.minimap.GetSpriteHeight = function() return 1 end
lib("zapcontroller").getZapLevel = function() return 0 end
I.zapcontroller.getTargetZapLevel = function() return 0 end
I.zapcontroller.getZapSlowMotionMultiplier = function() return 1 end
I.Menu.MAIN_StartMenuDone = function() return true end
I.Menu.ShowMain = 1
lib("framework").getPlatform = function() return 2 end
lib("Network").getTime = function() return world.time end
I.Network.getVersionString = function() return "1.04" end
I.Network.isOnlineHost = function() return true end
I.Network.isLowestStationID = function() return true end

---------------------------------------------------------------- the save
-- ProfileSettings: Get/Set/Clear on a common table; flags with a number get the key "name/number".
profile = { Progression = 1, Willpower = 0 }
lib("ProfileSettings")
setmetatable(I.ProfileSettings, { __index = function(_, name)
  local verb, what = name:match("^(%u%l+)(.+)$")
  if verb == "Set" or verb == "Clear" then
    return function(a, b)
      if verb == "Clear" then profile[what] = nil; return end
      local perId = what:find("Unlocked$") or what:find("Owned$") or what:find("Completed$") or what:find("Attempted$") or what:find("Watched$")
      if perId and type(a) == "number" then profile[what .. "/" .. a .. "/" .. (type(b) == "number" and b or "")] = true
      elseif a == nil then profile[what] = true
      else profile[what] = a end
    end
  elseif verb == "Get" or verb == "Is" then
    return function(a, b)
      if type(a) == "number" then return profile[what .. "/" .. a .. "/" .. (type(b) == "number" and b or "")] or false end
      local v = profile[what]
      if v == nil then return (what:find("Num") or what:find("Total") or what:find("Time") or what:find("Level") or what:find("Distance")) and 0 or false end
      return v
    end
  end
end })

---------------------------------------------------------------- loading data: always ready
for _, f in ipairs { "TrafficSpooler.IsMissionVehicleLoaded", "TrafficSpooler.AllTrafficVehiclesLoaded",
  "TrafficSpooler.IsPlayerVehicleLoaded", "VehicleLodSpooler.IsInteriorLoaded", "VehicleLodSpooler.IsVehicleLoaded",
  "spoolsystem.IsLocationResident", "SNO.canBeDeleted", "SNV.canBeDeleted", "SNV.isLocal" } do
  local l, n = f:match("(.-)%.(.*)")
  lib(l)[n] = function() return true end
end
-- Loading with a callback at the end of the arguments.
local function loads(l, n, label)
  lib(l)[n] = function(...)
    local a, f = { ... }, nil
    for i = 1, select("#", ...) do if type(a[i]) == "function" then f = a[i] end end
    if label then world.say(label, tostring(a[1])) end
    world.after(0.1, f)
  end
end
loads("Commentary", "LoadMission", "DIALOGI misja")
loads("Sound", "LoadMission", "DZWIEK misja")
loads("Mood", "removeMood")

sky = world.object("Sky", {})

---------------------------------------------------------------- transitions and cutscenes
local faded = false
lib("transitions").fadeto = function(colour, volume, duration, done)
  faded = colour.w > 0
  world.after(duration or 0, done)
end
I.transitions.isScreenFaded = function() return faded end
lib("Cutscene").Request = function(id, ready) world.after(0.1, ready) end
I.Cutscene.Play = function(id, dispose, _, atEnd)
  world.say("CUTSCENE", tostring(id))
  world.after(1, function() if atEnd then atEnd() end; if dispose then dispose() end end)
end
I.Cutscene.Stop = function(id, done) world.after(0, done) end

---------------------------------------------------------------- network objects (SNO/SNV)
local sno, buffers = 0, {}
lib("SNO").createSNO = function() sno = sno + 1; buffers[sno] = 0; return sno end
I.SNO.createBuffer = function(id) local b = buffers[id]; buffers[id] = b + 1; return b end
I.SNO.numberOfBuffers = function(id) return buffers[id] or 0 end
I.SNO.migrateToLocal = function() return true end
-- Buffers: a list of {DataType, Data}; scripts read them with popDataType/pop*, 23 is the end.
for _, name in ipairs { "SNO", "SNV" } do
  local store, cursor = {}, {}
  local l = lib(name)
  l.pushBuffer = function(id, b, data) store[id .. "/" .. b] = data end
  l.startReading = function(id, b) cursor[id .. "/" .. b] = 0 end
  l.stopReading = function(id, b) cursor[id .. "/" .. b] = nil end
  l.popDataType = function(id, b)
    local k = id .. "/" .. b
    cursor[k] = cursor[k] + 1
    local e = (store[k] or {})[cursor[k]]
    return e and e.DataType or 23
  end
  for _, t in ipairs { "Float", "Boolean", "String", "UInteger8", "UInteger16", "UInteger32", "Integer8", "Integer16", "Integer32" } do
    l["pop" .. t] = function(id, b) local k = id .. "/" .. b; return store[k][cursor[k]].Data end
  end
end
lib("SNV").getSNVFromGameVehicle = function(gv) return gv.uid end
I.SNV.getSNVOwner = function() return 0 end

---------------------------------------------------------------- cars
-- Roads: there is no data of the Atlas, so the whole world is one long road along the z axis.
lib("Atlas").ClosestRoadIndexAndDistanceAlong = function(p) return 0, p.z + 10000, 0 end
I.Atlas.RoadLength = function() return 20000 end

local function set_pose(gv, position, heading)
  gv.position[0], gv.position[1], gv.position[2], gv.position[3] = position.x, position.y, position.z, 1
  gv.heading = heading
  local s, c = math.sin(heading), math.cos(heading)
  local m = gv.matrix
  m[0] = vec.vector(c, 0, -s, 0)
  m[1] = vec.vector(0, 1, 0, 0)
  m[2] = vec.vector(s, 0, c, 0)
  m[3] = gv.position
  gv.closestRoadIndex, gv.closestDistanceAlong = I.Atlas.ClosestRoadIndexAndDistanceAlong(gv.position)
end
world.set_pose = set_pose

-- The list of models that the engine gives; here from dngvehicles.sp (scripts.py).
vehiclesAvailable = {}
for line in io.lines("out/cars.tsv") do
  local id, name = line:match("^(%d+)\t([^\t]+)")
  if id then vehiclesAvailable[tonumber(id)] = { name = name } end
end

lib("GameVehicleResource").create = function(p)
  local gv = world.object("GameVehicle", {
    uid = world.nextId, ID = world.nextId, model_id = p.Model_Id, shaderParams = p.ShaderParams, owner = "Script", isValid = true,
    position = vec.vector(), matrix = vec.matrix(), velocity = vec.vector(), heading = 0,
    speed = 0, displayedSpeed = 0, speedAlongHeading = 0, topSpeed = 60, displayedTopSpeed = 60, damage = 0,
    height = 1.5, softness = 1, maxAllowedDamage = 1, disableHandbrake = p.DisableHandbrake,
    isTowing = false, isBeingTowed = false, onMainRoad = true, withTrafficFlow = true,
    towedVehicle = false, towingVehicle = false, parentVehicle = false, childVehicle = false,
  })
  gv.transform = gv.matrix
  world.nextId = world.nextId + 1
  if p.Matrix then
    set_pose(gv, p.Matrix[3], math.atan2(p.Matrix[2].x, p.Matrix[2].z))
  else
    set_pose(gv, p.Position, p.Heading or 0)
  end
  world.vehicles[gv.uid] = gv
  world.say("CAR model", tostring(p.Model_Id), "at", tostring(gv.position))
  return gv
end
for _, n in ipairs { "delete", "destroy", "Delete" } do
  I.GameVehicleResource[n] = function(gv) world.vehicles[gv.uid] = nil; gv.isValid = false end
end
I.GameVehicleResource.vehiclesInArea = function(p)
  local out = {}
  for _, gv in pairs(world.vehicles) do
    if (gv.position - p.center):length() < p.radius then out[#out + 1] = gv end
  end
  return out
end

-- Spawn.Spawn: a list of cars (or only matrices) at the given place. Without a road network the cars stand
-- one behind another on a line through the starting point.
lib("Spawn").Spawn = function(p)
  local out = {}
  local ref = p.vehicle
  local position = p.position
  if type(position) == "string" or not position then position = ref and ref.position end
  local heading = p.heading or (ref and ref.heading) or 0
  local ahead = p.distanceInFront or -(p.distanceBehind or 0)
  for i, v in ipairs(p.vehicles or {}) do
    local d = ahead - (i - 1) * 8
    local at = vec.vector(position.x + math.sin(heading) * d, position.y, position.z + math.cos(heading) * d, 1)
    if p.matricesOnly then
      local tmp = { position = vec.vector(), matrix = vec.matrix() }
      set_pose(tmp, at, heading)
      out[i] = tmp.matrix
    else
      out[i] = I.GameVehicleResource.create { Model_Id = v.modelID, ShaderParams = v.shaderParams, Position = at, Heading = heading }
    end
  end
  return out
end

---------------------------------------------------------------- driving (without physics: a point on a straight line)
local ai = {}
lib("ActiveLifeAI").createActiveLife = function(gv) ai[gv] = { speed = 20 } end
I.ActiveLifeAI.stopActiveLife = function(gv) ai[gv] = nil; world.say("AI end of the drive, car", tostring(gv.uid)) end
I.ActiveLifeAI.setBehaviour = function(gv, what, target)
  ai[gv] = ai[gv] or { speed = 20 }
  ai[gv].what, ai[gv].target = what, target
  world.say("AI car", tostring(gv.uid), what, tostring(target))
end
I.ActiveLifeAI.setPersonalityTraits = function(gv, t) if ai[gv] and t.desiredSpeed then ai[gv].speed = t.desiredSpeed end end
I.ActiveLifeAI.isWandering = function(gv) return ai[gv] ~= nil and ai[gv].what == "Wander" end

local function set_speed(gv, v)
  gv.speed, gv.speedAlongHeading, gv.displayedSpeed = v, v, v / 0.44704
  gv.velocity[0], gv.velocity[1], gv.velocity[2] = math.sin(gv.heading) * v, 0, math.cos(gv.heading) * v
end
-- Moves a car to its target; past the target it goes straight on, like a player.
local function move(gv, target, speed, dt)
  local v = math.min(speed, gv.speed + 8 * dt)
  local dx, dz = target.x - gv.position.x, target.z - gv.position.z
  local d = math.sqrt(dx * dx + dz * dz)
  local heading = d > 3 and math.atan2(dx, dz) or gv.heading
  local y = gv.position.y + (target.y - gv.position.y) * math.min(1, v * dt / math.max(d, 1))
  set_pose(gv, vec.vector(gv.position.x + math.sin(heading) * v * dt, y, gv.position.z + math.cos(heading) * v * dt, 1), heading)
  set_speed(gv, v)
end
-- The stand-in player drives like a person: to the last target marker that the scripts showed on the screen.
world.player_speed = 30
function world.player_target()
  local best
  for m in pairs(world.markers) do
    if m.type == "Target" and m.position and (not best or m.uid > best.uid) then best = m end
  end
  return best and best.position
end
function world.drive(dt)
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  for _, gv in pairs(world.vehicles) do
    local a = ai[gv]
    if a and (a.what == "GetToPosition" or a.what == "FollowRoute") and type(a.target) ~= "string" then move(gv, a.target, a.speed, dt)
    elseif gv == mine and world.controller and world.player_target then
      local t = world.player_target(gv)
      if t then move(gv, t, world.player_speed, dt) end
    end
  end
  if mine then I.player.position = mine.position end
end

-- Props: only handles. Marker:create(...) is called with a colon.
lib("PropSystem").CreateRuntimeProps = function(list)
  local out = {}
  for i, p in ipairs(list) do out[i] = world.object("Prop", { uid = i, position = p.position }) end
  return out
end
for _, n in ipairs { "FindStaticProps", "FindRuntimeProps", "FindAttachedProps" } do I.PropSystem[n] = function() return {} end end
world.markers = {}
lib("Marker").create = function(_, p)
  local f = {}
  for k, v in pairs(p) do f[k] = v end
  world.nextMarker = (world.nextMarker or 0) + 1
  f.uid = world.nextMarker
  local m = world.object("Marker", f)
  world.markers[m] = true
  if p.type == "Target" then world.say("TARGET on the screen: icon", tostring(p.gadgetID), "at", tostring(p.position or p.gameVehicle)) end
  return m
end
I.Marker.delete = function(_, m) if m then world.markers[m] = nil end end

I.GameVehicleResource.withinRadius = function(a, b, r)
  local dx, dy, dz = a.x - b.x, a.y - b.y, a.z - b.z
  local d2 = dx * dx + dy * dy + dz * dz
  return d2 <= r * r, d2
end
-- Place now and one step before for both objects: the smallest distance on the way counts.
-- 0x650190: a missing radius is 0, compared with < and the squared distance always comes back
I.GameVehicleResource.withinSweptRadius = function(a, a0, b, b0, r)
  a0, b0 = a0 or a, b0 or b -- the first step has no place before it
  local x, y, z = a0.x - b0.x, a0.y - b0.y, a0.z - b0.z
  local vx, vy, vz = a.x - b.x - x, a.y - b.y - y, a.z - b.z - z
  local vv = vx * vx + vy * vy + vz * vz
  local t = vv > 0 and math.max(0, math.min(1, -(x * vx + y * vy + z * vz) / vv)) or 0
  x, y, z = x + vx * t, y + vy * t, z + vz * t
  local d2 = x * x + y * y + z * z
  r = r or 0
  return d2 < r * r, d2
end
I.GameVehicleResource.RegisterCollisionCallback = function() return 0 end -- 0 = success

local abilities_ = {}
lib("AbilityController").getAbilitySettings = function(name) abilities_[name] = abilities_[name] or {}; return abilities_[name] end

lib("EBoard").GetStateNames = function() return {} end

lib("physics").LineCheck = function(p) return { Normal = vec.vector(0, 1, 0, 0), Position = p.Position, Hit = true } end

---------------------------------------------------------------- the player and the controls
lib("CameraSystem").CreateCamera = function()
  return world.object("Camera", { matrix = vec.matrix(), viewport = 0, fov = 60, uid = world.nextId })
end
lib("player").registerController = function() world.controller = true end
I.player.removeController = function() world.controller = false end
I.player.setAttachment = function(_, what) world.attached = what end
I.player.getAttachment = function() return world.attached end
I.player.position = vec.vector()
lib("PlayerGamePlay").getPlayerName = function() return "Gracz" end
lib("controller").getPad = function(name)
  return world.object("Pad", {
    status = function(_, button)
      if button == "Vehicle_Accelerate" and world.controller and world.player_speed > 0 then return "Pressed", 1 end
      return "None", 0
    end, inputRegisterState = function() end, inputRemoveState = function() end,
    inputSetState = function() end, inputResetState = function() end, inputClear = function() end, allowRumble = function() end,
  })
end

-- Getting in (Shift): the engine moves the camera and at the end reports it with a global function of the scripts.
local zapLevel = 1
lib("zapcontroller").zapFromIntoVehicle = function(localID, level, gv, force, returnMode)
  world.after(force and 0 or 0.5, function()
    -- The game reports the level it has reached (0x7C4B10, zap.CallbackOnZapLevelReached). Only its part for the light trails is done here, with the condition of zapcore.lua: the whole call needs the camera
    if level == 0 or level == 1 or (zapLevel == 1 and level == 3) then vehicleManager.lightTrailCallback(level) end
    zapLevel = level
    if level ~= 0 then return end
    world.say("PLAYER gets into car", tostring(gv.uid))
    CallbackOnZapToVehicle { GameVehicle = gv, localID = localID, vehicle = vehicleManager.vehiclesByGameVehicle[gv],
      fromZapReturn = returnMode, ShowPreview = 0 }
    zap.transitionOver { localID = localID, fromZapReturn = returnMode }
  end)
end
I.zapcontroller.getZapLevel = function() return zapLevel end
I.zapcontroller.getTargetZapLevel = function() return zapLevel end
I.zapcontroller.getClosestCameraZapLevel = function() return zapLevel end
I.zapcontroller.getSpoolerAttached = function() return true end

---------------------------------------------------------------- a step of the simulation
function world.tick()
  world.step = world.step + 1
  world.time = world.step * STEP
  local due = {}
  for i = #queue, 1, -1 do
    if queue[i].at <= world.time then table.insert(due, 1, table.remove(queue, i)) end
  end
  for _, q in ipairs(due) do protect("wywolanie zwrotne", q.f, unpack(q.args)) end
  if world.drive then world.drive(STEP) end
  protect("krok", updateLuaUserFunctions)
  protect("krok lua", updateLuaFunctions, 1)
  local now = requests
  requests = {}
  for name in pairs(now) do
    world.say("ENGINE calls", name)
    local f = ({ loadScripts = loadScripts, launchScripts = launchScripts, enterSession = EnterSession })[name]
    protect(name, f)
  end
end
