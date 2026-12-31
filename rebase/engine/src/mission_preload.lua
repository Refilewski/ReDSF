-- The host reads its metadata through a virtual, read-only line iterator.
local fields, api = missionNativeFields, missionApi
missionNativeFields, missionApi = nil, nil
io = {lines = function(path)
  if path == "out/natives.tsv" then
    local nextName = fields:gmatch("[^\r\n]+")
    return function()
      local name = nextName()
      if name then return "1\t" .. name .. "\t" end
    end
  elseif path == "../lib/driversf-forza/research/lua-api.tsv" then
    return api:gmatch("[^\r\n]+")
  elseif path == "out/cars.tsv" then
    return function() return nil end
  end
  error("unknown host metadata: " .. path)
end}
function dofile(path)
  if path == "vec.lua" then return end
  error("unknown host module: " .. path)
end
