-- The host: loader of the game's scripts, the loop of steps and a report.
io.stdout:setvbuf("line")
-- The game sets the GC pause to 50%. In Lua 5.1.2 collectgarbage("step") then loops forever in C.
local gc = collectgarbage
function collectgarbage(what, value)
  if what == "setpause" then return 200 end
  return gc(what or "collect", value or 0)
end

dofile("engine.lua")
dofile("world.lua")

local files = {}
for line in io.lines("out/bytecode/index.tsv") do
  local pkg, path, id = line:match("^([^\t]+)\t([^\t]+)\t(.+)$")
  files[pkg] = files[pkg] or {}
  files[pkg][path] = "out/bytecode/" .. pkg .. "/" .. id .. ".luac"
end

MediaPath = "Media\\"
local open_package
loaded_files = 0
engine.impl.ScriptLoader = {
  ri_openScriptPackage = function(p) open_package = p:match("(Scripts[%w_]+)%.fchunk"); if not files[open_package] then error("no package " .. p) end end,
  ri_closeScriptPackage = function() open_package = nil end,
  ri_scriptPackageLoaded = function() return true end,
  ri_loadfile = function(name)
    local path = name:lower():gsub("^media\\luascripts\\", ""):gsub("/", "\\"):gsub("\\+", "\\")
    local file = open_package and files[open_package][path] or files.ScriptsLuaScripts[path]
    if not file then print("NO FILE " .. path); return "no file " .. path, nil end
    local f, err = loadfile(file)
    loaded_files = loaded_files + 1
    return err, f
  end,
}
engine.install()

failed = {}
function protect(what, f, ...)
  local args = { ... }
  -- A guard: a single call may not run more than 50 million instructions.
  local budget = 50
  debug.sethook(function()
    budget = budget - 1
    if budget < 0 then debug.sethook(); error("endless loop", 2) end
  end, "", 1000000)
  local good, err = xpcall(function() return f(unpack(args)) end, function(e) return debug.traceback(tostring(e), 2) end)
  debug.sethook()
  if not good then
    local key = err:match("^[^\n]*")
    failed[key] = (failed[key] or 0) + 1
    if failed[key] == 1 then print("\n!! " .. what .. ": " .. err .. "\n") end
  end
  return good
end

function open_script(path)
  local err, f = ScriptLoader.ri_loadfile(MediaPath .. "LuaScripts\\" .. path)
  if not f then error(err) end
  return protect(path, f)
end

dofile("scenario.lua")

print("\n--- report ---")
print("files loaded:", loaded_files)
local n, m = 0, 0
for _ in pairs(engine.calls) do n = n + 1 end
for _ in pairs(engine.stubbed or {}) do m = m + 1 end
print("engine functions used:", n, "empty stand-ins among them:", m)
-- A list for further work: function, number of calls, is it an empty stand-in.
local used = {}
for k, c in pairs(engine.calls) do used[#used + 1] = k .. "\t" .. tostring(c) .. "\t" .. ((engine.stubbed or {})[k] and "empty" or "works") end
table.sort(used)
local out = io.open("out/used.tsv", "w")
out:write(table.concat(used, "\n"), "\n")
out:close()
local u = {}
for k in pairs(engine.unknown) do u[#u + 1] = k end
table.sort(u)
if #u > 0 then print("fields not in the list:", table.concat(u, " ")) end
local e = 0
for k, v in pairs(failed) do e = e + 1; print("error x" .. v .. ": " .. k) end
print("different errors:", e)
