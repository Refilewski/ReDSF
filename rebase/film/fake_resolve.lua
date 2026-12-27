-- Stands in for DaVinci Resolve and for resolve_console.ps1 in check_resolve.py: as much of the scripting interface as the server uses, and a Console that takes lines the same way. Started by Resolve's own fuscript.exe
local function clip(file) return { GetClipProperty = function(_, k) return ({ ["File Path"] = file:gsub("/", "\\"), FPS = 60, Frames = "300" })[k] end, file = file } end
local function comp()
  local made = { MediaIn1 = { Output = "in" }, MediaOut1 = {} }; local c = { made = made }
  function c:Lock() end; function c:Unlock() end; function c:GetAttrs() return { COMPN_RenderStart = 0, COMPN_RenderEnd = 199 } end
  function c:FindTool(n) return made[n] end; function c:BezierSpline() return {} end; function c:Path() return {} end; function c:AddTool(kind) local t = { kind = kind, Output = kind }; made[#made + 1] = t; return t end; return c
end
local function timeline(name)
  local t = { tracks = { video = { {} }, audio = { {} } } }; local at = 0
  function t:SetCurrentTimecode(c) t.at = c; return true end; function t:GetName() return name end; function t:GetSettings() return { timelineResolutionWidth = "2560", timelineResolutionHeight = "1080", timelineFrameRate = 60 } end
  function t:GetStartFrame() return 216000 end; function t:GetEndFrame() return 216000 + at end; function t:GetTrackCount(k) return #t.tracks[k] end; function t:GetItemListInTrack(k, i) return t.tracks[k][i] end; function t:AddTrack(k) table.insert(t.tracks[k], {}); return true end
  function t:put(q)
    local long = q.mediaPoolItem.file:find("%.png$") and 300 or q.endFrame - q.startFrame; local from = q.recordFrame and q.recordFrame - 216000 or at; local function item(k, i)
      local it = { set = {} }; function it:GetStart() return 216000 + from end; function it:GetEnd() return 216000 + from + long end; function it:GetName() return q.mediaPoolItem.file:match("[^/]+$") end
      function it:SetProperties(p) for a, b in pairs(p) do it.set[a] = b end; return true end; function it:SetCDL(c) it.cdl = c; return type(c.NodeIndex) == "number" end; function it:AddFusionComp() it.comp = comp(); return it.comp end; table.insert(t.tracks[k][i], it); return it end
    if q.mediaType == 2 then return { item("audio", q.trackIndex) } end; if q.trackIndex then return { item("video", q.trackIndex) } end; local v, a = item("video", 1), item("audio", 1); at = at + long; return { v, a }
  end
  return t
end
local function project(name)
  local p, lines, now, clips, set, jobs = {}, {}, nil, {}, { timelineResolutionWidth = "1920", timelineResolutionHeight = "1080", timelineFrameRate = 24 }, {}
  local pool = {}; function pool:GetRootFolder() return { GetClipList = function() return clips end, GetSubFolderList = function() return {} end } end
  function pool:ImportMedia(l) local out = {}; for _, q in ipairs(l) do out[#out + 1] = clip(q:gsub("\\", "/"), nil); clips[#clips + 1] = out[#out] end; return out end
  function pool:CreateEmptyTimeline(n) lines[#lines + 1] = timeline(n); now = lines[#lines]; return now end; local asked = 0; function pool:AppendToTimeline(l) asked = asked + 1; if asked == 2 then return nil end; return now:put(l[1]) end -- the real one refuses now and then
  function p:GetName() return name end; function p:GetTimelineCount() return #lines end; function p:GetTimelineByIndex(i) return lines[i] end; function p:GetCurrentTimeline() return now end; function p:SetCurrentTimeline(t) now = t; return true end; function p:GetMediaPool() return pool end
  function p:GetSettings() return set end; function p:SetSettings(s) for k, v in pairs(s) do set[k] = v end; return true end
  function p:IsRenderingInProgress() return false end; function p:SetCurrentRenderFormatAndCodec() return true end; p.render = {}; function p:SetRenderSettings(s) for k, v in pairs(s) do if k == "VideoQuality" then return false end; p.render[k] = v end; return true end;
  function p:ExportCurrentFrameAsStill(f) local a = io.open(os.getenv("DSF_STILL"), "rb"); local b = io.open(f, "wb"); b:write(a:read("*a")); a:close(); b:close(); return true end; function p:AddRenderJob() jobs[1] = { JobId = "j1", OutputFilename = p.render.CustomName .. ".mp4" }; return "j1" end
  function p:StartRendering() return true end; function p:GetRenderJobList() return jobs end; function p:GetRenderJobStatus() return { JobStatus = "Complete", CompletionPercentage = 100 } end; return p
end
local all, open, saved = {}, project("The user's own"), {}; open:GetMediaPool():CreateEmptyTimeline("theirs")
local pm = { GetCurrentProject = function() return open end, LoadProject = function(_, n) if all[n] then open = all[n] end; return all[n] end, CreateProject = function(_, n) all[n] = project(n); open = all[n]; return open end, SaveProject = function() saved[#saved + 1] = open:GetName(); return true end }
resolve = { GetVersionString = function() return "21" end, GetProductName = function() return "Fake Resolve" end, GetCurrentPage = function() return "edit" end, OpenPage = function() return true end, GetProjectManager = function() return pm end, saved = saved }
-- the Console: number, seconds, line of Lua in base64; the answer goes back the way the real helper finds it, between two marks
local LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
local function plain(b) local out, n, k = {}, 0, 0; for c in b:gmatch("[%w+/]") do n = n * 64 + LETTERS:find(c, 1, true) - 1; k = k + 6; if k >= 8 then k = k - 8; local x = math.floor(n / 2 ^ k); out[#out + 1] = string.char(x); n = n - x * 2 ^ k end end; return table.concat(out) end
local function coded(s) return (s:gsub("..?.?", function(q) local a, b, c = q:byte(1, 3); local n = a * 65536 + (b or 0) * 256 + (c or 0); local o = ""; for i = 3, 0, -1 do local x = math.floor(n / 64 ^ i) % 64; o = o .. LETTERS:sub(x + 1, x + 1) end; return o:sub(1, #q + 1) .. ("="):rep(3 - #q) end)) end
local real = print
for l in io.lines() do
  local n, wait, b = l:match("^(%S+) (%S+) (%S+)"); local said = {}; print = function(...) said[#said + 1] = table.concat({ ... }, "\t") end; local f, e = loadstring(plain(b)); if f then setfenv(f, getfenv(1)); f() else said[1] = "syntax: " .. e end; print = real
  local all = table.concat(said, "\n"); local a, z = all:find("redsf-" .. n .. " ", 1, true); local last = all:find("\nredsf-" .. n .. " end", 1, true); io.write(a and last and "ok " .. coded(all:sub(z + 1, last - 1)) or "bad " .. coded("no marks: " .. all), "\n"); io.flush()
end
