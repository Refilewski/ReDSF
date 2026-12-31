-- Run the game's dare goals in the same VM as the mission scripts.
local active
local completed
local originalComplete
local progress

-- The original scripts register callbacks on individual game vehicles.
local collisionCallbacks = {}
local otherVehicles = {}
GameVehicleResource.RegisterCollisionCallback = function(settings)
  collisionCallbacks[settings] = true
  return 0
end
GameVehicleResource.UnRegisterCollisionCallback = function(settings)
  collisionCallbacks[settings] = nil
end
function native_mission_collision(id, scriptID, model, force, side)
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  if not mine then return end
  local other = scriptID > 0 and world.vehicles[scriptID] or nil
  if not other then
    other = otherVehicles[id]
    if not other then other = {model_id=model, damage=0}; otherVehicles[id] = other end
  end
  local data = {GameVehicle=mine, CollidedGameVehicle=other, Force=force,
                WhereIWasHit=side, CollidedNormalY=0}
  for settings in pairs(collisionCallbacks) do
    if settings.gameVehicle == mine and force >= (settings.minimumForce or 0)
        and (not settings.typeOfHit or settings.typeOfHit == "Vehicle") then
      protect("vehicle collision", settings.callbackFunction, data)
    end
  end
end

local function world_collision(force)
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  if not mine then return end
  local data = {GameVehicle=mine, Force=force, WhereIWasHit="Front", CollidedNormalY=1}
  for settings in pairs(collisionCallbacks) do
    if settings.gameVehicle == mine and force >= (settings.minimumForce or 0)
        and settings.typeOfHit ~= "Vehicle" then
      protect("world collision", settings.callbackFunction, data)
    end
  end
end

local function install()
  if originalComplete then return end
  originalComplete = dareSystem.dareComplete
  local feedback = dareSystem.feedbackCallbackHACK
  dareSystem.feedbackCallbackHACK = function(dare, value)
    if dare == active and type(value) == "number" then progress = value end
    return feedback(dare, value)
  end
  dareSystem.dareComplete = function(dare)
    local result = originalComplete(dare)
    if dare == active then completed = true end
    return result
  end
  -- The native road query supplies the wheel count through telemetry.
  scoreSystem.isPlayerOffRoad = function(wheels)
    return (nativeDareOffroad or 0) >= (wheels or 2)
  end
end

function native_dare_start(uid)
  native_mission_boot()
  native_mission_prepare_abilities()
  install()
  local dare = assert(daresByUID[uid], "unknown dare " .. tostring(uid))
  local gv = localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  local model = gv and gv.model_id or 62
  for _, instance in pairs(challengeSystem.instances or {}) do instance:delete() end
  if not localPlayer.currentVehicle then
    local p = dare.position
    native_mission_shift(0, model, p.x, p.y, p.z, dare.heading or 0, 0, 0)
  end
  gv = localPlayer.currentVehicle.gameVehicle
  world.set_pose(gv, dare.position, dare.heading or 0)
  gv.speed,gv.speedAlongHeading,gv.displayedSpeed,gv.damage = 0,0,0,0
  active, completed, progress = dare, false, nil
  dareSystem.createDare(dare)
  if next(failed) then error(missionErrors[1]) end
end

local driftDistance, airDistance = 0, 0
local roadHookInstalled = false
function native_dare_telemetry(speed, drift, jump, distance, overtakes, collision, offroad)
  local scoring = localPlayer and localPlayer.scoring
  if not scoring then return end
  if not roadHookInstalled and scoreSystem then
    scoreSystem.isPlayerOffRoad = function(wheels)
      return (nativeDareOffroad or 0) >= (wheels or 2)
    end
    roadHookInstalled = true
  end
  nativeDareOffroad = offroad
  scoring.isDrifting, scoring.isJumping = drift, jump
  if drift then
    driftDistance = driftDistance + distance
    scoring.currentDriftDistance = driftDistance
    scoring.totalDriftDistance = (scoring.totalDriftDistance or 0) + distance
  else
    driftDistance = 0
    scoring.currentDriftDistance = 0
  end
  if jump then
    airDistance = airDistance + distance
    scoring.currentAirTimeDistance = airDistance
    scoring.totalAirTimeDistance = (scoring.totalAirTimeDistance or 0) + distance
  else
    airDistance = 0
    scoring.currentAirTimeDistance = 0
  end
  scoring.numberOfOvertakes = (scoring.numberOfOvertakes or 0) + overtakes
  local gv = localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  if gv then
    gv.isOffRoad = offroad
    gv.displayedTopSpeed = math.max(gv.displayedTopSpeed or 0, speed / 0.44704)
  end
  nativeDareCollision = collision
  if collision > 0 then world_collision(collision) end
end

function native_dare_status()
  if completed then completed = false; active = nil; return "complete" end
  if active and not dareSystem.isDareActive() then active = nil; return "failed" end
end

function native_dare_hud()
  if not active then return nil end
  local prompts = {{active.objective}}
  if progress and active.increment then
    prompts[#prompts+1] = {string.format("Progress: %d%%", math.min(100, math.floor(progress * active.increment)))}
  end
  return prompts
end
