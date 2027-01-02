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
local discs = {}
I.TerrainMarker = I.TerrainMarker or {}
I.TerrainMarker.Update = function(uid, at, c, wide) discs[uid] = { at.x, at.y, at.z, c.x, c.y, c.z, c.w, wide } end
I.TerrainMarker.Delete = function(uid) discs[uid] = nil end
-- The dark discs on the road: where, colour, how wide
function mission_discs() local out = {} for _, d in pairs(discs) do out[#out + 1] = d end return out end
-- The cars a task asks for, and the trailers to drive under: the map of the game marks them itself (Driver.exe 0x75F9C0, 0x75CEE0), the scripts only say which
local marked, arrows, look = { models = {}, without = {} }, { without = {} }, { gadget = 174, scale = 1, up = 1, colour = { 1, 0.8, 0, 1 } }
local function ours(car) if car == nil or car == false then return nil end return car == mission_car() and 0 or -(car.uid or 0) end
local function without(list, car) local id = ours(car) if id then list[id] = true end end
local map = I.minimap
map.SetHighlightedVehicles = function(on) marked.on = on and true or false end
map.GetHighlightedVehicles = function() return marked.on or false end
map.AddHighlightedVehicleModelUIDs = function(list) for _, v in pairs(list) do marked.models[v.VehicleModelUID] = true end end
map.SetHighlightedVehicleModelUID = function(model) marked.models = { [model] = true } end
map.RemoveAllHighlightedVehicleModelUIDs = function() marked.models = {} end
map.AddVehicleToExcludeFromHighlights = function(car) without(marked.without, car) end
map.RemoveAllExcludedFromHighlights = function() marked.without = {} end
map.SetHighlightedVehicleGadgetID = function(id) look.gadget = id end
map.SetHighlightedVehicleMarkerIconScale = function(k) look.scale = k end
map.SetHighlightedVehicleMarkerIconYOffset = function(y) look.up = y end
map.SetHighlightedVehicleColour = function(c) look.colour = { c.red, c.green, c.blue, c.alpha } end
-- Without a model: off. The game keeps four arrows
map.UnderTrailerArrowsSetModelRadius = function(model, radius, list)
  arrows = { model = model, radius = radius, without = {}, list = {} }
  for i, a in ipairs(list or {}) do
    local m, s, c = a.matrixOffset, a.scale, a.colour
    local flat = {} for k = 0, 3 do for j = 0, 2 do flat[#flat + 1] = m[k][j] end end
    if i <= 4 then arrows.list[i] = { a.gadgetID, { s.x, s.y, s.z }, { c.x / 255, c.y / 255, c.z / 255, c.w / 255 }, flat } end
  end
end
map.UnderTrailerArrowsExcludeGameVehicle = function(car) without(arrows.without, car) end
local function keys(t) local out = {} for k in pairs(t) do out[#out + 1] = k end return out end
-- {models, cars left out, gadget, scale, how far over the roof, colour}, {model, radius, cars left out, arrows}; nil for what is off
function mission_marked()
  local cars = marked.on and next(marked.models) and { keys(marked.models), keys(marked.without), look.gadget, look.scale, look.up, look.colour } or false
  return { cars, arrows.model and { arrows.model, arrows.radius, keys(arrows.without), arrows.list } or false }
end
function mission_markers()
  local out = {}
  for m in pairs(world.markers) do
    local car = field(m, "gameVehicle")
    local at = type(car) == "userdata" and car.position or field(m, "position")
    if at and m.type then
      local drives = type(car) == "userdata"
      -- a sign on a car stands over its roof, and on the map it points where the car does
      local over = field(m, "offset") or m.type == "Target" and drives and vec.vector(0, car.height or 1.5, 0, 0)
      local c, s = field(m, "colour"), field(m, "scale")
      out[#out + 1] = { m.uid, m.type, field(m, "gadgetID") or -1, three(at), three(over), c and { c.x, c.y, c.z, c.w } or { 255, 255, 255, 255 },
        type(s) == "number" and { s, s, s } or s and three(s) or { 1, 1, 1 }, field(m, "heading") or drives and m.type == "Minimap" and car.heading or 0, field(m, "facing") and true or false, field(m, "visible") ~= false,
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
  if target then course.drawn = feedbackSystem.newTarget(target, course.style, course.style == "Checkpoint Gate" and {} or nil, course.task) end
end
function mission_course(package, name, style, file)
  mission_course_stop()
  ScriptLoader.ri_openScriptPackage("media\\" .. package .. ".fchunk")
  open_script("RouteData\\" .. (file or name) .. ".lua")
  ScriptLoader.ri_closeScriptPackage()
  local route = routes[name] and routes[name].checkpoints
  if not route or #route == 0 then error("the game has no route " .. tostring(name)) end
  createManualCheckpoints({ instanceID = INSTANCE }, route, GROUP)
  course = { task = { taskObject = { player = localPlayer }, instance = { instanceID = INSTANCE }, networkVars = { laps = 0, checkpoints = 1 }, coreData = { totalLaps = 0 } }, name = name, style = style, support = localPlayer.missionSupport.getMainTaskObject }
  localPlayer.missionSupport.getMainTaskObject = function() return { coreData = { actor = { routeName = name } } } end
  show()
  local out = {}
  for i, c in ipairs(route) do out[i] = { c.position.x, c.position.y, c.position.z, c.heading or 0 } end
  return out
end
-- The start that belongs to a route of split screen and the online modes, from the file that is open
function mission_course_start(name)
  local c = routes[name] and routes[name].checkpoints and routes[name].checkpoints[1]
  if not c then error("the game has no start " .. tostring(name)) end
  return { c.position.x, c.position.y, c.position.z, c.heading or 0 }
end
-- The places of a route, and the streets it goes over
function mission_course_line(package, file, name)
  ScriptLoader.ri_openScriptPackage("media\\" .. package .. ".fchunk")
  open_script("RouteData\\" .. file .. ".lua")
  ScriptLoader.ri_closeScriptPackage()
  local r = routes[name]
  if not r then error("the game has no route " .. tostring(name)) end
  local places, streets = {}, {}
  for i, c in ipairs(r.checkpoints or {}) do places[i] = { c.position.x, c.position.y, c.position.z, c.heading or 0 } end
  for i, s in ipairs(r.roads or {}) do streets[i] = { s.road, s.direction == "with" } end
  return { places, streets }
end
-- How wide the road is at the gate that is shown, and on to the next gate
function mission_course_next()
  local t = course.target
  local road = t.toolData.displayWidth or Atlas.AverageRoadWidth((Atlas.ClosestRoadIndexAndDistanceAlong(t.position)))
  feedbackSystem.clearTarget(course.drawn)
  course.task.networkVars.checkpoints = course.task.networkVars.checkpoints + 1
  show()
  return road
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
    -- raceactivitylogic.lua: a column of light counts from 20 m, whichever way the car comes
    local there = course.style == "Hotspot" and GameVehicleResource.withinRadius(vec.vector(bx, t.position.y, bz, 1), t.position, 20)
    if there or course.style ~= "Hotspot" and (a < 0) ~= (b < 0) and aside <= math.max(road, 18) / 2 then
      feedbackSystem.clearTarget(course.drawn)
      course.task.networkVars.checkpoints = course.task.networkVars.checkpoints + 1
      show()
    end
  end
  return course.task.networkVars.checkpoints - 1
end
