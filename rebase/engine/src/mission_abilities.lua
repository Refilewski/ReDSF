-- Bridge the game's ability queries to the physical boost and ram simulation.
local boostOn, ramStage, ramCharge, points = false, 0, 0, 100
local installed, ramCallback = false, nil

local function install()
  if installed or not abilities or not localPlayer then return end
  installed = true
  local originalActive = AbilityController.isAbilityActive
  AbilityController.isAbilityActive = function(name, ...)
    if name == "nitro" then return boostOn end
    if name == "ram" then return ramStage == 1 or ramStage == 2 end
    return originalActive(name, ...)
  end
  -- The native controller normally reports these states to the Lua scripts.
  abilities.ram.getState = function() return ramStage == 3 and 0 or ramStage end
  local register, unregister = abilities.ram.registerCallback, abilities.ram.unregisterCallback
  abilities.ram.registerCallback = function(f) ramCallback = f; return register(f) end
  abilities.ram.unregisterCallback = function() ramCallback = nil; return unregister() end
end

function native_mission_prepare_abilities(name)
  install()
  if not abilities or not localPlayer then return end
  abilities.setEnabled(true)
  local function enable(ability)
    if (ability == "nitro" or ability == "ram") and not abilities[ability].getLevel() then
      abilities[ability].setLevel(true)
    end
  end
  local mission, potID, kind
  if name then mission, potID, kind = progressionSystem.findMissionInProgression(name) end
  if mission and type(potID) == "number" then
    -- Restore abilities earned before this story card. The tutorial grants
    -- the ability it teaches without writing ownership to the saved profile.
    for id, pot in pairs(challengeProgressionTable or {}) do
      if type(id) == "number" and id <= potID then
        for _, entry in ipairs(pot.missions or {}) do
          if id == potID and kind == "missions" and entry.ID == name then break end
          if id == potID and kind == "tutorials" and mission.ability then
            enable(entry.unlocksAbility)
            if entry.unlocksAbility == mission.ability then break end
          elseif id < potID or kind == "missions" or kind == "storyMission" or kind == "tannerMission" then
            enable(entry.unlocksAbility)
          end
        end
      end
    end
    enable(mission.ability)
  else
    -- Standalone activities and dares can be selected without a story save.
    enable("nitro")
    enable("ram")
  end
end

function native_mission_ability_allowed()
  if not localPlayer or not localPlayer.currentVehicle or localPlayer.inZap then
    return false, false
  end
  return not not localPlayer:getAbilityAvailable("nitro"), not not localPlayer:getAbilityAvailable("ram")
end

function native_mission_abilities(boost, stage, charge, availablePoints)
  install()
  boostOn, ramStage, ramCharge, points = not not boost, stage, charge, availablePoints
end

-- Dispatch the original ram goal's registered collision callback only for a
-- physical hit during the throw. Other collision listeners still receive it.
local collision = native_mission_collision
function native_mission_collision(id, scriptID, model, force, side)
  collision(id, scriptID, model, force, side)
  if ramStage == 2 and ramCallback then
    local other = scriptID > 0 and world.vehicles[scriptID] or nil
    ramCallback(other or {model_id=model, damage=0}, localPlayer.localID, 2)
  end
end
