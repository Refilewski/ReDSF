-- Keep the original goals and camera queries in sync with the physical Shift view.
local level, stage = 0, 0
local function current_level() return level end
local function target_level() return stage == 2 and 0 or level end

engine.impl.zapcontroller.getZapLevel = current_level
engine.impl.zapcontroller.getTargetZapLevel = target_level
engine.impl.zapcontroller.getClosestCameraZapLevel = current_level

function native_mission_shift_view(nextLevel, nextStage, ex, ey, ez, tx, ty, tz)
  level, stage = nextLevel, nextStage
  if zap then
    zap.getZapLevel = current_level
    if zap.currentLevel and localPlayer and localPlayer.localID then
      zap.currentLevel[localPlayer.localID] = level
    end
  end
  if localPlayer then
    localPlayer.zapTransition = stage ~= 0
    local inZap = level > 0
    if localPlayer.inZap ~= inZap then
      localPlayer:setInZap(inZap)
      if localPlayer.currentVehicle then localPlayer.currentVehicle.controlled = not inZap end
    end
  end
  if level == 0 or not game_camera or not game_camera.matrix then return end
  local dx, dy, dz = tx-ex, ty-ey, tz-ez
  local n = math.sqrt(dx*dx + dy*dy + dz*dz)
  if n < 0.0001 then return end
  dx, dy, dz = dx/n, dy/n, dz/n
  local h = math.sqrt(dx*dx + dz*dz)
  local rx, rz = 1, 0
  if h > 0.0001 then rx, rz = dz/h, -dx/h end
  local ux, uy, uz = dy*rz, dz*rx-dx*rz, -dy*rx
  local m = game_camera.matrix
  m[0] = vec.vector(rx, 0, rz, 0)
  m[1] = vec.vector(ux, uy, uz, 0)
  m[2] = vec.vector(dx, dy, dz, 0)
  m[3] = vec.vector(ex, ey, ez, 1)
end
