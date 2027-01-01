-- The signs that the scripts put into the city with Marker:create, handed over as they are at the moment. Drawing and fading: markers.rs
local I = engine.impl
local lengths = {}
-- How long the coming and going of one kind takes, from now on
I.Marker.setAnimationLength = function(name, seconds) lengths[name] = seconds end
local create = I.Marker.create
I.Marker.create = function(self, p)
  local m = create(self, p)
  rawset(m, "lengths", { p.introType and lengths[p.introType] or -1, p.outroType and lengths[p.outroType] or -1, p.animationType and lengths[p.animationType] or -1 })
  return m
end
local function three(v) return v and { v.x, v.y, v.z } or { 0, 0, 0 } end
local function field(m, name) return rawget(m, name) end
function mission_markers()
  local out = {}
  for m in pairs(world.markers) do
    local car = field(m, "gameVehicle")
    local at = type(car) == "userdata" and car.position or field(m, "position")
    if at and m.type then
      local c, s = field(m, "colour"), field(m, "scale")
      out[#out + 1] = { m.uid, m.type, field(m, "gadgetID") or -1, three(at), three(field(m, "offset")), c and { c.x, c.y, c.z, c.w } or { 255, 255, 255, 255 },
        type(s) == "number" and { s, s, s } or s and three(s) or { 1, 1, 1 }, field(m, "heading") or 0, field(m, "facing") and true or false, field(m, "visible") ~= false,
        { field(m, "fadedistance") or 0, field(m, "minalpha") or 0, field(m, "maxalpha") or 255 }, { field(m, "introType") or "", field(m, "outroType") or "", field(m, "animationType") or "" }, m.lengths,
        { field(m, "number") or 0, field(m, "numberof") or 0, field(m, "spacing") or 1, field(m, "angle") or 0 }, field(m, "radius") or 0 }
    end
  end
  return out
end

---------------------------------------------------------------- a course: the gates of one of the game's routes, one after another
-- Not a mission: no start, no time, no rivals and no result. The route, the store of the checkpoints and the style of the gate are the game's; that the next one comes when the car goes through is ours,
-- because the engine's RaceManager, which tells the scripts of it, is not built. So are the few fields of a mission that the style reads, here in `task`
local course
local GROUP, INSTANCE = 1, "ReDSF course"
local function show()
  local all = checkpointSystem.getNoneSyncronisedCheckpoints(INSTANCE, GROUP)
  local target = all and all[course.task.networkVars.checkpoints]
  course.target = target
  if target then course.drawn = feedbackSystem.newTarget(target, "Checkpoint Gate", {}, course.task) end
end
function mission_course(package, name)
  mission_course_stop()
  ScriptLoader.ri_openScriptPackage("media\\" .. package .. ".fchunk")
  open_script("RouteData\\" .. name .. ".lua")
  ScriptLoader.ri_closeScriptPackage()
  local route = routes[name] and routes[name].checkpoints
  if not route or #route == 0 then error("the game has no route " .. tostring(name)) end
  createManualCheckpoints({ instanceID = INSTANCE }, route, GROUP)
  course = { task = { taskObject = { player = localPlayer }, instance = { instanceID = INSTANCE }, networkVars = { laps = 0, checkpoints = 1 }, coreData = { totalLaps = 0 } }, name = name, support = localPlayer.missionSupport.getMainTaskObject }
  localPlayer.missionSupport.getMainTaskObject = function() return { coreData = { actor = { routeName = name } } } end
  show()
  local out = {}
  for i, c in ipairs(route) do out[i] = { c.position.x, c.position.y, c.position.z, c.heading or 0 } end
  return out
end
function mission_course_stop()
  if not course then return end
  if course.target then feedbackSystem.clearTarget(course.drawn) end
  checkpointSystem.clearNoneSyncronisedCheckpointsByGroupID(INSTANCE, GROUP)
  localPlayer.missionSupport.getMainTaskObject = course.support
  course = nil
end
-- The car went from a to b. Returns how many gates are behind it. Through: over the line of the gate, not farther to the side than half of the widest one's road, in either direction
function mission_course_drive(ax, az, bx, bz)
  if not course then return 0 end
  local t = course.target
  if t then
    local h = t.toolData.heading or 0
    local s, c = math.sin(h), math.cos(h)
    local a, b = (ax - t.position.x) * s + (az - t.position.z) * c, (bx - t.position.x) * s + (bz - t.position.z) * c
    local road = t.toolData.displayWidth or Atlas.AverageRoadWidth((Atlas.ClosestRoadIndexAndDistanceAlong(t.position)))
    local aside = math.abs((bx - t.position.x) * c - (bz - t.position.z) * s)
    if (a < 0) ~= (b < 0) and aside <= math.max(road, 18) / 2 then
      feedbackSystem.clearTarget(course.drawn)
      course.task.networkVars.checkpoints = course.task.networkVars.checkpoints + 1
      show()
    end
  end
  return course.task.networkVars.checkpoints - 1
end
