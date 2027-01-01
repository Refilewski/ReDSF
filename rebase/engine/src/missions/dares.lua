-- Dares: the game's own goals decide, this only starts one and tells how it stands.
-- The results are what the scripts themselves report with GameplayTracking.OnObjectiveStop.
local I = engine.impl

-- Conditions that have everything they ask the engine for. A dare with any other is refused, with the names of what is missing
local built = {
  ["Player in zap"] = { objectiveID = true }, ["Player has currentVehicle"] = {}, ["Dare started driving"] = {}, ["Player above speed"] = { value = true },
  ["Player hasn't had collision above x force (TEMP)"] = { force = true, typeOfHit = true },
  ["Player driven X metres"] = { value = true, timer = true, button = true, feedbackDistance = true },
  ["Stay above x mph for y seconds"] = { value = true, speed = true, displayed = true, targetDisplaySpeed = true },
  ["Dare above speed feedback"] = { value = true, targetDisplaySpeed = true, oncoming = true, checkForChangeInZap = true },
  ["Dare distance travelled in air"] = { value = true, inCameraMode = true }, ["Dare distance jumped in time"] = { value = true, timer = true },
  ["willpower collection"] = { value = true, timer = true },
  ["Dare number of props smashed"] = { value = true, timer = true, highlightTargets = true, propData = true, onlyAlleyProps = true, inCameraMode = true },
  ["Dare distance travelled in drift"] = { value = true, requiredModel = true, highlight = true },
  ["Dare highlight vehicle"] = { highlightList = true, inVehicle = true },
  ["Player riding a vehicle"] = { value = true, modelID = true },
  ["Player has jumped off a vehicle"] = { value = true, timer = true, time = true, modelID = true, vehicleID = true, highlight = true, centralFeedback = true },
  ["Player in x vehicle and jumped off y vehicle z times"] = { value = true, timer = true, vehicleID = true, inVehicleID = true, highlight = true, centralFeedback = true },
  ["Dare same vehicle"] = {},
  ["Get x vehicles above y mph"] = { value = true, speed = true, displayed = true, timer = true, targetDisplaySpeed = true },
  ["Dare overtakes in time"] = { value = true, timer = true },
  ["Is player camera"] = { value = true, showTutorial = true },
  ["Player using nitro"] = {}, ["Dare time trigger"] = { value = true },
  ["Is jumping"] = { inverse = true }, ["Button being held"] = { button = true, inverse = true },
  ["Jump x times in y time"] = { value = true, centralFeedback = true, transition = true },
  ["Player has barrel rolled"] = {},
  ["Drive x vehicles under a trailer"] = { value = true, timer = true, vehicleID = true, highlight = true, centralFeedback = true, markerArrows = true },
  ["Is towing"] = { usePlayer = true },
  ["Dare is towing above x speed"] = { value = true, displayed = true, showSpeed = true, targetDisplaySpeed = true },
  ["Player jumped over a vehicle"] = { value = true, timer = true, inCameraMode = true, centralFeedback = true },
  ["Forgiving against traffic flow"] = { value = true },
  ["In cutscene"] = { inverse = true },
  ["Accelerated from startValue to value"] = { startValue = true, value = true, displayed = true, showSpeed = true, noAbilities = true, targetDisplaySpeed = true },
  ["Prompt upgrade"] = { promptType = true, abilityLevel = true, value = true, requiresTransporter = true, carModel = true, vehType = true, targetDisplaySpeed = true, objectiveID = true },
  ["Dare is player in vehicle model"] = { value = true, vehicleID = true, highlight = true, allowZap = true },
  ["Tag x number of y vehicle"] = { value = true, timer = true, vehicleID = true, centralFeedback = true, highlight = true },
}
built["Player in zap"].value = true
local function lacks(dare)
  local out = {}
  for _, chain in ipairs(dare.goals) do
    for _, g in ipairs(chain) do
      local known = built[g.goal]
      if g.goal == "Is player camera" and g.params.value ~= "firstPersonCamera" and g.params.value ~= "ThrillCam" then
        out[#out + 1] = "camera " .. tostring(g.params.value)
      end
      if g.goal == "Dare number of props smashed" and g.params and g.params.highlightTargets and not mission_targets_ready(g.params.propData) then
        out[#out + 1] = "PropSystem.FindStaticProps"
      end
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
-- Where the preview looks from and to, and how wide; without an entry the game looks down from 150 m (showIntroCamera)
local function preview(id, d)
  local c = type(previewCameras) == "table" and previewCameras.Dares and previewCameras.Dares[id]
  if not c then local p = d.position return { p.x, p.y + 150, p.z + 5, p.x, p.y, p.z, 1.3 } end
  return { c.lookFrom.x, c.lookFrom.y, c.lookFrom.z, c.lookAt.x, c.lookAt.y, c.lookAt.z, c.fov }
end
-- {number, chapter, kind, objective, its numbers, place, heading, what is missing, what it pays, which picture it has, what HINT says, the camera of its preview}
function mission_dares()
  local out = {}
  for id, d in pairs(daresByUID) do
    if type(d.goals) == "table" and d.position then
      out[#out + 1] = { id, d.chapter or 0, tostring(d.type), tostring(d.objective), { dareSystem.unpackParams(d.params) }, { d.position.x, d.position.y, d.position.z }, d.heading or 0, lacks(d), willpowerRewards.dares[d.chapter] or 0, tostring(d.iconType), tostring(d.hint), preview(id, d) }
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

-- What the player has: the Thrill Cam, how large the bar of the boost is (0: as at the beginning), the car transporter of his own
function mission_owns(thrill, bar, transporter)
  abilities.thrillCam.setLevel(thrill and 1 or false)
  local settings = abilities.abilityBarUpgrade.settings
  abilities.nitro.getLevel = function() return 1 end
  abilities.abilityBarUpgrade.getLevel = function() return settings[bar - 1] or false end
  ProfileSettings.GetVehicleOwned = function(model) return model == 298 and transporter end
end
-- What the scripts write into the panel in the middle and into HINT (feedbacksystemmenusmaster.lua), by its number
local said = {}
local function overhear()
  local m = feedbackSystem.menusMaster
  if said.to == m then return end
  said.to = m
  local prompt, clear, hint = m.primaryTextPrompt, m.clearPrimaryTextPrompt, m.setHintText
  m.primaryTextPrompt = function(text, ...) said.prompt = text return prompt(text, ...) end
  m.clearPrimaryTextPrompt = function(...) said.prompt = nil return clear(...) end
  m.setHintText = function(list, ...) said.hint = type(list) == "table" and list[1] or nil return hint(list, ...) end
end
function mission_dare_start(id)
  local dare = daresByUID[id]
  if not dare then error("no dare " .. tostring(id)) end
  local without = lacks(dare)
  if #without > 0 then error("dare " .. id .. " is not built: " .. table.concat(without, ", ")) end
  mission_clear()
  mission_dare_stop()
  overhear() said.prompt, said.hint = nil, nil
  -- its clock would take the panel of the new dare away
  if dareSystem.dareCompleteScreenActive then dareSystem.hideDareCompleteScreen() end
  mission_reset_cars()
  listen()
  panel, results, missionCamera = {}, {}, false
  dareSystem.createDare(dare)
  if not dareSystem.isDareActive() then error("dare " .. id .. " did not start") end
  return missionCamera
end
-- A dare that began again by itself leaves promptingDareRetry behind, without a question on the screen
local function asks() return dareSystem.promptingDareRetry and dareSystem.isDareSuspended() or false end
-- While the scripts ask "retry?" the dare is suspended; endDare takes the question away as well
function mission_dare_stop() if dareSystem.promptingDareRetry then dareSystem.endDare() elseif dareSystem.activeDare then dareSystem.abortActiveDare(false) end end
-- The key beside that question: what controllerinterface.lua does with it. false: nothing was asked
function mission_dare_again()
  if not asks() then return false end
  dareSystem.promptingDareRetry, dareSystem.resettingDare = false, true
  feedbackSystem.menusMaster.clearPrimaryTextPrompt()
  dareSystem.reactivateSuspendedDare()
  feedbackSystem.menusMaster.updateFreedriveHintText()
  feedbackSystem.menusMaster.blockHintButton(false)
  removeUserUpdateFunction("endDare")
  return true
end
-- Before the first dare that is ever won a lost one begins again by itself
function mission_has_won() ProfileSettings.SetToolTipShown(toolTipLookupTable["Completed a dare"]) end
-- Is the screen of a won dare shown: the scripts count its five seconds
function mission_dare_screen() return dareSystem.dareCompleteScreenActive or false end
-- {number, does it count now, task, its numbers, percent, seconds left, its whole time, is "retry?" asked, what stands in the middle, what HINT says}; nothing without a dare
function mission_dare()
  local d = dareSystem.activeDare
  if not d then return nil end
  return { d.uid, dareSystem.isDareActive() or false, panel.text or "", panel.numbers or {}, panel.bar or 0, panel.from and math.max(0, panel.long - (world.time - panel.from)) or -1, tonumber(d.timer) or -1, asks(), tostring(said.prompt), tostring(said.hint) }
end
