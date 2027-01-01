-- Runtime props are scoped to one private mission VM. Resolve the 64-bit
-- models without converting their IDs to Lua numbers (LoadLookupTable 0x66A120).
local api = engine.impl.PropSystem
local group, models, handles, watchers, current = nil, {}, {}, {}, {}
function runtime_read(name)
  group = assert(missionProps[name], "PropSystem.CreateRuntimeProps: unknown group")
  for i, obj in ipairs(group) do
    local typ = assert(propType[obj.name], "PropSystem.CreateRuntimeProps: unknown model " .. obj.name)
    local m, row = obj.matrix, {typ.modelUID}
    for k=0,3 do
      for j=0,2 do row[#row+1]=m[k][j] end
    end
    models[i]=row
    -- vec.lua holds four rows. The game's getColumn reads down them.
    obj.matrix = setmetatable({ getColumn = function(_, k, v)
      for j=0,3 do v[j]=m[j][k] end
      return v
    end }, {__index=m})
  end
  return models
end
function api.CreateRuntimeProps(list) -- 0x66A180
  assert(group and list == group and #models == #list and not next(current),
         "not built in ReDSF: PropSystem.CreateRuntimeProps for another group")
  local result = {}
  for i=1,#list do
    local handle = {}
    handles[i], current[handle], result[i] = handle, i, handle
  end
  return result
end
function api.DeleteRuntimeProps(list) -- 0x668D70
  for _, h in pairs(list) do
    local i=assert(current[h], "PropSystem.DeleteRuntimeProps: expired prop")
    handles[i],current[h],watchers[h] = nil,nil,nil
  end
end
function api.AddWatch(cb, h) -- 0x669E80
  assert(current[h] and not watchers[h], "not built in ReDSF: PropSystem.AddWatch filter")
  watchers[h] = cb
end
local notifying
function api.RemoveWatch(cb, h) -- 0x6685C0
  -- missionpropsystem.lua:38, instruction 94 loads a global before the
  -- local callback is in scope. Accept nil only on the current notification.
  assert(current[h] and watchers[h] and (watchers[h]==cb or (cb==nil and h==notifying)),
         "PropSystem.RemoveWatch: unknown watch")
  watchers[h] = nil
  return true
end
function runtime_count()
  local n=0
  for _ in pairs(watchers) do n=n+1 end
  return n
end
function runtime_hit(index) -- smash notification 0x58D230
  local h = assert(handles[index],"smash of expired prop")
  local cb=assert(watchers[h],"smash without watch")
  notifying=h
  cb(h, mission_car())
  notifying=nil
end
function runtime_stop(name)
  if next(current) then propSystem.cleanupRuntimeProps(name) end
  assert(not next(current) and not next(watchers), "PropSystem.DeleteRuntimeProps left live objects")
end
