-- The story in the game's own order: its challenge system loads a step, asks for the cutscene, puts out the cars, runs the
-- tasks, judges them and goes on to the next step. Here is only what it asks of the engine: scenes, cars and who drives them.
local I = engine.impl
local orders, left, scene, failed, reason = {}, {}, nil, false, ""

-- Called by the steps that can be played, looked at one by one. Nothing a rule reads comes from them; anything else that is
-- not built stops the mission with its name.
local looked = {}
for name in ([[
  ActiveLifeAI.setGroupBehaviour ActiveLifeAI.setGroupFollowParameters ActiveLifeAI.setPlayerRBGameVehicle ActiveLifeAI.setRouteLoop
  Atlas.JerichoAlleyWayActive Chase.StopAll Getaway.StopAll CityLockManager.UsePhysics Cutscene.Dispose Development.clearScreen
  FelonyVehicleSpawnManager.AddModelType FelonyVehicleSpawnManager.ClearModelTypes
  GameVehicleResource.ClearAreaOfVehicles GameVehicleResource.SetCivilianPot GameVehicleResource.addVehicleSimulationArea GameVehicleResource.removeVehicleSimulationArea
  GameVehicleResource.downgradeOccupants GameVehicleResource.upgradeOccupants GameVehicleResource.registerAttachCallback GameVehicleResource.registerDetachCallback
  GameVehicleResource.setCharacterSpoolingEntityIndex GameVehicleResource.setDamageLinearQuadTransitionScale GameVehicleResource.setLights
  GameVehicleResource.setOverallDamageScalar GameVehicleResource.setVehicleCollisionMassEqualiser GameVehicleResource.setVehicleCollisionZoneScalars
  Garages.AddGarage Garages.SetEnabled Garages.SetEnterGarageTime Garages.SetMoneyBags Garages.SetRepairCooldownTime Garages.SetRewards
  InteractiveIconsManager.clearBuffer InteractiveIconsManager.enable InteractiveIconsManager.enableIconType InteractiveIconsManager.setIconProximity
  InterestingVehicleManager.Enable InterestingVehicleManager.SetInterestingVehicleRegions LocalisationSpooler.RequestText
  Mood.addMoodInCar Mood.addMoodPauseMenu Mood.addMoodZapLevel Mood.new Mood.useMultiBlending
  Network.disableSplitScreenMode Network.getLANSessionCount Network.setConnectionOffline Network.setEmulationConfigCount Network.setEmulationConfigID
  Orphanage.deleteAll PauseMenu.allow PropSystem.LoadLookupTable
  RaceManager.AddCheckpoints RaceManager.AddRoute RaceManager.CreateRace SNO.SNOInitialised SNO.deleteSNO SNO.setMigrationType Shop.SetAbilities
  TrafficEventsManager.AddDeliveryVanAtLocation TrafficSpooler.Busy TrafficSpooler.SetBusyCallback TrafficSpooler.SetIdleCallback
  WwiseMotion.Disable WwiseMotion.Enable ZapAIPresence.Settings ZapRays.SetConfig
  civilianTraffic.RoadUpdateInProgress civilianTraffic.notifyOfZapLevelChange civilianTraffic.setTrafficOnOff civilianTraffic.setTrafficSettingsName
  controller.checkControllerStatus controller.isAcceptCancelSwapped initialise.allLoadingComplete performance.SetEnableCharacters player.addPlayer
  selfRightVehicleList.setTiming
  simulation.EnableFPSCounter simulation.EnableMemoryDisplay simulation.start spoolsystem.EnableCameraTracking
]]):gmatch("%S+") do looked[name] = true end
-- The look a mission asks for by name (moodfunctions.lua): the last one put on and not taken off again
local moods = {}
I.Mood.removeMood = function(name, _, done)
  for i = #moods, 1, -1 do if moods[i] == name then table.remove(moods, i) break end end
  if type(done) == "function" then done() end
end
I.Mood.addMoodUserDefined = function(_, name, _, _, done)
  for i = #moods, 1, -1 do if moods[i] == name then table.remove(moods, i) break end end
  moods[#moods + 1] = name
  if type(done) == "function" then done() end
end
-- Reflections only mirror a value for the program, in these steps Shift is locked, and the recorder of its film director is not ours
for _, lib in ipairs { "ReplaySystem", "localPlayerManagerReflection", "vehicleManagerCoreReflection", "previewVehicleManagerReflection", "zapcontroller" } do looked[lib] = true end

---------------------------------------------------------------- scenes
-- Cutscene.Play 0x66F290(id, dispose, _, atEnd). It ends when the film of ReDSF has ended
I.Cutscene.Play = function(id, dispose, _, atEnd)
  assert(not scene, "a cutscene within a cutscene")
  scene = { id = id, done = function() if atEnd then atEnd() end; if dispose then dispose() end end }
end
function campaign_scene_over()
  local s = assert(scene, "no cutscene to end")
  scene = nil
  protect("the end of a cutscene", s.done)
  campaign_check()
end

---------------------------------------------------------------- things of the city that are in the way
local away = {}
-- Boxes, bins and bags of one mission (objects.lua). set: 0 when there are none, another number for each time they are put out
local set, sets, rows = 0, 0, {}
local create, delete = I.PropSystem.CreateRuntimeProps, I.PropSystem.DeleteRuntimeProps
I.PropSystem.CreateRuntimeProps = function(list)
  for name, l in pairs(missionProps) do if l == list then rows = runtime_read(name) end end
  sets = sets + 1
  set = sets
  return create(list)
end
I.PropSystem.DeleteRuntimeProps = function(list) set = 0; return delete(list) end
function campaign_objects() return rows end
I.PropSystem.DisablePropTypes = function(list) for _, t in pairs(list) do if type(t) == "table" then away[t.modelUID] = true end end end
I.PropSystem.ClearDisablePropTypes = function() away = {} end

---------------------------------------------------------------- cars
-- 0x689990, 0x689A80, 0x68ACF0, 0x689B10
for name, f in pairs {
  createActiveLife = function(gv) orders[gv] = { traits = {} } end,
  stopActiveLife = function(gv) orders[gv] = nil end,
  setPersonalityTraits = function(gv, t) local o = orders[gv]; if o then for k, v in pairs(t) do o.traits[k] = v end end end,
  isWandering = function(gv) return orders[gv] ~= nil and orders[gv].what == "Wander" end,
  setBehaviour = function(gv, what, a, b)
    local o = assert(orders[gv], "ActiveLifeAI.setBehaviour on a car without a driver")
    o.what, o.to, o.prey, o.route = what, nil, nil, nil
    if what == "FollowRoute" then if type(a) == "string" then o.route = a else o.to, o.route = a, b end
    elseif what == "GetToPosition" then o.to = a
    elseif what == "Chase" then o.prey = a
    elseif what ~= "Wander" then error("not built in ReDSF: ActiveLifeAI.setBehaviour " .. tostring(what)) end
  end,
} do I.ActiveLifeAI[name] = f end -- the library was handed out before, so its own table is filled
-- A car that the scripts are done with and leave to the traffic. Only online play reads what comes back, and how many it means is not known
I.Orphanage.createOrphan = function(gv)
  orders[gv], world.vehicles[gv.uid] = nil, nil
  left[#left + 1] = gv.uid
  return 0
end
I.GameVehicleResource.setInfiniteMass = function(gv, on) rawset(gv, "heavy", on and true or false) end
I.GameVehicleResource.setSiren = function(gv, on) rawset(gv, "wails", on and true or false) end
I.GameVehicleResource.setDisableAllDamage = function(gv, on) rawset(gv, "safe", on and true or false) end
-- The light trail of a car the player is after (targetstyles.lua, "Light trail"): colour, metres or seconds, 1 or 2
I.GameVehicleResource.setTrail = function(t)
  local c = t.Colour
  rawset(t.gameVehicle, "beam", { c[0], c[1], c[2], c[3], t.Length, t.Style })
end
I.GameVehicleResource.clearTrail = function(t) rawset(t.gameVehicle, "beam", nil) end
I.GameVehicleResource.setTrailColour = function(gv, c)
  local b = rawget(gv, "beam")
  if b then b[1], b[2], b[3], b[4] = c[0], c[1], c[2], c[3] end
end
I.GameVehicleResource.setTrailLength = function(gv, long)
  local b = rawget(gv, "beam")
  if b then b[5] = long end
end
-- selfRightIfOverturned of its actor; righting.rs
for name, on in pairs { addTableOfVehicles = true, removeTableOfVehicles = false } do
  I.selfRightVehicleList[name] = function(all) for _, gv in pairs(all) do rawset(gv, "rights", on) end end
end
-- The car that comes after the player in an alley: 0x66B7B0, 0x66B800
local chaser
I.AlleyChaser.setChaser = function(gv) chaser = gv end
I.AlleyChaser.SetControl = function(on)
  if chaser then orders[chaser] = on and { traits = {}, what = "Alley" } or nil end
end
local function raw(gv, name) return rawget(gv, name) or false end
-- The streets of the route in their order: name, along the way it was drawn or against it
local function streets(o)
  local out, r = {}, o.route and routes[o.route]
  for _, s in ipairs(r and r.roads or {}) do out[#out + 1] = { s.road, s.direction == "with" } end
  return out
end
-- model, place, heading, velocity, flags, the order: what, points, the car it is after, top speed, how far before the player it stays
local function told(gv)
  local o, v, p = orders[gv], gv.velocity, gv.position
  local to, way, what, prey, top, lead = false, {}, "", 0, 0, false
  if o and o.what then
    what, top = o.what, o.traits.desiredSpeed or 20
    if o.to then to = { o.to.x, o.to.y, o.to.z } end
    way = streets(o)
    if o.prey then prey = o.prey.uid end
    lead = o.traits.rubberBandAffectedByRaceSpeedTweaks and o.traits.distanceBehindPlayer or false
  end
  return { gv.uid, gv.model_id, p.x, p.y, p.z, gv.heading, v.x, v.y, v.z, raw(gv, "heavy"), raw(gv, "wails"), raw(gv, "safe"), what, to, way, prey, top, lead, rawget(gv, "softness") or 1, raw(gv, "rights"), rawget(gv, "beam") or {} }
end
-- cars run by the scripts move only where the physics put them; x, y, z, heading, speed, damage
function campaign_pose(uid, x, y, z, heading, speed, damage)
  local gv = world.vehicles[uid]
  if not gv then return end
  world.set_pose(gv, vec.vector(x, y, z, 1), heading)
  gv.speed, gv.speedAlongHeading, gv.displayedSpeed, gv.damage = speed, speed, speed, damage
  gv.velocity[0], gv.velocity[1], gv.velocity[2] = math.sin(heading) * speed, 0, math.cos(heading) * speed
  if vehicleManager.vehiclesByGameVehicle[gv] then vehicleManager.updatePositionCaches(gv) end
end

---------------------------------------------------------------- the session
function campaign_open(n)
  profile.Progression = n
  if not open_script("loadfiles.lua") then campaign_check() end
  flagGameReadyForLaunch("", nil, nil)
end
-- The game's own screens after a mission are not built. Lost: the attempt ends here and Rust asks. Won: they run unseen
local watched, prompt
local function watch()
  local m = feedbackSystem.menusMaster
  local show, clear = m.primaryTextPrompt, m.clearPrimaryTextPrompt
  m.primaryTextPrompt = function(text, ...) prompt = text return show(text, ...) end
  m.clearPrimaryTextPrompt = function(...) prompt = nil return clear(...) end
  progressionSystem.challengeFailed = function() failed = true end
  local ends = localPlayer.challenge.endScreen
  localPlayer.challenge.endScreen = function(task, params)
    if params.rating == "FAIL" then
      failed, reason = true, params.failReason or ""
    else
      mission_lenient()
      return ends(task, params)
    end
  end
end
-- The camera at the driver's eyes is that of ReDSF; the scripts only ask for it
local eyes, asked = false, nil
local function cameras()
  if not CameraSystemRegisterUpdate or CameraSystemRegisterUpdate == asked then return end
  local own = CameraSystemRegisterUpdate
  asked = function(name, camera, kind, f, ...)
    if f and f == Camera_Function_Vehicle_Driver_Eye_Cam then eyes = true else return own(name, camera, kind, f, ...) end
  end
  CameraSystemRegisterUpdate = asked
end
function campaign_step()
  cameras()
  world.tick()
  campaign_check()
  if watched ~= profile.Progression and mission_car() and not scene and not localPlayer.challenge.showingEndScreen then
    if not watched then watch() end
    if watched then eyes, prompt = false, nil end
    watched = profile.Progression
    mission_strict(looked)
  end
end
-- the scene that waits, does the player drive, the step, lost, the player's car, all cars, the part of the city that is open
local known = {}
-- A new velocity that the scripts gave the player's car since the last step
local function kicked(gv)
  local v = gv and gv.velocity
  local new = gv and known.car == gv and known.v ~= v
  known.car, known.v = gv, v
  return new and { v.x, v.y, v.z } or {}
end
function campaign_state()
  local cars, mine = {}, mission_car()
  for _, gv in pairs(world.vehicles) do cars[#cars + 1] = told(gv) end
  local free, doors = left, {}
  for uid in pairs(away) do doors[#doors + 1] = uid end
  left = {}
  -- set by enableCityLocking
  local lock = CityLockManager.CityLockActive == true and tostring(CityLockManager.CityLockState) or ""
  return { scene and tostring(scene.id) or "", world.controller and true or false, profile.Progression, failed, mine and mine.uid or 0, cars, free, doors, tostring(reason), lock, set, eyes, kicked(mine), watched and feedbackSystem.menusMaster.primaryPromptActive and tostring(prompt) or "", table.concat(moods, " "), isWillpowerEnabled and isWillpowerEnabled() and true or false }
end
