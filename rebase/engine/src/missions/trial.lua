-- A private session for a single-car event. The installed cards build the
-- tasks. The game's goalSystem evaluates them, including the renewable timer.
-- Deliver callbacks after its traversal so changing groups never skips a goal.
local data, run
-- Session markers from free drive must never become part of this event.
local markers = mission_markers
function mission_markers()
  local out = {}
  for _, m in ipairs(markers()) do
    if run and run.foreground and run.foreground[m[1]] then out[#out+1] = m end
  end
  return out
end
local function read(path)
  local f, why = loadfile(path .. ".lua")
  if not f then error(why) end
  f()
end
function trial_read(n, smash)
  local kind = smash and "Smash" or "Checkpoints"
  assert(n >= 1 and n <= (smash and 4 or 9) and n == math.floor(n), "not built in ReDSF: " .. kind .. " activity " .. tostring(n))
  local info = activitiesLookupTable.stunt[kind][n]
  ScriptLoader.ri_openScriptPackage("media/Scripts" .. info.settings.chunkFile .. ".fchunk")
  if smash then
    read("logic/smashactivitylogic")
    read("hud/smashactivityhud")
    read("startpositions/smashactivity" .. n .. "start")
    if n ~= 2 then read("startpositions/smashactivity" .. n .. "spawn") end
    read("routedata/smashactivity" .. n .. "route")
    read("props/smashactivity" .. n .. "props")
    read("smash_activity_" .. n)
  else
    read("logic/checkpointactivitylogic")
    read("hud/checkpointactivityhud")
    read("startpositions/checkpoint" .. n .. "activitystart")
    read("startpositions/checkpoint" .. n .. "activityspawn")
    read("routedata/checkpointactivity" .. n .. "route")
    if n == 9 then read("props/checkpointactivity9props") end
    read("checkpoint_activity_" .. n)
  end
  ScriptLoader.ri_closeScriptPackage()
  local challenge, funcs = cardSystem.createMission(info.ID)
  local actor = challenge.actorPool[1]
  assert(#challenge.actorPool == 1 and actor.modelID == -1 and actor.spawn.position,
         "not built in ReDSF: activity spawn")
  assert((not challenge.props or n == 9 or smash) and not challenge.goalValues["Total laps"], "not built in ReDSF: activity props or laps")
  data = { challenge = challenge, funcs = funcs, actor = actor, smash = smash }
  if smash or n==9 then assert(challenge.props, "missing card props") end
  local p = actor.spawn.position
  return { p.x, p.y, p.z, actor.spawn.heading, actor.damageMultiplier, challenge.title, challenge.description }
end
function trial_objects()
  if data.challenge.props then return runtime_read(data.challenge.props) end
  return {}
end
function trial_route()
  local list = {}
  for i, g in ipairs(routes[data.actor.routeName].checkpoints) do
    list[i] = { g.position.x, g.position.y, g.position.z, g.heading }
  end
  return list
end
function trial_roads()
  local list = {}
  for i, road in ipairs(routes[data.actor.routeName].roads) do list[i] = { road.road, road.direction } end
  return list
end

local function clearGroup()
  if run.marker then feedbackSystem.clearTarget(run.marker); run.marker = nil end
  for _, t in ipairs(run.tasks) do
    goalSystem.taskSupport.unregisterTask(t)
    if t.cleanup then t.cleanup() end
    if t.panel.close then t.panel.close() end
  end
  run.tasks = {}
end
local function show(t)
  if not t.targetManagersParams or data.smash then return end
  if run.marker then feedbackSystem.clearTarget(run.marker); run.marker = nil end
  if t.dynamicTargets[1] then
    local old = {}
    for _, m in ipairs(markers()) do old[m[1]] = true end
    local style, settings = next(t.targetManagersParams[1].settings.styles)
    assert(style == "Checkpoint Gate" or style == "Hotspot", "not built in ReDSF: target " .. style)
    run.marker = feedbackSystem.newTarget(t.dynamicTargets[1], style, settings, t)
    run.foreground = {}
    for _, m in ipairs(markers()) do if not old[m[1]] then run.foreground[m[1]] = true end end
  end
end
local function group(n)
  local o = run.object
  clearGroup()
  for i, spec in ipairs(data.actor.taskList[n]) do
    assert(spec.task == "No AI" or spec.task == "Linear Checkpoints" or (data.smash and spec.task == "Follow Route"), "not built in ReDSF: task " .. spec.task)
    taskSystem.buildTask(o, n, i, i)
    local t = o.taskList[n][i]
    run.tasks[i] = t
    t.panel = {}
    if spec.HUD then
      local h = spec.HUD[1]
      local tick, point, finish, close = feedbackSystem.HUDBuilders[h.style].mission(t, h.settings)
      t.panel = { tick = tick, point = point, finish = finish, close = close }
    end
    if t.dynamicTargets then show(t) end
  end
end
local goal = taskSystem.goalCompleteGoalSystemCallback
local done = taskSystem.taskCompleteGoalSystemCallback
local function queue(t, key, target, args)
  run.events[#run.events+1] = { t, key, target, args }
end
taskSystem.goalCompleteGoalSystemCallback = function(t, key, target, args)
  if run and t.instance == run.instance then queue(t, key, target, args)
  else return goal(t, key, target, args) end
end
taskSystem.taskCompleteGoalSystemCallback = function(t, key)
  if run and t.instance == run.instance then queue(t, key)
  else return done(t, key) end
end
local function deliver(e)
  local t, key, target = unpack(e)
  if t.complete or t.taskObject ~= run.object or t.majorOrder ~= run.group then return end
  if target then
    goal(t, key, target, e[4])
    if t.panel.point then t.panel.point(key) end
    if t.dynamicTargets then show(t) end
  else
    local why = taskSystem.getTaskBaseParameters(t).taskConditions[key]
    t.complete, t.success, t.condition = true, not why.failCondition, key
    if t.panel.finish then t.panel.finish(t.success, key) end
    data.funcs.taskComplete(run.object, t)
    if run.result then return end
    goalSystem.taskSupport.unregisterTask(t)
    if not t.groupProgression.priorityMinorOrder then
      for _, other in ipairs(run.tasks) do
        if other.groupProgression.importantMinorOrder and not other.complete then return end
      end
    end
    run.group = run.group + 1
    assert(data.actor.taskList[run.group], "last task did not report an outcome")
    group(run.group)
  end
end

-- These four interfaces belong to the private session. The Rust host
-- holds the player's controls during countdown and owns the final screen.
local function connect()
  engine.impl.PauseMenu.allow = function(on) run.pause = on end -- 0x6389B0
  localPlayer.missionSupport.getMainTaskObject = function() return run and run.object end
  localPlayer.enterCutsceneMode = function(_, params)
    assert(not params, "not built in ReDSF: activity cutscene parameters")
    run.locked = true
  end
  localPlayer.exitCutsceneMode = function() run.locked = false end
  feedbackSystem.updateWillpowerBar = function(bar) run.points = bar.numericValue end
  localPlayer.challenge.endScreen = function(object, params)
    assert(object == run.object and not run.result, "unexpected result")
    run.reason = params.rating == "PASS" and params.successReason or params.failReason
    params.callback()
    assert(run.result, "activity callback did not report an outcome")
  end
  progressionSystem.challengeComplete = function(instance)
    assert(instance == run.instance and instance.accumulatedWillpower, "missing mission result")
    run.result = "won"
  end
  progressionSystem.challengeFailed = function(instance)
    assert(instance == run.instance, "unexpected failure")
    run.result = "lost"
  end
end
function trial_start()
  assert(not run, "activity already running")
  local a, f = data.actor, data.funcs
  local instance = { instanceID = "ReDSF trial", challenge = data.challenge, networkVars = { startTime = g_NetworkTime },
    taskObjectsByActorID = {}, getDynamicTargets = {} }
  local core = { actor = a, agent = localPlayer.currentVehicle, instance = instance, isLocal = true, taskObjectID = instance.instanceID }
  core.__index = core
  local object = { coreData = core, player = localPlayer, playerTask = true, namedTasks = {}, taskList = {} }
  instance.taskObjectsByActorID[a.ID] = object
  instance.getDynamicTargets[a.team] = function(_, ...) return f.targetList[a.team](object, ...) end
  run = { object = object, instance = instance, tasks = {}, events = {}, car = mission_car(), group = 1 }
  connect()
  a.taskList = f.taskList[a.team](instance.challenge.goalValues)
  local before = {}
  if data.smash then
    for _, m in ipairs(markers()) do before[m[1]] = true end
  end
  f.initiate(instance)
  if data.smash then
    run.foreground = {}
    for _, m in ipairs(markers()) do if not before[m[1]] then run.foreground[m[1]] = true end end
  end
  group(1)
end
function trial_stop()
  if run then
    removeUserUpdateFunction("Countdown timer")
    clearGroup()
    local finish = cardSystem.missionEndCallback[data.challenge.missionType]
    if finish then finish(run.instance) end
    if data.challenge.props then runtime_stop(data.challenge.props) end
    if data.smash and run.instance.raceId then RaceManager.RemoveRace(run.instance.raceId) end
    if data.smash then
      checkpointSystem.clearNoneSyncronisedCheckpoint()
    else
      checkpointSystem.clearNoneSyncronisedCheckpointsByGroupID(run.instance.instanceID, data.actor.checkpointGroup)
    end
    run = nil
  end
end
function trial_step(...)
  assert(run and not run.result and run.car == mission_car(), "trial has no active racer")
  local i = run.instance
  mission_pose(...)
  if not data.smash then race_drive(i.raceId, run.car, not run.locked) end
  mission_step(...)
  for _, t in ipairs(run.tasks) do if t.panel.tick then t.panel.tick() end end
  for _, e in ipairs(run.events) do
    deliver(e)
    if run.result then break end
  end
  run.events = {}
  local passed, total
  if data.smash then
    passed, total = propSystem.getAccumulativeNumberSmashed(), #missionProps[data.challenge.props]
  else
    passed, total = race_progress(i.raceId)
  end
  local elapsed = g_NetworkTime - i.networkVars.startTime
  local delay = data.actor.taskList[1][1].taskConditions[1][1].params.value
  return { run.result or (run.locked and "wait" or "go"), passed, total, run.points or 0,
    (run.locked and delay or delay + i.timeLimit) - elapsed, i.accumulatedWillpower or 0, run.reason or "", run.pause ~= false }
end
