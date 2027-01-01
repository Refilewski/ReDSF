-- Runs the script of the makers' own menu from the player's copy, to read its pages. Nothing it calls exists here: every unknown name is an object that takes all and does nothing, and no action of an entry is ever run.
local chunks = missionChunks
local standard = { assert = assert, error = error, ipairs = ipairs, next = next, pairs = pairs, pcall = pcall, select = select, tonumber = tonumber, tostring = tostring, type = type, unpack = unpack, setmetatable = setmetatable, getmetatable = getmetatable, table = table, string = string, math = math, print = function() end }
local nothing = {}
local function same() return nothing end
setmetatable(nothing, { __index = same, __newindex = function() end, __call = same, __add = same, __sub = same, __mul = same, __div = same, __unm = same, __concat = function() return "" end, __lt = function() return false end, __le = function() return false end })
local targets, given = setmetatable({}, { __mode = "k" }), {}
-- The script defines these two itself. The first one holds the table of all pages, the second one says where an entry leads
local adds
local changed = {
  addPauseMenu = function(own) adds = own return own end,
  changePauseMenu = function(own) return function(name) local f = own(name) targets[f] = name return f end end,
}
local env = setmetatable({}, {
  __index = function(_, name) local v = given[name] if v == nil then v = standard[name] end if v == nil then return nothing end return v end,
  __newindex = function(_, name, v) given[name] = changed[name] and changed[name](v) or v end,
})
local function run(path)
  path = path:lower():gsub("\\", "/")
  local code = assert(chunks["scriptsluascripts:" .. path] or chunks["scriptsluascripts:common/" .. path], "no script " .. path)
  setfenv(assert(loadstring(code, "=" .. path)), env)()
end
standard.open = run
function dev_menu(scenes, kept, menu)
  run(scenes)
  run(kept)
  run(menu)
  local pages
  for i = 1, 9 do local _, v = debug.getupvalue(adds, i) if type(v) == "table" and rawget(v, "Pause") then pages = v end end
  assert(pages, "the pages of the menu are not where they were")
  local out = {}
  for name, all in pairs(pages) do
    local page = { name }
    for _, e in ipairs(all.entries) do page[#page + 1] = { tostring(e.name), type(e.action) == "function" and targets[e.action] or "", type(e.info) == "string" and e.info or "" } end
    out[#out + 1] = page
  end
  table.sort(out, function(a, b) return a[1] < b[1] end)
  return out
end
