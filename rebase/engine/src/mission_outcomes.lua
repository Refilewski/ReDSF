-- Replace the unavailable end-screen presentation while preserving the
-- original task callbacks and progression updates.
local installed = false
local notice, pending, due

local function queue(message, nextMission)
  notice = message
  pending = nextMission
  due = world.time + 3
end

function native_outcomes_install()
  if installed then return end
  installed = true
  local complete, fail = progressionSystem.challengeComplete, progressionSystem.challengeFailed
  -- The game normally opens a loading screen and cutscene here. The host
  -- continues simulation directly after the original result has been recorded.
  missionEndLoading.handleMissionEndLoading = function(...) end
  progressionSystem.challengeComplete = function(instance, ...)
    local name = instance.challenge.name
    local mission = progressionSystem.findMissionInProgression(name)
    local nextMission = mission and mission.forceStartNextMission
    local oldPot = progressionSystem.currentProgression
    if mission then
      progressionSystem.saveOnMissionComplete(instance)
      if native_mission_checkpoint_success then native_mission_checkpoint_success(name) end
      complete(instance, ...)
    else
      instance:delete()
    end
    if not nextMission and progressionSystem.currentProgression ~= oldPot then
      local pot = challengeProgressionTable[progressionSystem.currentProgression]
      local first = pot and pot.storyMission and pot.storyMission[1]
      if first and first.forceStart then nextMission = first.ID end
    end
    queue("Mission complete", type(nextMission) == "string" and nextMission or nil)
  end
  progressionSystem.challengeFailed = function(instance, ...)
    local name = instance.challenge.name
    if progressionSystem.findMissionInProgression(name) then
      fail(instance, ...)
    else
      instance:delete()
    end
    queue("Mission failed - retrying", name)
  end
  localPlayer.challenge.endScreen = function(taskObject, params)
    if not params then return end
    local callback = params.callback
    if callback then world.after(1, callback) end
  end
end

function native_outcomes_tick()
  if due and world.time >= due then
    local name = pending
    pending, due = nil, nil
    if name then
      native_mission_select(name)
    else
      for _, instance in pairs(challengeSystem.instances or {}) do instance:delete() end
    end
    return true
  end
end

function native_outcomes_notice()
  local result = notice
  notice = nil
  return result
end

function native_outcomes_publish(message)
  notice = message
end
