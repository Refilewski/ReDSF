-- The library vec: a vector of 4 numbers ([0..3] or x,y,z,w) and a matrix of 4 columns.
-- In the game these are userdata; scripts check type(v) == "userdata", so type() is replaced.
local V, M = {}, {}
local slot = { x = 0, y = 1, z = 2, w = 3 }
local raw_type, sqrt = type, math.sqrt

function type(v)
  local t = raw_type(v)
  if t == "table" then
    local m = getmetatable(v)
    if m == V or m == M or (raw_type(m) == "table" and m.engine) then return "userdata" end
  end
  return t
end

local function vector(x, y, z, w)
  if raw_type(x) == "table" then return setmetatable({ [0] = x[0], x[1], x[2], x[3] }, V) end
  return setmetatable({ [0] = x or 0, y or 0, z or 0, w or 0 }, V)
end
local function put(o, x, y, z, w)
  if not o then return vector(x, y, z, w) end
  o[0], o[1], o[2], o[3] = x, y, z, w
  return o
end

local vm = {}
V.__index = function(v, k)
  local s = slot[k]
  if s then return rawget(v, s) end
  return vm[k]
end
V.__newindex = function(v, k, x)
  assert(slot[k], "vec: nieznane pole " .. tostring(k))
  rawset(v, slot[k], x)
end
V.__add = function(a, b) return vector(a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]) end
V.__sub = function(a, b) return vector(a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]) end
V.__unm = function(a) return vector(-a[0], -a[1], -a[2], -a[3]) end
V.__mul = function(a, b)
  if raw_type(a) == "number" then a, b = b, a end
  if raw_type(b) == "number" then return vector(a[0] * b, a[1] * b, a[2] * b, a[3] * b) end
  if getmetatable(b) == M then a, b = b, a end
  return a:multiply(b)
end
V.__div = function(a, b) return a * (1 / b) end
V.__eq = function(a, b) return a[0] == b[0] and a[1] == b[1] and a[2] == b[2] and a[3] == b[3] end
V.__tostring = function(a) return ("(%.2f, %.2f, %.2f, %.2f)"):format(a[0], a[1], a[2], a[3]) end

function vm.dot(a, b) return a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] end
function vm.length(a) return sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2]) end
function vm.clone(a) return vector(a) end
function vm.normalise(a)
  local l = a:length()
  if l > 0 then put(a, a[0] / l, a[1] / l, a[2] / l, a[3] / l) end
  return a
end
function vm.cross(a, b, o)
  return put(o, a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0], 0)
end
-- v:add(a, b), v:sub(a, b), v:lerp(a, b, t) write the result to v.
function vm.add(o, a, b) if not b then a, b = o, a end return put(o, a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]) end
function vm.sub(o, a, b) if not b then a, b = o, a end return put(o, a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]) end
function vm.lerp(o, a, b, t)
  local s = 1 - t
  return put(o, s * a[0] + t * b[0], s * a[1] + t * b[1], s * a[2] + t * b[2], s * a[3] + t * b[3])
end

-- A matrix keeps its columns in _c; m[i] = v copies the value.
local mm = {}
M.__index = function(m, k)
  if raw_type(k) == "number" then return rawget(m, "_c")[k] end
  return mm[k]
end
M.__newindex = function(m, k, v) put(rawget(m, "_c")[k], v[0], v[1], v[2], v[3]) end
local function matrix(...)
  local n, c = { ... }, {}
  if raw_type(n[1]) == "table" and getmetatable(n[1]) == M then
    for i = 0, 3 do c[i] = n[1][i]:clone() end
  elseif raw_type(n[1]) == "table" then
    for i = 0, 3 do c[i] = n[i + 1] and n[i + 1]:clone() or vector() end
  elseif n[1] then
    for i = 0, 3 do c[i] = vector(n[4 * i + 1], n[4 * i + 2], n[4 * i + 3], n[4 * i + 4]) end
  else
    for i = 0, 3 do c[i] = vector(i == 0 and 1, i == 1 and 1, i == 2 and 1, i == 3 and 1) end
  end
  return setmetatable({ _c = c }, M)
end
function mm.getColumn(m, i, o) local c = m[i]; return put(o, c[0], c[1], c[2], c[3]) end
function mm.clone(m) return matrix(m) end
function mm.transpose(m)
  local r = matrix()
  for i = 0, 3 do for j = 0, 3 do r[i][j] = m[j][i] end end
  for i = 0, 3 do m[i] = r[i] end
  return m
end
function mm.multiply(a, b)
  if getmetatable(b) == V then
    local r = vector()
    for j = 0, 3 do r[j] = a[0][j] * b[0] + a[1][j] * b[1] + a[2][j] * b[2] + a[3][j] * b[3] end
    return r
  end
  local r = matrix()
  for i = 0, 3 do r[i] = a:multiply(b[i]) end
  return r
end
vm.multiply = function(v, m) return m:multiply(v) end
M.__mul = function(a, b)
  if getmetatable(a) == V then return b:multiply(a) end
  return a:multiply(b)
end

vec = { vector = vector, matrix = matrix }
