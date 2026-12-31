-- Bridge between the game's script loader and the host world.
local compile, traceback, hook = loadstring, debug.traceback, debug.sethook
local function describe_error(e)
  return traceback(tostring(e), 2)
end
local standard = {debug=debug, string=string, math=math, table=table, coroutine=coroutine}
local gc = collectgarbage
function collectgarbage(what, value)
  if what == "setpause" then return 200 end
  return gc(what or "collect", value or 0)
end
local output = print
local chunks = {}
for key, bytes in pairs(missionChunks) do
  local pkg, path = key:match("^([^:]+):(.+)$")
  if pkg then
    chunks[pkg] = chunks[pkg] or {}
    local relative = path:match("^common/(.+)$") or path:match("^modes/[^/]+/(.+)$") or path
    chunks[pkg][relative] = bytes
    chunks[pkg][path] = bytes
  end
end
for pkg, files in pairs(chunks) do
  local mode = pkg:match("^scripts(.+)$")
  if mode and not files["filelist.lua"] then files["filelist.lua"] = files[mode .. "filelist.lua"] end
end
missionChunks = nil
-- Mission cards are data chunks. Read them in an isolated environment to find
-- the package that owns each card without changing the live mission state.
local catalog, owners = {}, {}
for pkg, files in pairs(chunks) do
  if pkg ~= "scriptsluascripts" and pkg ~= "scriptscore" then
    for path, bytes in pairs(files) do
      if not path:find("/",1,true) and bytes:find("MissionID",1,true) then
        local f = compile(bytes, "card " .. path)
        if f then
          local env = {cards={Missions={}}, vec=vec, math=math, string=string, table=table,
                       pairs=pairs, ipairs=ipairs, type=type, tonumber=tonumber, tostring=tostring}
          setfenv(f, env)
          if pcall(f) then
            for _, card in pairs(env.cards.Missions) do
              if type(card) == "table" and card.name then
                owners[card.name] = owners[card.name] or {}
                owners[card.name][pkg] = true
              end
            end
          end
        end
      end
    end
  end
end
local catalogList, displayNames, duplicateNames = {}, {}, {}
for name, packages in pairs(owners) do
  local list = {}
  for pkg in pairs(packages) do list[#list+1] = pkg end
  table.sort(list)
  catalog[name] = list[1] -- Keep unqualified names usable by scripts and the CLI.
  if #list == 1 then
    catalogList[#catalogList+1] = name
  else
    duplicateNames[name] = true
    for _, pkg in ipairs(list) do
      local display = name .. " [" .. pkg .. "]"
      catalog[display], displayNames[display] = pkg, name
      catalogList[#catalogList+1] = display
    end
  end
end
table.sort(catalogList)
function native_mission_names() return catalogList end
local openPackage
local function normalize(path)
  return path:lower():gsub("\\", "/"):gsub("^media/luascripts/", ""):gsub("/+", "/")
end
engine.impl.ScriptLoader = {
  ri_openScriptPackage = function(path)
    local pkg = path:lower():match("(scripts[%w_]+)%.fchunk")
    if not pkg or not chunks[pkg] then error("missing script package " .. path) end
    openPackage = pkg
  end,
  ri_closeScriptPackage = function() openPackage = nil end,
  ri_scriptPackageLoaded = function() return openPackage ~= nil end,
  ri_loadfile = function(path)
    local p = normalize(path)
    local bytes = openPackage and chunks[openPackage][p] or nil
    bytes = bytes or (chunks.scriptsluascripts and chunks.scriptsluascripts[p])
    if not bytes then return "missing script " .. p, nil end
    local f, err = compile(bytes, "@" .. p)
    return err, f
  end,
}
engine.install()
engine.impl.physics.LineCheck = function(p)
  local length = p.Length or 0
  local pos, dir = p.Position, p.Heading
  if not pos or not dir then
    return {Normal=vec.vector(0,1,0,0), Position=pos, Hit=false, Intercept=length}
  end
  local hit, distance, nx, ny, nz = false, length, 0, 1, 0
  if missionLineCheck then
    hit,distance,nx,ny,nz = missionLineCheck(pos.x,pos.y,pos.z,dir.x,dir.y,dir.z,length)
  end
  return {Normal=vec.vector(nx,ny,nz,0),
          Position=vec.vector(pos.x+dir.x*distance,pos.y+dir.y*distance,pos.z+dir.z*distance,1),
          Hit=hit, Intercept=distance}
end
local atlas = engine.impl.Atlas
atlas.ClosestRoadIndexAndDistanceAlong = function(p)
  return missionRoadClosest(p.x,p.y,p.z)
end
atlas.RoadLength = function(id) local n = missionRoadInfo(id); return n end
atlas.AverageRoadWidth = function(id) local _, n = missionRoadInfo(id); return n end
atlas.DoesRoadHaveDrivingLanes = function(id) local _, _, n = missionRoadInfo(id); return n ~= 0 end
atlas.RoadPositionAtDistanceAlong = function(id,s)
  local x,y,z = missionRoadAt(id,s)
  return vec.vector(x,y,z,1)
end
atlas.RoadTransformationAtDistanceAlongAndDistanceAcross = function(id,s,across)
  local x,y,z,dx,dy,dz = missionRoadAt(id,s)
  local m = vec.matrix()
  m[0],m[1],m[2] = vec.vector(dz,0,-dx,0),vec.vector(0,1,0,0),vec.vector(dx,dy,dz,0)
  m[3] = vec.vector(x+dz*(across or 0),y,z-dx*(across or 0),1)
  return m
end
atlas.TableOfExitsAtExtremityOfRoadIndex = function(id,side)
  return missionRoadExits(id,side=="End" and 1 or 0)
end
engine.impl.GameVehicleResource.getHeadingSpeedDamage = function(gv)
  return gv.heading, gv.speed, gv.damage
end
local createCamera = engine.impl.CameraSystem.CreateCamera
engine.impl.CameraSystem.CreateCamera = function(...)
  local camera = createCamera(...)
  function camera:newBehaviour(name, ...) self.behaviour = name end
  function camera:deleteBehaviour() self.behaviour = nil end
  return camera
end
local swept = engine.impl.GameVehicleResource.withinSweptRadius
local radius = engine.impl.GameVehicleResource.withinRadius
engine.impl.GameVehicleResource.withinSweptRadius = function(a,b,c,d,r)
  if not a or not c then return false end
  return swept(a,b,c,d,r or 0)
end
engine.impl.GameVehicleResource.withinRadius = function(a,b,r)
  if not a or not b then return false end
  return radius(a,b,r or 0)
end
MediaPath = "Media\\"
failed = {}
function protect(what, f, ...)
  local args = {...}
  local budget = 50
  hook(function()
    budget = budget - 1
    if budget < 0 then hook(); error("endless loop", 2) end
  end, "", 1000000)
  local good, err = xpcall(function() return f(unpack(args)) end, describe_error)
  hook()
  if not good then
    local key = err:match("^[^\n]*")
    failed[key] = (failed[key] or 0) + 1
    if failed[key] == 1 then missionErrors[#missionErrors+1] = what .. ": " .. err end
  end
  return good
end
function open_script(path)
  local err, f = ScriptLoader.ri_loadfile(MediaPath .. "LuaScripts\\" .. path)
  if not f then error(err) end
  return protect(path, f)
end
function loadfile(path)
  local err, f = ScriptLoader.ri_loadfile(path)
  return f, err
end
missionErrors = {}
-- Keep the host's diagnostics available without printing every simulated event.
print = function() end
io, os, dofile, loadstring, load = nil, nil, nil, nil, nil
function require(name) return assert(standard[name], "unavailable module " .. name) end
mission_booted = false
local function native_mission_boot_fresh()
  if not open_script("loadfiles.lua") then error("could not load game scripts") end
  flagGameReadyForLaunch("", nil, nil)
  local stable, previous = 0, nil
  for i=1, 10800 do
    world.tick()
    if next(failed) then error(missionErrors[1]) end
    local _, instance = next(challengeSystem and challengeSystem.instances or {})
    local name = instance and instance.challenge and instance.challenge.name
    local gv = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
    if name and gv and name == previous then stable = stable + 1 else stable = 0 end
    previous = name
    if stable >= 240 then
      mission_booted = true
      world.player_target = function() return nil end
      return
    end
  end
  error("game did not start a mission")
end
function native_mission_boot()
  if mission_booted then return end
  -- The script loader starts the opening mission only in a fresh session.
  -- Restore the player's saved flags before selecting the requested card.
  local saved = profile
  profile = {Progression=1, Willpower=0}
  local ok, err = pcall(native_mission_boot_fresh)
  profile = saved
  if not ok then error(err) end
  -- Mode packages may be loaded repeatedly in one session. Their HUD scripts
  -- register the same sidebar again when the package is reopened.
  if onlineSideBar and onlineSideBar.registerSideBar then
    local register, builders = onlineSideBar.registerSideBar, {}
    onlineSideBar.registerSideBar = function(id, build)
      local slot = builders[id]
      if slot then slot.build = build; return end
      slot = {build=build}
      builders[id] = slot
      register(id, function(...) return slot.build(...) end)
    end
  end
  if faceOffSystem and faceOffSystem.registerFaceOff then
    local register = faceOffSystem.registerFaceOff
    faceOffSystem.registerFaceOff = function(name, settings, goals, build)
      local existing = faceOffSystem.faceOffPool[tostring(name)]
      if existing then
        existing.settings, existing.goals, existing.buildFunctions = settings or {}, goals, build
      else
        register(name, settings, goals, build)
      end
    end
  end
  progressionSystem.setSavedMissions()
  local pot = math.floor(tonumber(profile.Progression) or 1)
  if challengeProgressionTable[pot] then progressionSystem.currentProgression = pot end
end
local mpSessions = {}
function native_mission_select(identifier)
  native_mission_boot()
  local name = displayNames[identifier] or identifier
  local pkg = catalog[identifier]
  if not pkg then error("unknown mission or challenge: " .. identifier) end
  native_mission_prepare_abilities(name)
  local loadedPackage = type(g_currentModePackage) == "string" and g_currentModePackage:lower() or ""
  local wantedPackage = pkg:sub(8):lower()
  local wrongPackage = duplicateNames[name] and loadedPackage ~= wantedPackage
  local old_x,old_y,old_z,old_h,old_model = native_mission_spawn()
  native_outcomes_install()
  if localPlayer then localPlayer.playerID = localPlayer.playerID or 0 end
  local _, instance = next(challengeSystem.instances or {})
  if instance and instance.challenge.name == name and not wrongPackage then return end
  if not cardSystem.formattedMissionData[name] or wrongPackage then
    for _, current in pairs(challengeSystem.instances or {}) do current:delete() end
    local loaded = false
    loadMode(pkg:sub(8), function() loaded = true end)
    for i=1,10800 do
      if loaded then break end
      world.tick()
      if next(failed) then error(missionErrors[1]) end
    end
    if not loaded then error("could not load mission package " .. pkg) end
  end
  -- The standalone tutorial package refers to temporary cutscene callbacks
  -- absent from the shipped scripts. Advance its cutscene conditions when
  -- the host has no cutscene for those callbacks.
  if CutsceneFiles then
    CutsceneFiles.tutorials = CutsceneFiles.tutorials or {}
    local function finish_tutorial_cutscene()
      if not localPlayer then return end
      local player = localPlayer
      player.inCutscene = true
      world.after(1, function() player.inCutscene = false end)
    end
    for _, key in ipairs({"TemporaryBoostTutorialPart1", "TemporaryRamTutorialPart1"}) do
      if not CutsceneFiles.tutorials[key] then CutsceneFiles.tutorials[key] = finish_tutorial_cutscene end
    end
  end
  local mission, pot = progressionSystem.findMissionInProgression(name)
  if not mission then
    local data = assert(cardSystem.formattedMissionData[name], "missing card " .. name)
    local preview = vehicleManager.previewVehicleManager
    if not progressionSystem.findMissionInProgression(name) and preview and preview.challengeHUDPanel then
      local update = preview.challengeHUDPanel
      preview.challengeHUDPanel = function(challengeName)
        if progressionSystem.findMissionInProgression(challengeName) then return update(challengeName) end
      end
    end
    for _, current in pairs(challengeSystem.instances or {}) do current:delete() end
    -- Multiplayer tutorials normally receive actor spawns from the session.
    -- Supply local training actors using the tutorial's own route and vehicle.
    if name == "MP general mechanics tutorial" or name == "MP shift impulse tutorial"
        or name == "MP shift take tutorial" then
      local spawn = data.challenge.spawnPositions and data.challenge.spawnPositions[1]
      local vehicle = spawn and spawn.missionVehicle or 62
      for _, actor in ipairs(data.challenge.actorPool or {}) do
        if actor.playerTaskObject then
          actor.spawn = {type="As localPlayer"}
        elseif not actor.spawn then
          local route = actor.routeName and routes and routes[actor.routeName]
          local point = route and route.checkpoints and route.checkpoints[1]
          if point then
            actor.modelID = vehicle
            actor.spawn = {type="Set position", position=point.position,
                           heading=point.heading, fixedPosition=true,
                           missionTeleportLocation=point}
            local gv = localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
            if gv then
              local p, h = point.position, point.heading or 0
              world.set_pose(gv, vec.vector(p.x-math.sin(h)*25,p.y,p.z-math.cos(h)*25,1), h)
            end
          end
        end
      end
    end
    local current
    local offlineRace = name == "MP circuit race" or name == "MP pure race"
        or name == "MP rush down" or name == "MP sprint race"
        or name == "MP burning rubber" or name == "MP tag"
        or name == "MP takedown" or name == "MP trail blazer"
    local offlineSS = name == "SS ShowDown" or name == "SS Survival"
        or name == "SS Clean the streets" or name == "SS Go the Distance" or name == "SS Freedrive"
    local offlineExtra = native_extra_supported and native_extra_supported(name)
    if offlineExtra then
      current = native_extra_start(data, old_model)
    elseif offlineSS then
      current = native_ss_start(data, old_model)
    elseif offlineRace then
      -- Online launch normally supplies join thresholds from its configuration.
      -- Offline sessions cannot accept network joins.
      local join = phaseManager.timeToJoinExceptionValues
      for _, key in ipairs({"tag","trailblazer","tugOfWar","rushdown","burningRubber","teamRush","checkpointRush","sprintRace"}) do
        if join[key] == nil then join[key] = math.huge end
      end
      local session = mpSessions[name] or {round=1, scores={0,0}}
      mpSessions[name] = session
      local challenge = data.challenge
      local index = 1
      if challenge.buildSpawnPositionFunctions and challenge.buildSpawnPositionFunctions[index] then
        challenge.buildSpawnPositionFunctions[index](challenge.spawnPositions[index])
      end
      local sp = challenge.spawnPositions[index]
      native_mission_shift(0, (type(sp.missionVehicle)=="number" and sp.missionVehicle) or old_model or 62, sp.positionA.x, sp.positionA.y, sp.positionA.z, sp.headingA or 0, 0, 0)
      local previousLocal = playerManager.players[localPlayer.playerID]
      playerManager.players[localPlayer.playerID] = localPlayer
      current = challengeSystem.createInstance(data, nil, cards.ReverseMissionNetworkLookup[name], index)
      current.networkVars.roundOn = session.round
      current.nativeOfflineMP = session
      if current.assignTaskObjects then current.assignTaskObjects(current, localPlayer, localPlayer.currentVehicle) end
      current:multiplayerAttachPlayer(localPlayer)
      local aiRoute
      local pa = current.challenge.actorPool["Player 1"]
      local sp = challenge.spawnPositions[index]
      if pa and sp.route then
        for routeName,route in pairs(routes or {}) do
          if route.checkpoints == sp.route then pa.routeName = routeName; aiRoute = routeName; break end
        end
      end
      local opponent
      if sp.route or name == "MP rush down" or name == "MP burning rubber"
          or name == "MP tag" or name == "MP takedown" or name == "MP trail blazer" then
        local h = (name == "MP rush down" and sp.headingB) or sp.headingA or 0
        local p = (name == "MP rush down" and sp.positionB) or sp.positionA
        local pos = vec.vector(p.x+math.cos(h)*5-math.sin(h)*7,p.y,p.z-math.sin(h)*5-math.cos(h)*7,1)
        local vehicle = vehicleManager.spawnVehicle({modelID=(type(sp.missionVehicle)=="number" and sp.missionVehicle) or old_model or 62,position=pos,heading=h})
        if name == "MP pure race" or name == "MP sprint race" then
          current.assignTaskObjects(current, {playerID=1}, vehicle)
        elseif name == "MP takedown" then
          current:newActorFromAgent("Objective Team 1 member 1", vehicle)
        else
          current:newActorFromAgent("Player 2", vehicle)
        end
        -- Local opponents are disposed with the session instead of entering traffic.
        vehicle.makeOrphan = function(self) self:delete() end
        opponent = vehicle.gameVehicle
        local bot = {playerID=1, currentVehicle=vehicle, isLocal=false}
        playerManager.players[1] = bot
        vehicle.networkVars.onlineOwnerID = 1
        local delete = current.delete
        current.delete = function(self, fromPurge, ...)
          if not fromPurge and self.missionEnd then self.missionEnd(self) end
          engine.impl.ActiveLifeAI.stopActiveLife(opponent)
          for _, taskObject in pairs(self.taskObjectsByActorID) do
            local agent = taskObject.coreData.agent
            if agent and agent.isVehicle and not (localPlayer.currentVehicle == agent) then
              agent.makeOrphan = function(vehicle) return vehicle:delete() end
            end
          end
          local result = delete(self, fromPurge, ...)
          if playerManager.players[1] == bot then playerManager.players[1] = nil end
          if playerManager.players[localPlayer.playerID] == localPlayer then
            playerManager.players[localPlayer.playerID] = previousLocal
          end
          local vehicle = vehicleManager.vehiclesByGameVehicle[opponent]
          if vehicle and opponent.isValid and not (localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle == opponent) then
            vehicle:delete()
          end
          if not session.restarting then mpSessions[name] = nil end
          return result
        end
      end
      if current.initiateChallenge then current.initiateChallenge(current) end
      if current.missionStart then current.missionStart(current) end
      current.kickStartTaskObjects = function(self)
        for id,obj in pairs(self.taskObjectsByActorID) do
          if id ~= "Player 1" then obj:initiate() end
        end
        if opponent then
          engine.impl.ActiveLifeAI.createActiveLife(opponent)
          if sp.route then
            engine.impl.ActiveLifeAI.setBehaviour(opponent,"FollowRoute",aiRoute)
            engine.impl.ActiveLifeAI.setRoutePoints(opponent,sp.route)
            engine.impl.ActiveLifeAI.setRouteLoop(opponent,true)
          else
            engine.impl.ActiveLifeAI.setBehaviour(opponent,"Chase",localPlayer.currentVehicle.gameVehicle)
          end
        end
        local player = self.taskObjectsByActorID["Player 1"]
        if player then player:initiate() end
        if localPlayer.missionSupport:getMainTaskObject() ~= player then
          localPlayer.missionSupport:setMainTaskObject(player)
        end
      end
    else
      current = challengeSystem.createInstance(data)
    end
    local actorID
    for _, actor in ipairs(data.challenge.actorPool or {}) do
      if actor.previewMovie or actor.lockedToPlayer or actor.playerTaskObject then actorID = actor.ID; break end
    end
    local object = actorID and current.taskObjectsByActorID[actorID]
    if not offlineRace and not offlineSS and not offlineExtra and object and object.coreData.agent ~= localPlayer then
      localPlayer:SetZapLevel(0, object.coreData.agent, true, {disableZapFlash=true})
    end
  else
    if type(pot) == "number" then progressionSystem.currentProgression = pot end
    progressionSystem.forceStartMission(name, false, false)
  end
  local stable = 0
  for i=1,10800 do
    world.tick()
    if next(failed) then error(missionErrors[1]) end
    local _, current = next(challengeSystem.instances or {})
    local gv = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
    if current and current.challenge.name == name then
      stable = stable + 1
      if stable >= 240 then
        if not gv and old_x then
          local x,y,z,h,model = old_x,old_y,old_z,old_h,old_model
          local actors = current.challenge.actorPool or {}
          local actor
          for _,candidate in ipairs(actors) do
            if candidate.previewMovie or candidate.lockedToPlayer then actor = candidate; break end
          end
          local function use_pose(p, heading)
            if type(p) == "table" and p.x and p.y and p.z then
              x,y,z,h = p.x,p.y,p.z,heading or 0
              return true
            end
            return false
          end
          local settings = current.challenge.settings or {}
          local positioned = use_pose(settings.position,settings.heading)
          if not positioned and actor then
            local ms = type(actor.missionStartSpawn) == "table" and actor.missionStartSpawn
            local sp = type(actor.spawn) == "table" and actor.spawn
            local pose = ms and (ms.missionTeleportLocation or ms) or nil
            positioned = pose and use_pose(pose.position,pose.heading) or false
            if not positioned and sp then positioned = use_pose(sp.position,sp.heading) end
          end
          if not positioned then
            for _,other in ipairs(actors) do
              local sp = type(other.spawn) == "table" and other.spawn
              if sp and use_pose(sp.position,sp.heading) then positioned = true; break end
            end
          end
          if actor and type(actor.modelID) == "number" and actor.modelID > 0 then model = actor.modelID end
          local spawn = current.challenge.spawnPositions and current.challenge.spawnPositions[1]
          if spawn and not positioned then positioned = use_pose(spawn.positionA,spawn.headingA) end
          if spawn and spawn.routeName and not positioned then
            local bytes = pkg and chunks[pkg] and chunks[pkg][normalize(spawn.routeName)]
            if bytes then
              local f = assert(compile(bytes, "mission spawn route"))
              local env = setmetatable({routes={}}, {__index=_G})
              setfenv(f, env)
              f()
              for key,route in pairs(env.routes) do
                routes = routes or {}
                routes[key] = route
                local p = route.checkpoints and route.checkpoints[1]
                if p then x,y,z,h = p.position.x,p.position.y,p.position.z,p.heading or 0 end
              end
            end
            model = spawn.missionVehicle or model
          end
          native_mission_shift(0,model,x,y,z,h,0,0)
          if not localPlayer:getTaskObject() then
            if current.challenge.actorPool then
              for _,a in ipairs(current.challenge.actorPool) do
                if a.ID == "Player 1" and a.playerTaskObject then
                  current:newActorFromAgent(a.ID,localPlayer)
                  localPlayer.missionSupport:setHooksFromVehicle(localPlayer)
                  break
                end
              end
            end
          end
        end
        native_mission_prepare_abilities(name)
        return
      end
    else stable = 0 end
  end
  error("mission did not start: " .. name)
end
function native_mission_spawn()
  local gv = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  if gv then return gv.position.x, gv.position.y, gv.position.z, gv.heading, gv.model_id end
end
function native_mission_vehicles()
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  local out = {}
  for id, gv in pairs(world.vehicles) do
    if gv ~= mine and gv.isValid and type(gv.model_id) == "number" then
      out[#out+1] = {id, gv.model_id, gv.position.x, gv.position.y, gv.position.z,
                     gv.heading, gv.speed, gv.damage, gv.disableAllDamage and 1 or 0}
    end
  end
  return out
end
function native_mission_markers()
  local out = {}
  for marker in pairs(world.markers) do
    if marker.type == "Target" and marker.visible ~= false then
      local p = marker.gameVehicle and marker.gameVehicle.position or marker.position
      if p then out[#out+1] = {p.x,p.y,p.z} end
    end
  end
  return out
end
function native_mission_vehicle_damage(id, damage)
  local gv = world.vehicles[id]
  if gv and not gv.disableAllDamage then gv.damage = damage end
end
function native_mission_shift(id, model, x, y, z, heading, speed, damage)
  local gv = id > 0 and world.vehicles[id] or nil
  if id > 0 and not gv then error("mission vehicle no longer exists") end
  if not gv then
    gv = engine.impl.GameVehicleResource.create {
      Model_Id=model, Position=vec.vector(x,y,z,1), Heading=heading
    }
    gv.speed,gv.speedAlongHeading,gv.displayedSpeed,gv.damage = speed,speed,speed/0.44704,damage
  end
  local vehicle = vehicleManager.vehiclesByGameVehicle[gv] or vehicleManager.registerVehicle {gameVehicle=gv}
  if not localPlayer.inZap then localPlayer:SetZapLevel(1,nil,true) end
  localPlayer:SetZapLevel(0,vehicle,true,{disableZapFlash=true,playerInstigated=true})
  world.tick()
  if next(failed) then error(missionErrors[1]) end
  if not localPlayer.currentVehicle or localPlayer.currentVehicle.gameVehicle ~= gv then
    error("mission vehicle shift did not complete")
  end
end
local pad = engine.impl.controller.getPad
local controls = {}
engine.impl.controller.getPad = function(...)
  local p = pad(...)
  local status = p.status
  function p:status(button)
    local value = controls[button]
    if value ~= nil then
      if math.abs(value) > 0.01 then return "Pressed", value end
      return "NotPressed", 0
    end
    return status(self, button)
  end
  return p
end
function mission_input(gas, brake, steer, hand, boost, ram)
  controls.Vehicle_Accelerate = gas
  controls.Vehicle_Reverse = brake
  controls.Vehicle_Brake = brake
  controls.Vehicle_Steer = steer
  controls.Vehicle_HandBrake = hand and 1 or 0
  controls.Activate_Boost = boost and 1 or 0
  controls.Activate_Ram = ram and 1 or 0
end
function mission_drive_target() return nil end

-- Save only scalar profile values. The format contains data, never executable Lua.
local function profile_hex(s)
  return (s:gsub(".", function(c) return string.format("%02x", string.byte(c)) end))
end
local function profile_unhex(s)
  assert(#s % 2 == 0 and not s:find("[^%x]"), "invalid profile encoding")
  return (s:gsub("%x%x", function(c) return string.char(tonumber(c, 16)) end))
end
function native_mission_profile_export()
  local lines = {}
  for key, value in pairs(profile) do
    if type(key) == "string" then
      local kind, data = type(value), nil
      if kind == "string" then data = profile_hex(value)
      elseif kind == "number" and value == value and math.abs(value) < math.huge then
        data = string.format("%.9g", value)
      elseif kind == "boolean" then data = value and "1" or "0" end
      if data then lines[#lines+1] = profile_hex(key) .. "\t" .. kind:sub(1,1) .. "\t" .. data end
    end
  end
  table.sort(lines)
  return "ReDSF mission profile 1\n" .. table.concat(lines, "\n") .. "\n"
end
function native_mission_profile_import(data)
  local header = "ReDSF mission profile 1\n"
  assert(data:sub(1, #header) == header, "unsupported mission profile")
  local parsed = {}
  for line in data:sub(#header+1):gmatch("[^\n]+") do
    local key, kind, value = line:match("^(%x+)\t([snb])\t(.*)$")
    assert(key, "invalid mission profile entry")
    key = profile_unhex(key)
    if kind == "s" then parsed[key] = profile_unhex(value)
    elseif kind == "n" then
      local n = tonumber(value)
      assert(n and n == n and math.abs(n) < math.huge, "invalid profile number")
      parsed[key] = n
    else
      assert(value == "0" or value == "1", "invalid profile boolean")
      parsed[key] = value == "1"
    end
  end
  for key, value in pairs(parsed) do profile[key] = value end
end

local function native_mp_tick()
  local _, instance = next(challengeSystem.instances or {})
  local session = instance and instance.nativeOfflineMP
  if not session or not instance.networkVars.isComplete then return false end
  if not session.due then
    local a,b
    if instance.challenge.name == "MP sprint race" then
      -- The original sprint scoring awards 10/5 points, scaled by progress
      -- for racers who have covered less than half of the route.
      local points = #instance.challenge.spawnPositions[instance.networkVars.routeIndex].route
      local function progress(id)
        local obj = instance.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[id+1]]
        local task = obj and obj.namedTasks.checkpoints
        return task and (task.networkVars.checkpoints - 1 + task.networkVars.laps * points) or 0
      end
      local p,q = progress(0),progress(1)
      local function award(base, value) return math.ceil(base * math.min(1, value / math.max(1,points) * 2)) end
      if p >= q then a,b = award(10,p),award(5,q)
      else a,b = award(5,p),award(10,q) end
    elseif instance.getTeamFinalScore and (instance.challenge.name == "MP burning rubber" or instance.challenge.name == "MP rush down") then
      a,b = instance.getTeamFinalScore(instance)
      local team = PlayerGamePlay.getPlayerTeam(localPlayer.playerID)
      if (instance.challenge.name == "MP burning rubber" and team == 2)
          or (instance.challenge.name == "MP rush down" and team ~= instance.networkVars.roundOn) then a,b = b,a end
    elseif instance.getPlayerFinalScore then
      a = instance.getPlayerFinalScore(instance, 0)
      b = instance.getPlayerFinalScore(instance, 1)
    end
    session.scores[1] = session.scores[1] + (tonumber(a) or 0)
    session.scores[2] = session.scores[2] + (tonumber(b) or 0)
    session.due = world.time + 3
  elseif world.time >= session.due then
    local name = instance.challenge.name
    local rounds = instance.challenge.settings.numRounds or 1
    if session.round < rounds then
      session.round, session.due, session.restarting = session.round + 1, nil, true
      instance:delete()
      native_mission_select(name)
      session.restarting = false
      native_outcomes_publish("Round " .. session.round .. " of " .. rounds)
    else
      local a,b = session.scores[1],session.scores[2]
      instance:delete()
      native_outcomes_publish(a > b and "Mission complete" or a < b and "Mission failed" or "Draw")
    end
    return true
  end
  return false
end
function native_mission_step(x, y, z, heading, speed, damage)
  local gv = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  if gv then
    world.set_pose(gv, vec.vector(x,y,z,1), heading)
    gv.speed, gv.speedAlongHeading, gv.displayedSpeed, gv.damage = speed, speed, speed / 0.44704, damage
    gv.velocity[0],gv.velocity[1],gv.velocity[2] = math.sin(heading)*speed,0,math.cos(heading)*speed
    if engine.impl.player then engine.impl.player.position = gv.position end
  end
  world.tick()
  if next(failed) then error(missionErrors[1]) end
  local restarted = native_mp_tick()
  if native_outcomes_tick() then restarted = true end
  local _, instance = next(challengeSystem and challengeSystem.instances or {})
  return instance and instance.challenge and instance.challenge.name, restarted or false
end
