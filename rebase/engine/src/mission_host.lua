-- Lua 5.1 mission scripts run in this environment. No filesystem or process access.
local compile, setenv, getenv, globals = loadstring, setfenv, getfenv, _G
local packages = {}
package = {loaded=packages}
function module(name)
  local t=packages[name]
  if not t then
    t={}
    packages[name]=t
    local parent=globals
    local last
    for part in name:gmatch("[^.]+") do
      if last then parent=parent[last] end
      if not parent[part] then parent[part]={} end
      last=part
    end
    t=parent[last]
    packages[name]=t
    setmetatable(t,{__index=globals})
  end
  setenv(2,t)
end
io,os,debug,require,dofile,loadfile,loadstring,load = nil,nil,nil,nil,nil,nil,nil,nil
local function vector(x,y,z,w)
  if type(x)=="table" then return vector(x.x,x.y,x.z,x.w) end
  return {x=x or 0,y=y or 0,z=z or 0,w=w or 0,[0]=x or 0,[1]=y or 0,[2]=z or 0,[3]=w or 0}
end
vec={vector=vector}
cards={Missions={},ReverseMissionNetworkLookup={}}
cardSystem={logic={}}
missionSetupData={}
taskCompleteData={}
missionEndCallback={}
missionState={points={},events={},blocked={},time=0}
local state=missionState
local function event(kind,...)
  state.events[#state.events+1]={kind,...}
end
local function open(pkg,path)
  local key=pkg..":"..path
  local bytes=missionChunks[key]
  if not bytes then
    local suffix="/"..path
    for k,v in pairs(missionChunks) do
      if k:sub(1,#pkg+1)==pkg..":" and k:sub(-#suffix)==suffix then
        assert(not bytes,"ambiguous script "..key)
        bytes=v
      end
    end
  end
  assert(bytes,"missing script "..key)
  return assert(compile(bytes,"@"..path))()
end
localPlayer={localID=0,abilityPoints=0,inZap=false}
function localPlayer:blockAbility(name,on) state.blocked[name]=on end
function localPlayer:SetZapLevel(level) state.shift=level; event("shift",level) end
function localPlayer:exitCutsceneMode() state.cutscene=false end
function localPlayer:getAbilityAvailable(name) return not state.blocked[name] end
player={}
function player.removeController() state.control=false end
function player.registerController() state.control=true end
function player.setAttachment(_,v) state.attachment=v end
function createFixedPosition(instance,points,id) instance.fixed[id]=points[1]; state.points[id]=points[1] end
Commentary={LoadMission=function(id) event("commentary",id) end}
Sound={LoadMission=function(id,cb) event("audio",id); if cb then cb() end end}
feedbackSystem={startMusic=function(id) event("music",id) end,stopMusic=function(id) event("music.stop",id) end}
propSystem={setupRuntimeProps=function(props) state.props=props end}
progressionSystem={challengeComplete=function(instance) state.done=true; event("complete",instance.challenge.name) end,
  challengeFailed=function() state.failed=true end}
checkpointSystem={getCheckpoints=function(instance,id) return instance.fixed[id] end}
local function actor()
  local agent={matrix={},gameVehicle={},damage=0}
  function agent:highSpeedDrive(behaviour) state.drive=behaviour.destinationPosition; state.control=false end
  function agent:stopHighSpeedDriving() state.drive=nil end
  return {coreData={agent=agent}}
end
taskSystem={buildDriveTraits=function() return {} end}
localPlayer.currentVehicle={gameVehicle={}}
localPlayer.challenge={endScreen=function(_,params)
  event("result",params.rating)
  if params.callback then params.callback() end
end}
function mission_start(pkg,card,logic,name)
  state.time,state.done,state.failed,state.control,state.shift=0,false,false,true,1
  state.points,state.events,state.blocked,state.route,state.drive={},{},{},nil,nil
  state.signals={}
  missionSetupData,taskCompleteData,missionEndCallback={},{},{}
  cards.Missions={}
  cardSystem.logic={}
  packages["cardSystem.logic"]=nil
  open(pkg,card)
  open(pkg,logic)
  local definition=assert(cards.Missions[name],"missing mission card")
  local setup=assert(missionSetupData[name],"missing mission logic")
  -- Route names are supplied by the mission card. Load their packaged data on demand.
  local function visit(t,seen)
    if type(t)~="table" or seen[t] then return end
    seen[t]=true
    if type(t.routeName)=="string" then
      local routeName=t.routeName
      if not routes or not routes[routeName] then
        for key,bytes in pairs(missionChunks) do
          if key:sub(1,#pkg+1)==pkg..":" and key:find("routedata/",1,true)
             and bytes:find(routeName..string.char(0),1,true) then
            routes=routes or {}
            open(pkg,key:sub(#pkg+2))
            break
          end
        end
      end
      if routes and routes[routeName] and not state.route then
        state.route=routes[routeName].checkpoints
        state.gate,state.laps=1,0
      end
    end
    for _,v in pairs(t) do if type(v)=="table" then visit(v,seen) end end
  end
  state.route=nil
  visit(definition.cardInstances,{})
  state.spawn=nil
  for _,group in pairs((definition.cardInstances or {}).SpawnTypes or {}) do
    if group.name=="Set position" then
      for _,entry in ipairs(group) do
        local spawn=entry["Spawn location"]
        if spawn then
          for key,bytes in pairs(missionChunks) do
            if key:sub(1,#pkg+1)==pkg..":" and key:find("startpositions/",1,true)
               and bytes:find(spawn..string.char(0),1,true) then
              startPositions=startPositions or {}
              open(pkg,key:sub(#pkg+2))
              if startPositions[spawn] then state.spawn=startPositions[spawn]; break end
            end
          end
        end
        if state.spawn then break end
      end
    end
    if state.spawn then break end
  end
  -- Story cards may refer to a later set position while the opening spawn is
  -- provided by the mission-start position file.
  if not state.spawn then
    local stem=logic:match("([^/]+)_logic%.lua$")
    if stem then
      local path="startpositions/"..stem.."_missionstart.lua"
      local found=false
      for key in pairs(missionChunks) do
        if key==pkg..":"..path or key:sub(1,#pkg+1)==pkg..":" and key:sub(-#path)==path then
          startPositions={}
          open(pkg,key:sub(#pkg+2))
          local _,position=next(startPositions)
          state.spawn=position
          found=true
          break
        end
      end
    end
  end

  local instance={challenge={name=name,props=definition.cardInstances},fixed={},taskObjectsByActorID={}}
  state.instance,state.setup=instance,setup
  state.tasks={}
  local creators=assert(setup.taskCreatorFunctionLookups)
  for key,create in pairs(creators) do
    local obj=actor()
    instance.taskObjectsByActorID[key]=obj
    local result=create({},nil,nil)
    state.tasks[key]={groups=result,major=1,minor={},elapsed={},object=obj}
  end
  -- Mission scripts can refer to individual actors within a team.
  for key,entries in pairs((definition.cardInstances or {}).Actors or {}) do
    if not instance.taskObjectsByActorID[key] then
      instance.taskObjectsByActorID[key]=actor()
    end
    if type(entries)=="table" then
      for _,entry in pairs(entries) do
        if type(entry)=="table" and entry.name then
          instance.taskObjectsByActorID[entry.name]=instance.taskObjectsByActorID[key]
        end
      end
    end
  end
  instance.taskObjectsByActorID.Tanner=instance.taskObjectsByActorID.Tanner or actor()
  if setup.initiate then setup.initiate(instance) end
end
-- Locate the card and logic in the installed packages by their embedded mission name.
function mission_start_named(name)
  local cardsFound,logicFound={},{}
  local needle=name..string.char(0)
  for key,bytes in pairs(missionChunks) do
    local pkg,path=key:match("^([^:]+):(.+)$")
    if pkg and pkg~="scriptsluascripts" and bytes:find(needle,1,true) then
      if bytes:find("MissionID",1,true) and bytes:find("Missions",1,true) then
        cardsFound[#cardsFound+1]={pkg,path}
      end
      if bytes:find("taskCreatorFunctionLookups",1,true) and bytes:find("missionSetupData",1,true) then
        logicFound[#logicFound+1]={pkg,path}
      end
    end
  end
  local failures={}
  for _,card in ipairs(cardsFound) do
    for _,logic in ipairs(logicFound) do
      if card[1]==logic[1] then
        local ok,err=pcall(mission_start,card[1],card[2],logic[2],name)
        if ok then return end
        failures[#failures+1]=tostring(err)
      end
    end
  end
  error("Cannot start mission "..name..": "..(#failures>0 and table.concat(failures," | ") or "card or logic not found"))
end
function mission_input(accelerate,brake)
  state.buttons={Vehicle_Accelerate=accelerate,Vehicle_Brake=brake}
end
function mission_route(pkg,path)
  routes={}
  open(pkg,path)
  local _,route=next(routes)
  state.route=route and route.checkpoints
  state.gate,state.laps=1,0
end
local function distance(q,x,y,z)
  return (x-q.x)^2+(y-q.y)^2+(z-q.z)^2
end
local function condition(c,t,elapsed,x,y,z,speed,damage)
  local p=c.params or {}
  local g=c.goal
  local yes=false
  if g=="Time trigger" then yes=elapsed>=(p.value or 0)
  elseif g=="Instance time above" then yes=state.time>=(p.value or 0)
  elseif g=="Is player controlled" then yes=state.control
  elseif g=="Player in zap" then yes=state.shift~=0
  elseif g=="Player zap status has changed" then
    yes=(p.transition=="into" and state.shift==0) or (p.transition=="out" and state.shift~=0)
  elseif g=="In cutscene" then yes=state.cutscene==true
  elseif g=="In cutscene or icam" then yes=state.cutscene==true or state.icam==true
  elseif g=="Within radius" or g=="Outside radius" or g=="Player within radius of point" then
    local q=p.position or state.points[p.index or 1]
    if q then
      yes=distance(q,x,y,z)<=(p.value or 0)^2
      if g=="Outside radius" then yes=not yes end
    end
  elseif g=="Within strip of road" then
    yes=state.route~=nil
    if yes then
      yes=false
      for _,gate in ipairs(state.route) do
        if distance(gate.position,x,y,z)<=(gate.roadWidth or 10)^2 then yes=true; break end
      end
    end
  elseif g=="Completed lap" then yes=(state.laps or 0)>=math.max(1,p.value or 1)
  elseif g=="Reached next checkpoint" then yes=state.gateHit==true
  elseif g=="Is target ahead" then yes=state.gateHit==true
  elseif g=="Damage above" or g=="Vehicle damaged" then yes=damage>=(p.value or 1)
  elseif g=="Damage below" then yes=damage<(p.value or 1)
  elseif g=="Above speed" then yes=math.abs(speed)>=(p.value or 0)
  elseif g=="Below speed" then yes=math.abs(speed)<=(p.value or 0)
  elseif g=="Button Press" then
    local pressed=state.buttons and state.buttons[p.button] or false
    yes=p.watchFor=="Released" and not pressed or pressed
  elseif g=="Prompt active" or g=="Event active" or g=="Tutorial confirm" then
    yes=state.signals and state.signals[g] == true or false
  elseif g=="General mechanics tasks complete" then yes=state.mechanicsComplete==true
  elseif g=="Pass ID" then yes=state.passIDs and state.passIDs[p.value]==true or false
  end
  if p.inverse then return not yes end
  return yes
end
local storyOrder
function mission_next(name)
  if not storyOrder then
    open("scriptsluascripts","gamelogic/progression/data/missionprogression.lua")
    storyOrder={}
    for _,entry in ipairs(challengeProgressionTable or {}) do
      for _,mission in ipairs(entry.storyMission or {}) do
        storyOrder[#storyOrder+1]=mission.ID
      end
    end
  end
  for i,id in ipairs(storyOrder) do
    if id==name then return storyOrder[i+1] end
  end
end
function mission_spawn()
  local p=state.spawn
  if p and p.position then return p.position.x,p.position.y,p.position.z,p.heading or 0 end
end
function mission_drive_target()
  local q=state.drive
  if q then return q.x,q.y,q.z end
end
function mission_signal(key,value)
  state.signals=state.signals or {}
  state.signals[key]=value
end
function mission_step(dt,x,y,z,speed,damage)
  if state.failed then error("mission failed") end
  if state.done then return true end
  state.time=state.time+dt
  state.position=vector(x,y,z,1)
  state.gateHit=false
  if state.route and #state.route>0 then
    local gate=state.route[state.gate]
    if gate and distance(gate.position,x,y,z)<=math.max(5,(gate.roadWidth or 10)/2)^2 then
      state.gateHit=true
      state.gate=state.gate+1
      if state.gate>#state.route then state.gate=1; state.laps=state.laps+1 end
    end
  end
  local function satisfied(conditions,t,elapsed)
    if not conditions then return false end
    for _,alternative in ipairs(conditions) do
      local all=#alternative>0
      for _,c in ipairs(alternative) do
        if not condition(c,t,elapsed,x,y,z,speed,damage) then all=false end
      end
      if all then return true end
    end
    return false
  end
  for key,t in pairs(state.tasks or {}) do
    local group=t.groups[t.major]
    if group then
      local complete=0
      local total=0
      for i,task in ipairs(group) do
        total=total+1
        local entry=t.minor[i] or {elapsed=0}
        t.minor[i]=entry
        if not entry.done then
          entry.elapsed=entry.elapsed+dt
          task.majorOrder,task.instance,task.agent=t.major,state.instance,t.object.coreData.agent
          if satisfied(task.taskConditions or task.goalConditions,t,entry.elapsed) then
            entry.done=true
            task.success=true
            event("task.complete",key,task.specialName)
            local cb=taskCompleteData[state.instance.challenge.name]
            if cb and cb.taskComplete then cb.taskComplete(t.object,task) end
          end
        end
        if entry.done then complete=complete+1 end
      end
      if complete==total and total>0 then t.major=t.major+1; t.minor={} end
    end
  end
  if state.setup and state.setup.update then state.setup.update(state.instance,dt) end
  if state.failed then error("mission failed") end
  return state.done
end
