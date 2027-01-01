-- Dares: the game's own goals decide, this only starts one and tells how it stands.
-- The results are what the scripts themselves report with GameplayTracking.OnObjectiveStop.
local I = engine.impl

-- Conditions that have everything they ask the engine for. A dare with any other is refused, with the names of what is missing
local built = {
  ["Player in zap"] = {}, ["Player has currentVehicle"] = {}, ["Dare started driving"] = {}, ["Player above speed"] = { value = true },
  ["Player hasn't had collision above x force (TEMP)"] = { force = true, typeOfHit = true },
  ["Player driven X metres"] = { value = true, timer = true },
  ["Stay above x mph for y seconds"] = { value = true, speed = true, displayed = true, targetDisplaySpeed = true },
  ["Dare above speed feedback"] = { value = true, targetDisplaySpeed = true },
  ["Dare distance travelled in air"] = { value = true }, ["Dare distance jumped in time"] = { value = true, timer = true },
  ["Dare distance travelled in drift"] = { value = true },
}
built["Player in zap"].value = true
local function lacks(dare)
  local out = {}
  for _, chain in ipairs(dare.goals) do
    for _, g in ipairs(chain) do
      local known = built[g.goal]
      if not known then out[#out + 1] = g.goal
      else
        for name in pairs(g.params or {}) do
          if not known[name] then out[#out + 1] = g.goal .. " with " .. name end
        end
      end
    end
  end
  return out
end
-- {number, chapter, kind, objective, its numbers, place, heading, what is missing}
function mission_dares()
  local out = {}
  for id, d in pairs(daresByUID) do
    if type(d.goals) == "table" and d.position then
      out[#out + 1] = { id, d.chapter or 0, tostring(d.type), tostring(d.objective), { dareSystem.unpackParams(d.params) }, { d.position.x, d.position.y, d.position.z }, d.heading or 0, lacks(d), willpowerRewards.dares[d.chapter] or 0 }
    end
  end
  return out
end

local results = {}
I.GameplayTracking = I.GameplayTracking or {}
I.GameplayTracking.OnObjectiveStop = function(id, kind, result)
  if type(id) ~= "number" then return end
  -- A lost dare that begins again by itself is first given up, then lost: one result, not two
  local last = results[#results]
  if result == "FAILURE" and last and last[1] == id and last[2] == "ABANDONED" then last[2] = result return end
  results[#results + 1] = { id, tostring(result) }
end
-- Once for each dare, as the scripts pay it; kept only as long as they run
local paid = {}
local function dare_reward(id)
  if paid[id] then return 0 end
  paid[id] = true
  local d = daresByUID[id]
  return d and willpowerRewards.dares[d.chapter] or 0
end
-- {number, COMPLETE | FAILURE | ABANDONED, what it pays}, since the last call
function mission_results()
  local out = results
  results = {}
  for _, r in ipairs(out) do r[3] = r[2] == "COMPLETE" and dare_reward(r[1]) or 0 end
  return out
end

-- What the scripts put in the three places of the panel: 1 the task, 2 the bar, 3 the clock
local panel = {}
local function listen()
  if listening then return end
  listening = true
  local f = feedbackSystem
  local text, bar, clock, remove = f.updateScrollingText, f.updateProgressBar, f.stepTimer, f.removeSlot
  f.updateScrollingText = function(p) panel.text, panel.numbers = p.text, p.delimits; return text(p) end
  f.updateProgressBar = function(p) panel.bar = p.value; return bar(p) end
  f.stepTimer = function(p)
    if p.startTime and (not panel.from or p.reset) then panel.from, panel.long = world.time, p.startTime end
    return clock(p)
  end
  f.removeSlot = function(slot)
    if slot == 1 then panel.text, panel.numbers = nil, nil elseif slot == 2 then panel.bar = nil elseif slot == 3 then panel.from = nil end
    return remove(slot)
  end
end

function mission_dare_start(id)
  local dare = daresByUID[id]
  if not dare then error("no dare " .. tostring(id)) end
  local without = lacks(dare)
  if #without > 0 then error("dare " .. id .. " is not built: " .. table.concat(without, ", ")) end
  mission_clear()
  mission_dare_stop()
  listen()
  panel, results = {}, {}
  dareSystem.createDare(dare)
  if not dareSystem.isDareActive() then error("dare " .. id .. " did not start") end
end
function mission_dare_stop() if dareSystem.activeDare then dareSystem.abortActiveDare(false) end end
-- {number, does it count now, task, its numbers, percent, seconds left}; nothing without a dare
function mission_dare()
  local d = dareSystem.activeDare
  if not d then return nil end
  return { d.uid, dareSystem.isDareActive() or false, panel.text or "", panel.numbers or {}, panel.bar or 0, panel.from and math.max(0, panel.long - (world.time - panel.from)) or -1 }
end
