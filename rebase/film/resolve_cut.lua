-- Runs inside Resolve, for the tool `cut` of resolve_server.py, which puts these before it: plan, music, level (of the music, dB), fps, W, H, called (project), name (timeline),
-- doing (what of the work: clips, effects, pictures, end, or all) and before (clips of the film that come before those in plan). In parts, because Resolve ended when it got 147 cuts at once (2026-12-27)
local function part(k) return doing == "all" or doing == k end; local new = (part("clips") and before == 0)
local pm = resolve:GetProjectManager(); local p = pm:GetCurrentProject()
if not p or p:GetName() ~= called then
  if not new then error("the project " .. called .. " is not open any more") end
  if p then -- the user's own work stays as it is
    if p:GetName() ~= "Untitled Project" then pm:SaveProject() elseif p:GetTimelineCount() > 0 then error("the open project has timelines and no name: the user has to save it first") end
  end
  p = pm:LoadProject(called) or pm:CreateProject(called); if not p then error("no project " .. called) end
end
local t; for i = 1, p:GetTimelineCount() do local q = p:GetTimelineByIndex(i); if q:GetName() == name then if new then error("there is a timeline " .. name .. " already") end; t = q end end
if new then for k, v in pairs({ timelineResolutionWidth = W, timelineResolutionHeight = H, timelineFrameRate = tostring(fps) }) do local s = p:GetSettings(); if tostring(s[k]):gsub("%.0$", "") ~= v and not p:SetSettings({ [k] = v }) then print("setting refused: " .. k .. " stays " .. tostring(s[k])) end end end

local pool = p:GetMediaPool(); local have = {}
local function scan(folder) for _, c in ipairs(folder:GetClipList() or {}) do have[(c:GetClipProperty("File Path") or ""):gsub("\\", "/"):lower()] = c end; for _, f in ipairs(folder:GetSubFolderList() or {}) do scan(f) end end
scan(pool:GetRootFolder())
local function clip(file) local k = file:lower(); if not have[k] then local w = file:gsub("/", "\\"); local l = pool:ImportMedia({ w }); have[k] = l and l[1]; if not have[k] then error("Resolve cannot read " .. file) end end; return have[k] end

if part("clips") then for _, c in ipairs(plan) do clip(c.file) end end; if part("pictures") then for _, c in ipairs(plan) do if c.picture then clip(c.picture) end end end; if music and part("end") then clip(music) end
-- Resolve refuses while a message window is open and now and then while the film plays (both seen on 2026-12-27): then it is asked again. What was refused is not there, so nothing comes twice
local function ask(what) for try = 1, 5 do local got = what(); if got then return got end; print("asked again: " .. try); if bmd and bmd.wait then bmd.wait(0.3) end end end
local function append(what) return ask(function() local l = pool:AppendToTimeline({ what }); return l and l[1] end) end
local function fusion(it, what) return ask(function() return it:AddFusionComp() end) or error(what .. ": no Fusion composition") end
if new then t = pool:CreateEmptyTimeline(name) end; if not t then error("no timeline " .. name) end; p:SetCurrentTimeline(t)
if part("clips") then for i, c in ipairs(plan) do
  local m = clip(c.file); local rate = tonumber(m:GetClipProperty("FPS")) or fps; local all = tonumber(m:GetClipProperty("Frames")) or 0
  local from = math.floor((c.from or 0) * rate + 0.5); local to = c.to and math.min(math.floor(c.to * rate + 0.5), all) or all -- the frame after the last one
  local it = append({ mediaPoolItem = m, startFrame = from, endFrame = to }) or error("clip " .. before + i .. " was refused"); print(before + i, it:GetStart() - t:GetStartFrame() .. "-" .. it:GetEnd() - t:GetStartFrame(), it:GetName())
end end
-- the video items, in order: append gives the picture and the sound of a clip
local seen, heard = t:GetItemListInTrack("video", 1), t:GetItemListInTrack("audio", 1) or {}
-- a value that goes through points: { frame, value, ... }. No comp:Lock() anywhere: what is changed under it does not reach the timeline
local function run(comp, tool, input, points) tool[input] = comp:BezierSpline({}); for k = 1, #points, 2 do tool[input][points[k]] = points[k + 1] end end
local function show(comp, over, first, last) local wait = math.floor(fps * 0.2); local soft = math.floor(math.min(fps * 0.6, (last - first) / 4)); run(comp, over, "Blend", { first + wait, 0, first + wait + soft, 1, last - soft - wait, 1, last - wait, 0 }) end
-- what comes with a cut: the zoom jumps and settles, white light, trembling. A short clip has less time for it
local function burst(first, last, points) local k = math.min(1, (last - first) / 14); local out = {}; for j = 1, #points, 2 do out[j] = first + math.floor(points[j] * k + 0.5); out[j + 1] = points[j + 1] end; return out end
if part("effects") then for i, c in ipairs(plan) do i = before + i
  local it = seen[i] or error("clip " .. i .. " is not on the timeline")
  if c.slope or c.offset or c.power or c.saturation then
    local w = function(v, d) v = v or { d, d, d }; return ("%.4f %.4f %.4f"):format(v[1], v[2], v[3]) end
    if not it:SetCDL({ NodeIndex = 1, Slope = w(c.slope, 1), Offset = w(c.offset, 0), Power = w(c.power, 1), Saturation = c.saturation or 1 }) then print("clip " .. i .. ": no grade") end
  end
  if c.zoom and not it:SetProperties({ ZoomX = c.zoom, ZoomY = c.zoom }) then print("clip " .. i .. ": no zoom") end
  if c.volume and not (heard[i] and heard[i]:SetProperties({ AudioVolume = c.volume })) then print("clip " .. i .. ": its loudness stays") end
  if c.title or c.fade_in or c.fade_out or c.hit or c.flash or c.tremble or c.spin or c.whip or c.leave or c.pump or c.split or c.negative then
    local comp = fusion(it, "clip " .. i)
    local a = comp:GetAttrs(); local first, last = a.COMPN_RenderStart, a.COMPN_RenderEnd; local out, into = comp:FindTool("MediaOut1"), comp:FindTool("MediaIn1"); local from = into
    if c.hit or c.tremble or c.spin or c.whip or c.leave or c.pump then
      local x = comp:AddTool("Transform", -32768, -32768); x.Input = from.Output; local h, low = (c.hit or 0) + math.abs(c.spin or 0) / 60, c.tremble and 1.03 or 1; local k = burst(first, last, { 0, low + h, 3, low + h * 0.42, 7, low + h * 0.12, 12, low })
      for _, s in ipairs(c.pump or {}) do local at = first + math.floor(s * fps + 0.5); if at > k[#k - 1] and at + 9 <= last then for j, v in ipairs({ -1, low, 0, low + 0.07, 3, low + 0.03, 9, low }) do k[#k + 1] = j % 2 == 1 and at + v or v end end end
      if last - first > 30 and last > k[#k - 1] then k[#k + 1] = last; k[#k + 1] = low + 0.02 end; run(comp, x, "Size", k)
      if c.spin or c.whip or c.leave then x.Edges = 3; x.MotionBlur = 1; x.Quality = 9; x.ShutterAngle = 300 end -- what comes in from outside the picture is its own reflection, and it is blurred by the movement
      if c.whip or c.leave then
        local way = comp:Path({}); x.Center = way; local w, a = c.whip or 0, c.leave or 0; local q = burst(first, last, { 0, 0.75 * w, 2, 0.34 * w, 5, 0.07 * w, 9, 0 }); if a ~= 0 then local b = math.max(q[#q - 1] + 1, last - 5); q[#q + 1] = b; q[#q + 1] = 0; if last > b then q[#q + 1] = last; q[#q + 1] = -0.45 * a end end
        for j = 1, #q, 2 do x.Center[q[j]] = { 0.5 + q[j + 1], 0.5 } end
      end
      if c.spin then run(comp, x, "Angle", burst(first, last, { 0, c.spin, 3, c.spin * 0.3, 6, -c.spin * 0.05, 10, 0 }))
      elseif c.tremble then run(comp, x, "Angle", burst(first, last, { 0, 0, 2, 0.8 * c.tremble, 4, -0.7 * c.tremble, 6, 0.5 * c.tremble, 8, -0.35 * c.tremble, 11, 0.2 * c.tremble, 14, 0 })) end; from = x
    end
    if c.split then -- red and blue go apart and come back together. Not with the tool's own ProcessRed: Resolve 21.2.2 waits for such a frame without end
      local plain = from
      for n, one in ipairs({ { 0.05, 0, 6, 7 }, { -0.035, 5, 6, 2 } }) do local far = one[1]; local x = comp:AddTool("Transform", -32768, -32768); x.Input = plain.Output; x.Edges = 3
        run(comp, x, "Size", burst(first, last, { 0, 1 + far * c.split, 3, 1 + far * 0.7 * c.split, 6, 1 + far * 0.25 * c.split, 11, 1 })); run(comp, x, "Angle", burst(first, last, { 0, far * 40 * c.split, 4, -far * 15 * c.split, 9, 0 }))
        local b = comp:AddTool("ChannelBoolean", -32768, -32768); b.Background = from.Output; b.Foreground = x.Output; b.ToRed = one[2]; b.ToGreen = one[3]; b.ToBlue = one[4]; b.ToAlpha = 8; from = b end
    end
    if c.negative then local b = comp:AddTool("BrightnessContrast", -32768, -32768); b.Input = from.Output; local n = first + math.max(math.floor(c.negative * fps + 0.5), 1); run(comp, b, "Gain", { first, -1, n - 1, -1, n, 1 }); run(comp, b, "Brightness", { first, 1, n - 1, 1, n, 0 }); b.ClipBlack = 1; b.ClipWhite = 1; from = b end
    if c.flash then local b = comp:AddTool("BrightnessContrast", -32768, -32768); b.Input = from.Output; run(comp, b, "Gain", burst(first, last, { 0, 1 + 2.4 * c.flash, 2, 1 + 1.1 * c.flash, 5, 1 + 0.3 * c.flash, 9, 1 })); from = b end
    if c.title then
      local s = comp:AddTool("TextPlus", -32768, -32768); local over = comp:AddTool("Merge", -32768, -32768); s.StyledText = c.title; s.Font = "Bahnschrift"; s.Style = "SemiBold"; s.Size = c.size or 0.06; s.CharacterSpacing = 1.25; s.Center = { 0.5, c.up or 0.5 }; s.Width = tonumber(W); s.Height = tonumber(H); s.UseFrameFormatSettings = 0
      over.Background = from.Output; over.Foreground = s.Output; show(comp, over, first, last); from = over
    end
    if c.fade_in or c.fade_out then
      local b = comp:AddTool("BrightnessContrast", -32768, -32768); b.Input = from.Output; local k = {}; if c.fade_in then k = { first, 0, first + math.floor(c.fade_in * fps), 1 } end
      if c.fade_out then k[#k + 1] = last - math.floor(c.fade_out * fps); k[#k + 1] = 1; k[#k + 1] = last; k[#k + 1] = 0 end; run(comp, b, "Gain", k); from = b
    end
    out.Input = from.Output
  end
end end
-- see-through pictures on the second track, each over its clip or for picture_for seconds: they come, grow a little and go. slam: they fall into their place on the cut
local free = 0; if t:GetTrackCount("video") > 1 then for _, it in ipairs(t:GetItemListInTrack("video", 2) or {}) do free = math.max(free, it:GetEnd()) end end -- the end of the last picture
if part("pictures") then for i, c in ipairs(plan) do i = before + i; if c.picture then
  if t:GetTrackCount("video") < 2 then t:AddTrack("video") end; local under = seen[i]; local long = c.picture_for and math.floor(c.picture_for * fps + 0.5) or under:GetEnd() - under:GetStart(); if under:GetStart() < free then error("picture " .. i .. " is too close to the one before. Resolve gives every picture 5 s: the next one has to come later than that, or both have to be films with transparency (.mov, ProRes 4444)") end
  local l = append({ mediaPoolItem = clip(c.picture), startFrame = 0, endFrame = long, mediaType = 1, trackIndex = 2, recordFrame = under:GetStart() }) or error("picture " .. i .. " was refused"); l = { l }; free = l[1]:GetEnd()
  local comp = fusion(l[1], "picture " .. i); local first = comp:GetAttrs().COMPN_RenderStart; local last = first + math.min(long, l[1]:GetEnd() - l[1]:GetStart()) - 1 -- Resolve gives every picture 5 s: it goes with its time or with its own end, whichever comes first
  local back, over = comp:AddTool("Background", -32768, -32768), comp:AddTool("Merge", -32768, -32768)
  back.UseFrameFormatSettings = 0; back.Width = tonumber(W); back.Height = tonumber(H); back.TopLeftAlpha = 0; over.Background = back.Output; over.Foreground = comp:FindTool("MediaIn1").Output; comp:FindTool("MediaOut1").Input = over.Output
  if c.slam then run(comp, over, "Blend", { first, 0, first + 2, 1, last - 4, 1, last, 0 }); run(comp, over, "Size", { first, 1.8, first + 3, 1.13, first + 6, 1, last, 1.03 }) else show(comp, over, first, last); run(comp, over, "Size", { first, 1, last, 1.03 }) end
  print("picture", l[1]:GetStart() - t:GetStartFrame() .. "-" .. l[1]:GetEnd() - t:GetStartFrame(), l[1]:GetName())
end end end
if music and part("end") then
  local m = clip(music); t:AddTrack("audio", "stereo"); local n = t:GetTrackCount("audio"); local long = t:GetEndFrame() - t:GetStartFrame(); local l = { append({ mediaPoolItem = m, startFrame = 0, endFrame = long, mediaType = 2, trackIndex = n, recordFrame = t:GetStartFrame() }) }; print("music", l[1] and "on the track " .. n or "was refused"); if level and l[1] and not l[1]:SetProperties({ AudioVolume = level }) then print("the music stays as loud as it is") end
end
if part("end") then pm:SaveProject(); print("timeline " .. name, ("%.2f s"):format((t:GetEndFrame() - t:GetStartFrame()) / fps)) end
