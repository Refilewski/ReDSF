-- Scripted vehicle AI. Coordinates and speeds use metres and seconds.
local active = {}
local ai = engine.impl.ActiveLifeAI
ai.createActiveLife = function(gv) active[gv] = active[gv] or {speed=20} end
ai.stopActiveLife = function(gv) active[gv] = nil end
ai.setBehaviour = function(gv, behaviour, target, routeName)
  local a = active[gv] or {speed=20}
  active[gv] = a
  a.behaviour, a.target, a.checkpoint = behaviour, target, nil
  a.route, a.destination, a.loop, a.points = nil, nil, false, nil
  if behaviour == "FollowRoute" then
    -- The game passes (routeName, roadRoute) or
    -- (destinationPosition, routeName, roadRoute, lastCheckpoint).
    a.route = type(routeName) == "string" and routeName or
      (type(target) == "string" and target or nil)
    a.destination = type(target) ~= "string" and target or nil
  end
end
ai.setRouteLoop = function(gv, loop) if active[gv] then active[gv].loop = loop end end
ai.setRoutePoints = function(gv, points)
  local a = active[gv]
  if a then a.points, a.checkpoint = points, nil end
end
ai.setPersonalityTraits = function(gv, traits)
  local a = active[gv]
  if a and traits and traits.desiredSpeed then
    a.speed = math.max(0, traits.desiredSpeed) -- vehicleTemplate already converts mph to m/s
  end
end
ai.isWandering = function(gv) return active[gv] and active[gv].behaviour == "Wander" or false end
ai.setGroupBehaviour = function(gv, behaviour, target)
  local a = gv and active[gv]
  if a then
    -- Group settings augment the current behavior and retain its opponent.
    a.behaviour = behaviour
    if target ~= nil then a.target = target end
  end
end
ai.setGroupFollowParameters = function(gv, params)
  if active[gv] then active[gv].group = params end
end
ai.setGroupTakedownParameters = ai.setGroupFollowParameters
ai.setPlayerRBGameVehicle = function(gv, target)
  if active[gv] then active[gv].rubberband = target end
end
local function distance(a,b)
  local x,z = a.x-b.x,a.z-b.z
  return math.sqrt(x*x+z*z)
end
local function route_target(a,gv)
  local name = a.route or (type(a.target) == "string" and a.target)
  local route = name and routes and routes[name]
  local points = a.points or (route and route.checkpoints)
  if not points or #points == 0 then return nil end
  local n = a.checkpoint
  if not n then
    -- Start on the nearest segment of the route, facing its next checkpoint.
    local best = math.huge
    n = 1
    for i = 1, #points - 1 do
      local p, q = points[i].position, points[i+1].position
      if p and q then
        local dx, dz = q.x-p.x, q.z-p.z
        local length = dx*dx+dz*dz
        local t = length > 0 and math.max(0, math.min(1,
          ((gv.position.x-p.x)*dx+(gv.position.z-p.z)*dz)/length)) or 0
        local x, z = p.x+t*dx-gv.position.x, p.z+t*dz-gv.position.z
        local d = x*x+z*z
        if d < best then best, n = d, i+1 end
      end
    end
    a.checkpoint = n
  end
  local p = points[n] and points[n].position
  if p and distance(gv.position,p) < math.max(6,gv.speed * 0.3) then
    n = n + 1
    if n > #points then n = a.loop and 1 or #points end
    a.checkpoint = n
    p = points[n].position
  end
  return p
end
local function wander_target(a,gv)
  local road,s = Atlas.ClosestRoadIndexAndDistanceAlong(gv.position)
  local length = Atlas.RoadLength(road)
  if length <= 0 then return nil end
  local p = Atlas.RoadPositionAtDistanceAlong(road, math.min(length,s+15))
  local q = Atlas.RoadPositionAtDistanceAlong(road, math.max(0,s-15))
  local forward = (p.x-q.x)*math.sin(gv.heading)+(p.z-q.z)*math.cos(gv.heading) >= 0
  local nextS = s + (forward and 20 or -20)
  if nextS >= 0 and nextS <= length then return Atlas.RoadPositionAtDistanceAlong(road,nextS) end
  local exits = Atlas.TableOfExitsAtExtremityOfRoadIndex(road,forward and "End" or "Start")
  if #exits == 0 then return forward and p or q end
  local exit = exits[(gv.uid + math.floor(world.time / 4)) % #exits + 1]
  local t = exit.roadEnd == "Start" and 15 or Atlas.RoadLength(exit.roadIndex)-15
  return Atlas.RoadPositionAtDistanceAlong(exit.roadIndex,t)
end
function world.drive(dt)
  local mine = localPlayer and localPlayer.currentVehicle and localPlayer.currentVehicle.gameVehicle
  for gv,a in pairs(active) do
    if not gv.isValid then active[gv] = nil
    elseif gv ~= mine then
      local target, b = a.target, a.behaviour
      local p
      if b == "FollowRoute" then p = route_target(a,gv)
      elseif b == "GetToPosition" then p = target
      elseif b == "Chase" and target then p = target.position
      elseif b == "Follow" or b == "Takedown" then
        local followed = target or mine
        p = followed and followed.position
      elseif b == "GetPastTarget" and target and target.position then
        p = vec.vector(target.position.x+math.sin(target.heading or 0)*30,target.position.y,
                       target.position.z+math.cos(target.heading or 0)*30,1)
      elseif b == "Evade" and target and target.position then
        p = vec.vector(2*gv.position.x-target.position.x,gv.position.y,2*gv.position.z-target.position.z,1)
      elseif b == "Wander" then p = wander_target(a,gv) end
      if p and p.x and p.z then
        local dx,dz = p.x-gv.position.x,p.z-gv.position.z
        local d = math.sqrt(dx*dx+dz*dz)
        local heading = d > 1 and math.atan2(dx,dz) or gv.heading
        local diff = (heading-gv.heading+math.pi) % (2*math.pi)-math.pi
        heading = gv.heading + math.max(-dt*1.8,math.min(dt*1.8,diff))
        local desired = a.speed
        if b == "Follow" then
          local minimum = a.group and a.group.groupFollowMinDistance or 10
          desired = math.min(desired, math.sqrt(math.max(0,d-minimum)*8))
        end
        if b == "GetToPosition" or b == "FollowRoute" and not a.loop then
          desired = math.min(desired,math.sqrt(math.max(0,d-2)*8))
        end
        local speed = math.max(0,gv.speed + math.max(-dt*8,math.min(dt*5,desired-gv.speed)))
        local pos = vec.vector(gv.position.x+math.sin(heading)*speed*dt,
          gv.position.y+(p.y-gv.position.y)*math.min(1,dt*speed/math.max(d,1)),
          gv.position.z+math.cos(heading)*speed*dt,1)
        world.set_pose(gv,pos,heading)
        gv.speed,gv.speedAlongHeading,gv.displayedSpeed = speed,speed,speed/0.44704
        gv.velocity[0],gv.velocity[1],gv.velocity[2] = math.sin(heading)*speed,0,math.cos(heading)*speed
      end
    end
  end
  if mine then engine.impl.player.position = mine.position end
end
