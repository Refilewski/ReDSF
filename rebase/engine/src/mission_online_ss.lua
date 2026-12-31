-- Local session adapter for split-screen modes.
local session
local outcomes_installed = false

-- The split-screen result screen is normally driven by the multiplayer phase
-- manager. Keep the original task completion flags and restart the local round.
local function install_results()
  if outcomes_installed then return end
  outcomes_installed = true
  local tick = native_outcomes_tick
  native_outcomes_tick = function()
    local restarted = tick and tick()
    local current = session
    if not current then return restarted end
    local inst = current.instance
    local now = world.time
    if not current.due then
      local result
      if current.name == "SS ShowDown" then
        local mine = localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
        local other = current.opponent and current.opponent.gameVehicle
        if not mine or mine.damage >= 1 then result = "Showdown lost"
        elseif other and other.damage >= 1 then result = "Showdown won"
        elseif now-current.started >= 120 then result = "Showdown ended" end
      elseif inst.networkVars.isComplete then
        result = "Split-screen round complete"
      elseif inst.challenge.settings.modeTimeLimit and now-current.started >= inst.challenge.settings.modeTimeLimit then
        result = "Split-screen round ended"
      end
      if result then
        native_outcomes_publish(result)
        current.due = now+3
      end
    elseif now >= current.due then
      local name = current.name
      inst:delete()
      native_mission_select(name)
      return true
    end
    return restarted
  end
end

local supported = {
  ["SS ShowDown"]=true, ["SS Survival"]=true, ["SS Clean the streets"]=true,
  ["SS Go the Distance"]=true, ["SS Freedrive"]=true
}
function native_ss_supported(name) return supported[name] == true end

local function normalize_tasks(instance)
  local lookup = {}
  for key, make in pairs(instance.taskList or {}) do
    if type(make) == "function" then
      lookup[key] = function(...)
        local tasks = make(...)
        if tasks and tasks[1] and tasks[1].task then return {tasks} end
        return tasks
      end
    else lookup[key] = make end
  end
  instance.taskList = lookup
end

local function spawn_vehicle(p, h, model)
  return vehicleManager.spawnVehicle({position=p, heading=h or 0, modelID=model})
end

function native_ss_start(data, old_model)
  local challenge = data.challenge
  local name = challenge.name
  assert(supported[name], "unsupported split-screen mode")
  local sp = assert(challenge.spawnPositions and challenge.spawnPositions[1], "missing split-screen spawn")
  if challenge.buildSpawnPositionFunctions and challenge.buildSpawnPositionFunctions[1] then
    challenge.buildSpawnPositionFunctions[1](sp)
  end
  local pos = assert(sp.positionA, "missing split-screen start")
  local model = sp.playerOneVehicle and sp.playerOneVehicle.vehicleID or old_model or 62
  native_mission_shift(0, model, pos.x, pos.y, pos.z, sp.headingA or 0, 0, 0)
  install_results()
  local trafficList = TrafficSystem.vehicleList
  local trail_count = GameVehicleResource.interceptingTrailCount
  local opponent
  local traffic = {}
  if name == "SS Survival" then
    TrafficSystem.vehicleList = function(p, radius)
      local out = {}
      for i = #traffic, 1, -1 do
        local gv = traffic[i]
        if not gv.isValid or vehicleManager.vehiclesByGameVehicle[gv] then
          table.remove(traffic,i)
        elseif (gv.position-p):length() <= radius then out[#out+1] = gv end
      end
      if #out == 0 then
        local v = localPlayer.currentVehicle
        local h = v.gameVehicle.heading
        local q = vec.vector(p.x+math.sin(h)*40,p.y,p.z+math.cos(h)*40,1)
        local gv = engine.impl.GameVehicleResource.create {Model_Id=62,Position=q,Heading=h+math.pi}
        traffic[#traffic+1] = gv
        out[1] = gv
      end
      return out
    end
  end
  local location = phaseManager.playlistSupport.getSelectedLocation
  phaseManager.playlistSupport.getSelectedLocation = function() return 1 end
  local instance = challengeSystem.createInstance(data, nil, cards.ReverseMissionNetworkLookup[name], 1)
  local delete = instance.delete
  instance.delete = function(self, ...)
    if not self.challenge then return end
    if self._native_ss_deleting then return end
    self._native_ss_deleting = true
    if session and session.instance == self then session = nil end
    TrafficSystem.vehicleList = trafficList
    GameVehicleResource.interceptingTrailCount = trail_count
    if opponent then
      engine.impl.ActiveLifeAI.stopActiveLife(opponent.gameVehicle)
      opponent:delete()
      opponent = nil
    end
    for _,gv in ipairs(traffic) do
      if gv.isValid and not vehicleManager.vehiclesByGameVehicle[gv] then engine.impl.GameVehicleResource.destroy(gv) end
    end
    phaseManager.playlistSupport.getSelectedLocation = location
    -- Local vehicles can be destroyed immediately when their tasks release
    -- them. The host does not retain an orphanage between rounds.
    for _, task in pairs(self.taskObjectsByActorID) do
      local agent = task.coreData and task.coreData.agent
      if agent and agent.isVehicle then agent.makeOrphan = agent.delete end
    end
    local result = delete(self, ...)
    localPlayerManager.players[1] = nil
    return result
  end
  normalize_tasks(instance)
  localPlayer.playerID = 0
  local bot
  if name ~= "SS ShowDown" and name ~= "SS Freedrive" then
    local h = sp.headingA or 0
    local bp = vec.vector(pos.x+math.cos(h)*5,pos.y,pos.z-math.sin(h)*5,1)
    local bm = sp.playerTwoVehicle and sp.playerTwoVehicle.vehicleID or 192
    bot = spawn_vehicle(bp,h,bm)
    bot.localID,bot.currentVehicle,bot.inZap,bot.zapToNewVehicle = 1,bot,false,false
    local proxy = {currentVehicle=bot,localID=1,playerID=1,abilityPoints=100,pointSync=localPlayer.pointSync,challenge={retryingMission=false},inZap=false,zapToNewVehicle=false,
      getTaskObject=function() return instance.taskObjectsByActorID["Player 2"] end,
      missionSupport={isSubTaskObject=function() return false end,
        getMainTaskObject=function() return nil end, getHookedMission=function() return nil end,
        releaseInstanceHook=function() end, removeSubTaskObject=function() end,
        clearMainTaskObject=function() end},
      blockAbility=function() end}
    localPlayerManager.players[1] = proxy
  end
  instance.currentSSLevel = 1
  if instance.initiateChallenge then instance.initiateChallenge(instance) end
  if name == "SS Survival" then
    checkpointSystem.clearNoneSyncronisedCheckpoint()
    for level, info in ipairs(sp.levelData) do
      for _, cp in ipairs(info.route) do
        checkpointSystem.createNoneSyncronisedCheckpoint(instance.instanceID, level, cp)
      end
    end
    instance:multiplayerAttachPlayer(localPlayer)
    if bot then instance:newActorFromAgent("Player 2",bot) end
    checkpointTracker.addTracker(localPlayer:getTaskObject(), localPlayer.currentVehicle.gameVehicle)
    instance.missionStart = nil
  elseif name == "SS Clean the streets" then
    instance:multiplayerAttachPlayer(localPlayer)
    if bot then instance:newActorFromAgent("Player 2",bot) end
    -- The original starts the racer grid in missionStart. Location 1 is the
    -- chosen local route and has the same level data as the session.
    for level, checkpoints in ipairs(sp.targetPositions) do
      for j, cp in ipairs(checkpoints) do
        if j ~= 1 then checkpointSystem.createNoneSyncronisedCheckpoint(instance.instanceID, level, cp) end
      end
    end
    local ok, err = pcall(instance.missionStart, instance)
    if not ok then error(err) end
    instance.missionStart = nil
  else
    instance:multiplayerAttachPlayer(localPlayer)
    if bot then instance:newActorFromAgent("Player 2",bot) end
  end
  if name == "SS ShowDown" then
    local h = sp.headingA or 0
    local p = vec.vector(pos.x+math.sin(h)*40, pos.y, pos.z+math.cos(h)*40, 1)
    opponent = spawn_vehicle(p, h, sp.playerTwoVehicle and sp.playerTwoVehicle.vehicleID or 192)
    engine.impl.ActiveLifeAI.createActiveLife(opponent.gameVehicle)
    engine.impl.ActiveLifeAI.setBehaviour(opponent.gameVehicle, "Chase", localPlayer.currentVehicle.gameVehicle)
  end
  instance.kickStartTaskObjects = function(self)
    for id, obj in pairs(self.taskObjectsByActorID) do
      if id ~= "Player 1" and id ~= "Player 2" then obj:initiate() end
    end
    local second = self.taskObjectsByActorID["Player 2"]
    if second then second:initiate() end
    local player = self.taskObjectsByActorID["Player 1"]
    if player then player:initiate(); localPlayer.missionSupport:setMainTaskObject(player) end
  end
  instance.startInstanceTaskObjects = function(self) self:kickStartTaskObjects() end
  instance.networkVars.phase = WaitingForPlayersStateIndex
  instance.syncedPhase = WaitingForPlayersStateIndex
  instance:startInstance()
  if name == "SS Go the Distance" then
    local trail = instance.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]].coreData.agent.gameVehicle
    GameVehicleResource.interceptingTrailCount = function(gv)
      if not gv or not trail.isValid then return 0 end
      local dx, dz = gv.position.x-trail.position.x, gv.position.z-trail.position.z
      local h = trail.heading
      local along = dx*math.sin(h)+dz*math.cos(h)
      local across = dx*math.cos(h)-dz*math.sin(h)
      local aligned = math.cos((gv.heading or 0)-h)
      return along < 0 and along > -70 and math.abs(across) < 6 and aligned > 0.6 and 1 or 0
    end
  end
  if bot then
    local ai = engine.impl.ActiveLifeAI
    ai.createActiveLife(bot.gameVehicle)
    if name == "SS Survival" then
      local route = sp.levelData[1].route
      for key,r in pairs(routes or {}) do
        if r.checkpoints == route then ai.setBehaviour(bot.gameVehicle,"FollowRoute",key,{}); ai.setRouteLoop(bot.gameVehicle,true); break end
      end
      local task = instance.taskObjectsByActorID["Player 2"]
      if task then checkpointTracker.addTracker(task,bot.gameVehicle) end
    else
      local target = instance.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
      if target then ai.setBehaviour(bot.gameVehicle,"Chase",target.coreData.agent.gameVehicle) end
    end
  end
  session = {instance=instance, name=name, started=world.time, opponent=opponent}
  return instance
end
