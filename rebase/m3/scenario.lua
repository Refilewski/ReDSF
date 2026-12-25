-- Uruchamia grę jednoosobową od nowego zapisu i pierwszą misję.
-- Argumenty: sekundy symulacji, zachowanie zastępczego gracza (jedzie | stoi | zle).
local seconds = tonumber(arg[1]) or 90
local mode = arg[2] or "jedzie"
if mode == "stoi" then world.player_speed = 0 end
if mode == "zle" then -- jedzie w przeciwną stronę niż cel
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
    world.say("== MISJA:", name, "(pula postepu " .. tostring(pot) .. ")")
    if started == 2 then break end -- cel osiągnięty: gra sama przeszła do następnej misji
  end
  if next(failed) then break end
end
local gv = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
print("--- wynik ---")
print("czas symulacji:", world.time, "auto gracza:", gv and tostring(gv.position))
print("pula postepu:", progressionSystem.currentProgression, "zapisana:", profile.Progression)
print(started == 2 and "MISJA 1 UKONCZONA, gra uruchomila nastepna" or "MISJA 1 NIEUKONCZONA")
