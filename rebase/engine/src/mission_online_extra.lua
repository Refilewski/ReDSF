-- Local opponents and authoritative scoring for online modes without a network session.
local session
local installed = false
local names = {
  ["MP checkpoint rush"] = true,
  ["MP team circuit race"] = true,
  ["MP tug of war"] = true
}

local function install_tick()
  if installed then return end
  installed = true
  local previous = native_outcomes_tick
  native_outcomes_tick = function()
    local restarted = previous and previous()
    local s = session
    if not s then return restarted end
    local inst, now = s.instance, world.time
    if s.due then
      if now >= s.due then
        inst:delete()
        native_mission_select(s.name)
        return true
      end
      return restarted
    end
    if now < s.next then return restarted end
    s.next = now + 0.1
    local bot, vehicle = s.bot, s.vehicle
    if not vehicle.gameVehicle or not vehicle.gameVehicle.isValid then return restarted end
    bot.position = vehicle.position
    local result
    if s.name == "MP tug of war" then
      local flag = inst.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
      flag = flag and flag.coreData.agent
      if flag then
        local mine = localPlayer.currentVehicle
        local pickup = inst.challenge.settings.flagPickupRadius or 5
        if flag.onFloor and flag.active then
          if mine and not localPlayer.inZap and (mine.position-flag.position):length() < pickup then
            flag:setOwner(mine,0)
          elseif (vehicle.position-flag.position):length() < pickup then
            flag:setOwner(vehicle,1)
          end
        elseif flag.owner == vehicle and (vehicle.position-s.spawn.baseB):length() < 12.5 then
          s.red = s.red + 1
          inst.teamScores.team2 = s.red
          flag:packageDropped(s.spawn.target, true)
        elseif mine and flag.owner == mine and (mine.position-s.spawn.baseA):length() < 12.5 then
          s.blue = s.blue + 1
          inst.teamScores.team1 = s.blue
          flag:packageDropped(s.spawn.target, true)
        end
        local score = inst.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]].namedTasks.score
        if score then score.networkVars.blueTeam,score.networkVars.redTeam = s.blue,s.red end
        local target = flag.owner == vehicle and s.spawn.baseB or flag.position
        engine.impl.ActiveLifeAI.setBehaviour(vehicle.gameVehicle,"GetToPosition",target)
        if s.red+s.blue >= (inst.challenge.settings.numRounds or 3) or
           math.max(s.red,s.blue) >= (inst.challenge.settings.targetScore or 5) then
          result = s.blue > s.red and "Blue team won" or "Red team won"
        end
      end
    else
      local package = inst.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
      local tracking = package and package.namedTasks.gateTracking
      if tracking then
        local vars = tracking.networkVars
        local p1 = inst.taskObjectsByActorID["Player 1"]
        local p2 = inst.taskObjectsByActorID["Player 2"]
        local a = p1 and p1.namedTasks.checkpoints and p1.namedTasks.checkpoints.networkVars.checkpointsPassed or 0
        local b = p2 and p2.namedTasks.checkpoints and p2.namedTasks.checkpoints.networkVars.checkpointsPassed or 0
        if a ~= s.a or b ~= s.b then
          s.a, s.b = a,b
          if s.name == "MP team circuit race" then
            vars.blueTeamTotalCheckPoints,vars.redTeamTotalCheckPoints = a,b
            vars.blueTeamScore,vars.redTeamScore = a*(inst.challenge.settings.gateScore or 1),b*(inst.challenge.settings.gateScore or 1)
          end
          vars.totalCheckPoints = math.max(a,b)+1
          vars.leadPlayerID = a >= b and 0 or 1
          vars.leadCheckPoint = (math.max(a,b) % #s.spawn.route) + 1
        end
      end
    end
    if not result and (inst.networkVars.isComplete or now-s.started >= (inst.challenge.settings.modeTimeLimit or 480)) then
      result = "Online event complete"
    end
    if result then
      native_outcomes_publish(result)
      s.due = now+3
    end
    return restarted
  end
end

function native_extra_supported(name) return names[name] == true end

function native_extra_start(data, old_model)
  local challenge, name = data.challenge, data.challenge.name
  assert(names[name], "unsupported local online event")
  local sp = assert(challenge.spawnPositions[1])
  challenge.buildSpawnPositionFunctions[1](sp)
  native_mission_shift(0, old_model or 62, sp.positionA.x,sp.positionA.y,sp.positionA.z,sp.headingA or 0,0,0)
  install_tick()
  localPlayer.playerID = 0
  local previous = playerManager.players[0]
  local previousBot = playerManager.players[1]
  local previousTeam = PlayerGamePlay.getPlayerTeam
  local previousLockedArea = zap.vehicleInLockedArea
  local previousRequest, previousDrop = packageManager.sendFlagRequest, packageManager.sendFlagDropRequest
  local thresholds = phaseManager.timeToJoinExceptionValues
  local oldCheckpoint, oldTeam, oldTug = thresholds.checkpointRush, thresholds.teamRush, thresholds.tugOfWar
  thresholds.checkpointRush, thresholds.teamRush, thresholds.tugOfWar = math.huge,math.huge,math.huge
  playerManager.players[0] = localPlayer
  PlayerGamePlay.getPlayerTeam = function(id)
    if id == 0 then return 1 end
    if id == 1 then return 2 end
    return previousTeam(id)
  end
  checkpointTracker.release()
  local inst = challengeSystem.createInstance(data,nil,cards.ReverseMissionNetworkLookup[name],1)
  inst.teamScores = {team1=0,team2=0}
  inst.playerScores = {0,0}
  local originalDelete = inst.delete
  local bot, vehicle
  inst.delete = function(self,...)
    if self._native_extra_deleting or not self.challenge then return end
    self._native_extra_deleting = true
    if session and session.instance == self then session = nil end
    if playerManager.players[0] == localPlayer then playerManager.players[0] = previous end
    if playerManager.players[1] == bot then playerManager.players[1] = previousBot end
    PlayerGamePlay.getPlayerTeam = previousTeam
    zap.vehicleInLockedArea = previousLockedArea
    packageManager.sendFlagRequest, packageManager.sendFlagDropRequest = previousRequest,previousDrop
    thresholds.checkpointRush,thresholds.teamRush,thresholds.tugOfWar = oldCheckpoint,oldTeam,oldTug
    if vehicle and vehicle.gameVehicle then engine.impl.ActiveLifeAI.stopActiveLife(vehicle.gameVehicle) end
    for _,obj in pairs(self.taskObjectsByActorID) do
      local a = obj.coreData and obj.coreData.agent
      if a and a.isVehicle then a.makeOrphan = a.delete end
    end
    return originalDelete(self,...)
  end
  if inst.assignTaskObjects then inst.assignTaskObjects(inst,localPlayer,localPlayer.currentVehicle) end
  inst:multiplayerAttachPlayer(localPlayer)
  if inst.initiateChallenge then inst.initiateChallenge(inst) end
  local h = sp.headingA or 0
  local p = sp.positionA
  local pos = vec.vector(p.x+math.cos(h)*5-math.sin(h)*7,p.y,p.z-math.sin(h)*5-math.cos(h)*7,1)
  vehicle = vehicleManager.spawnVehicle({modelID=old_model or 62,position=pos,heading=h})
  bot = {playerID=1,localID=1,currentVehicle=vehicle,isLocal=false,isPlayer=true,name="Opponent",
    position=vehicle.position,inZap=false,blockAbility=function() end,
    getTaskObject=function() return inst.taskObjectsByActorID["Player 2"] end}
  playerManager.players[1] = bot
  vehicle.networkVars.onlineOwnerID = 1
  inst:newActorFromAgent("Player 2",bot)
  if name == "MP tug of war" then
    -- Local play has no online city-lock session.
    zap.vehicleInLockedArea = function() return false end
    inst.missionStart = function(self)
      local flag = self.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
      MPZapToAction.setZapToAction(2,flag.coreData.agent)
      packageManager.setInvulnerabilityTime(2)
    end
    packageManager.sendFlagRequest = function(id, car, ...)
      local task = inst.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
      local flag = task and task.coreData.agent
      if flag and flag.SNOID == id and car then
        if flag.onFloor then flag:setOwner(car,0) end
        return
      end
      return previousRequest(id,car,...)
    end
    packageManager.sendFlagDropRequest = function(id,...)
      local task = inst.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
      local flag = task and task.coreData.agent
      if flag and flag.SNOID == id then
        local mine = localPlayer.currentVehicle
        if flag.owner == mine and (localPlayer.inZap or (mine and mine.gameVehicle and mine.gameVehicle.damage >= 1)) then
          flag:packageDropped(sp.target,true)
        end
        return
      end
      return previousDrop(id,...)
    end
  end
  inst.kickStartTaskObjects = function(self)
    for id,obj in pairs(self.taskObjectsByActorID) do if id ~= "Player 1" then obj:initiate() end end
    local player = self.taskObjectsByActorID["Player 1"]
    if player then
      player:initiate()
      if localPlayer.missionSupport:getMainTaskObject() ~= player then localPlayer.missionSupport:setMainTaskObject(player) end
    end
  end
  inst.startInstanceTaskObjects = function(self) self:kickStartTaskObjects() end
  inst.networkVars.phase,inst.syncedPhase = WaitingForPlayersStateIndex,WaitingForPlayersStateIndex
  inst:startInstance()
  local ai = engine.impl.ActiveLifeAI
  ai.createActiveLife(vehicle.gameVehicle)
  if sp.route then
    local routeName
    for n,r in pairs(routes or {}) do if r.checkpoints == sp.route then routeName = n; break end end
    ai.setBehaviour(vehicle.gameVehicle,"FollowRoute",routeName)
    ai.setRoutePoints(vehicle.gameVehicle,sp.route)
    ai.setRouteLoop(vehicle.gameVehicle,true)
    local task = inst.taskObjectsByActorID["Player 2"]
    if task then checkpointTracker.addTracker(task,vehicle.gameVehicle) end
  end
  local package = inst.taskObjectsByActorID[OBJ_TEAM_ONE_STRING_TABLE[1]]
  if package and name ~= "MP tug of war" then
    local send = package.sendMessage
    package.sendMessage = function(self, index, ...)
      if index == 1 then return end
      return send(self,index,...)
    end
  end
  session = {instance=inst,name=name,spawn=sp,vehicle=vehicle,bot=bot,started=world.time,next=0,a=0,b=0,red=0,blue=0}
  return inst
end
