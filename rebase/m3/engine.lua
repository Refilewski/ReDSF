-- Atrapy silnika: każda biblioteka z out/natives.tsv istnieje, każde wywołanie jest liczone.
-- Prawdziwe zachowanie (tyle, ile skrypty potrzebują) dopisuje world.lua przez engine.impl.
engine = { calls = {}, impl = {}, unknown = {}, props = {} }

local fields = {}
for line in io.lines("out/natives.tsv") do
  local lib, field, doc = line:match("^%d+\t([%w_]+)%.([%w_]+)\t(.*)$")
  if lib then fields[lib] = fields[lib] or {}; fields[lib][field] = true end
end
-- Własności i pozostałe funkcje według opisu API gry.
for line in io.lines("../lib/driversf-forza/research/lua-api.tsv") do
  local lib, name = line:match("^property\t([^\t]+)\t([^\t]+)")
  if lib then fields[lib] = fields[lib] or {}; engine.props[lib .. "." .. name] = true end
  lib, name = line:match("^function\t([^\t]+)\t([^\t]+)")
  if lib then fields[lib] = fields[lib] or {}; fields[lib][name] = true end
end

-- Domyślna odpowiedź atrapy zależy od nazwy funkcji.
local function default(name)
  local n = name:lower()
  if n:find("^is") or n:find("^has") or n:find("^are") or n:find("^can") or n:find("busy") then return false end
  if n:find("count") or n:find("^num") or n:find("^getnum") then return 0 end
  return nil
end

function engine.note(full)
  engine.calls[full] = (engine.calls[full] or 0) + 1
end

function engine.library(lib)
  local impl = engine.impl[lib] or {}
  engine.impl[lib] = impl
  local known, cache, memory = fields[lib] or {}, {}, {}
  return setmetatable({}, {
    engine_library = lib,
    __index = function(_, name)
      if type(name) ~= "string" then return nil end
      local full = lib .. "." .. name
      if engine.props[full] then return impl[name] or 0 end
      if cache[name] then return cache[name] end
      if not known[name] and impl[name] == nil then
        engine.unknown[full] = true
        return nil
      end
      if impl[name] ~= nil and type(impl[name]) ~= "function" then return impl[name] end
      local answer = default(name)
      -- Pary SetX/GetX: atrapa pamięta ostatnią ustawioną wartość.
      local verb, what = name:match("^([SsGg]et)(%u.*)$")
      if verb then verb = verb:lower() end
      cache[name] = function(...)
        engine.note(full)
        local f = impl[name]
        if f then return f(...) end
        if verb == "set" then memory[what] = (...) end
        if verb == "get" and memory[what] ~= nil then return memory[what] end
        engine.stubbed = engine.stubbed or {}
        engine.stubbed[full] = true
        return answer
      end
      return cache[name]
    end,
    __newindex = function(t, name, value)
      -- Skrypty dopisują do bibliotek własne funkcje; własności trafiają do atrapy.
      if engine.props[lib .. "." .. tostring(name)] then impl[name] = value else rawset(t, name, value) end
    end,
  })
end

-- Skrypt może rozszerzyć bibliotekę silnika przez module("ZapRays", package.seeall).
local seeall = package.seeall
function package.seeall(m)
  local mt = getmetatable(m)
  if not (mt and mt.engine_library) then return seeall(m) end
  local own = mt.__index
  mt.__index = function(t, k)
    local v = rawget(_G, k)
    if v ~= nil then return v end
    return own(t, k)
  end
end

function engine.install()
  for lib in pairs(fields) do
    if rawget(_G, lib) == nil then _G[lib] = engine.library(lib) end
  end
end
