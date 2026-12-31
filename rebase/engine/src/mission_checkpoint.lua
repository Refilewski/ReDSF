-- Select a checkpoint from the game's progression pots and saved completion flags.
local function completed(mission)
  local id = cards and cards.ReverseMissionNetworkLookup and cards.ReverseMissionNetworkLookup[mission.ID]
  return id and ProfileSettings.GetMissionCompleted(id) or false
end

local function next_checkpoint()
  local potID = math.floor(tonumber(profile.Progression) or 1)
  local pot = challengeProgressionTable and challengeProgressionTable[potID]
  if not pot or potID >= 22 then return nil end
  local finished, abilities = 0, {}
  for _, mission in ipairs(pot.missions or {}) do
    if completed(mission) then
      finished = finished + 1
      if mission.unlocksAbility then abilities[mission.unlocksAbility] = true end
    end
  end
  -- Tutorials at the beginning of a pot and those unlocked by a mission
  -- precede the next free-roam mission.
  for _, mission in ipairs(pot.tutorials or {}) do
    if not completed(mission) and (potID == 9 or mission.type == "potStart" or abilities[mission.ability]) then
      return mission.ID
    end
  end
  if pot.tannerMission and finished >= 2 then
    for _, mission in ipairs(pot.tannerMission) do
      if not completed(mission) then return mission.ID end
    end
  end
  for _, mission in ipairs(pot.missions or {}) do
    -- A doNotSpawn entry is driven by the associated story script.
    if not completed(mission) and not (mission.doNotSpawn and pot.storyMission) then return mission.ID end
  end
  for _, mission in ipairs(pot.tannerMission or {}) do
    if not completed(mission) then return mission.ID end
  end
  for _, mission in ipairs(pot.storyMission or {}) do
    if not completed(mission) then return mission.ID end
  end
  return nil
end

function native_mission_checkpoint_success(name)
  local mission, _, _, kind = progressionSystem.findMissionInProgression(name)
  if not mission or (kind ~= "mission" and kind ~= "progressionTutorial") then return end
  profile.ReDSFStoryCheckpoint = next_checkpoint() or ""
end

function native_mission_resume()
  native_mission_boot()
  -- Recompute from the original flags so older saves and replayed missions
  -- remain usable even if no checkpoint name has been stored yet.
  local name = next_checkpoint()
  if name then profile.ReDSFStoryCheckpoint = name end
  return name
end
