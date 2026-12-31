-- Damage commands from the original mission scripts.
local pending = 0
local overallScalar = 0.025
local resource = engine.impl.GameVehicleResource

resource.setDisableAllDamage = function(gameVehicle, disabled)
  if gameVehicle then gameVehicle.disableAllDamage = not not disabled end
end

-- This scalar applies to collision damage. Scripted applyDamage amounts are
-- already expressed in normalized vehicle damage units.
resource.setOverallDamageScalar = function(value)
  if type(value) == "number" then overallScalar = value < 0 and 0.025 or value end
end

function native_mission_damage_scalar()
  return overallScalar
end

resource.applyDamage = function(settings)
  if type(settings) ~= "table" then return end
  local gv, amount = settings.gameVehicle, settings.damage
  if not gv or type(amount) ~= "number" or gv.disableAllDamage then return end
  local old = gv.damage or 0
  gv.damage = math.max(0, math.min(1, old + amount))
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  if gv == mine then pending = pending + (gv.damage - old) end
end

-- The host consumes scripted damage once after a simulation step.
function native_mission_damage_state()
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  local delta = pending
  pending = 0
  return mine and not not mine.disableAllDamage or false, delta, overallScalar
end

-- Host damage updates must respect the same per-vehicle protection.
function native_mission_vehicle_damage(id, damage)
  local gv = world.vehicles[id]
  if gv and not gv.disableAllDamage and type(damage) == "number" then
    gv.damage = math.max(0, math.min(1, damage))
  end
end
