-- Single local driver. The game builds the race in cardfunctions.lua and
-- consumes checkpointCallback in goals.lua. A race owns its entrant until
-- RemoveRace. Never match cars by model, or a stale handle by its number.
local manager = engine.impl.RaceManager
local races, serial = {}, 0
local function get(id)
  return assert(races[id], "RaceManager: expired race " .. tostring(id))
end
local function entrant(id, car)
  local r = get(id)
  assert(car and car.isValid and car == r.car, "RaceManager: wrong or expired racer")
  return r
end
function manager.CreateRace() -- Driver.exe 0x676720
  serial = serial + 1
  races[serial] = { next = 1 }
  return serial
end
function manager.AddRoute(id, roads) -- 0x6767F0
  assert(roads and #roads > 0, "RaceManager.AddRoute: empty road list")
  get(id).roads = roads
end
function manager.AddCheckpoints(id, gates) -- 0x676A00
  assert(gates and #gates > 0, "RaceManager.AddCheckpoints: empty course")
  get(id).gates = gates
end
function manager.AddRacer(id, car) -- 0x676E80
  local r = get(id)
  assert(not r.car, "not built in ReDSF: RaceManager.AddRacer with opponents")
  assert(car and car.isValid and car == mission_car(), "RaceManager: no local car")
  r.car = car
end
function manager.RacerCrossedFinishLine(id, car) -- 0x6776D0
  local r = entrant(id, car)
  assert(r.next == #r.gates + 1 and not r.finished, "RaceManager: premature or repeated finish")
  r.finished = true
end
function manager.RemoveRace(id) -- 0x676770
  get(id)
  races[id] = nil
end
-- Prompt requests (0x677570, 0x677620). No disqualification in these
-- activities. Report the two missing displays like the other HUD requests.
function manager.EnableWrongWay(id, on)
  get(id).wrong = on
  if on then missing["RaceManager.WrongWayPrompt"] = 1 end
end
function manager.EnableOffRoute(id, on)
  get(id).off = on
  if on then missing["RaceManager.OffRoutePrompt"] = 1 end
end

-- Approximation pending a live comparison. Intersect the actual swept
-- segment with the gate, including elevation, not the end of the step.
local function crossed(g, a, b)
  local p, h = g.position, g.heading
  local s, c = math.sin(h), math.cos(h)
  local da = (a.x-p.x)*s + (a.z-p.z)*c
  local db = (b.x-p.x)*s + (b.z-p.z)*c
  if (da < 0) == (db < 0) then return false end
  local q = a + (b-a) * (da / (da-db))
  local width = g.displayWidth or Atlas.AverageRoadWidth((Atlas.ClosestRoadIndexAndDistanceAlong(p)))
  return math.abs(q.y-p.y) < 4 and math.abs((q.x-p.x)*c - (q.z-p.z)*s) <= math.max(width, 18)/2
end
function race_drive(id, car, driving)
  local r = entrant(id, car)
  local a, b = r.was, car.position
  r.was = vec.vector(b.x, b.y, b.z, 1)
  if not a or not driving then return end
  assert((b-a):length() < 20, "RaceManager: racer teleported")
  if r.gates[r.next] and crossed(r.gates[r.next], a, b) then
    raceManager.checkpointCallback(car, r.next)
    r.next = r.next + 1
  end
end
function race_progress(id)
  local r = get(id)
  return r.next - 1, #r.gates
end
