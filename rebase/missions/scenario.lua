-- Starts the single player game from a new save, and the first mission.
-- Arguments: seconds of the simulation, what the stand-in player does (drives | stands | wrong).
local seconds = tonumber(arg[1]) or 90
local mode = arg[2] or "drives"
if mode == "stands" then world.player_speed = 0 end
if mode == "wrong" then -- drives away from the target
  local real = world.player_target
  world.player_target = function(gv)
    local t = real()
    return t and vec.vector(2 * gv.position.x - t.x, gv.position.y, 2 * gv.position.z - t.z, 1)
  end
end

open_script("loadfiles.lua")
flagGameReadyForLaunch("", nil, nil)
local mission, started, first_calls
for _ = 1, seconds * 120 do
  world.tick()
  local pot = progressionSystem and progressionSystem.currentProgression
  local _, instance = next(challengeSystem and challengeSystem.instances or {})
  local name = instance and instance.challenge.name
  if name and name ~= mission then
    mission, started = name, (started or 0) + 1
    world.say("== MISSION:", name, "(progress " .. tostring(pot) .. ")")
    if started == 2 and arg[3] ~= "mission2" then break end -- the target was reached: the game went on to the next mission by itself
  end
  if next(failed) then break end
end
local gv = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
print("--- result ---")
print("time in the simulation:", world.time, "the player's car:", gv and tostring(gv.position))
print("progress:", progressionSystem.currentProgression, "saved:", profile.Progression)
print(started == 2 and "MISSION 1 FINISHED, the game started the next one" or "MISSION 1 NOT FINISHED")
