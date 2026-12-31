-- Capture the game's HUD calls without changing their timing or callbacks.
local prompts, flags = {}, {}
local installed = false
local names = {
  prompt_primary = "iPrompt_Primary_Display",
  prompt_secondary = "iPrompt_Secondary_Display",
  middle_prompt = "iPrompt_Middle",
  tutorial_textbox = "iTutorial_Panel",
  tutorial_string_1 = "iTutorial_Panel",
  tutorial_string_2 = "iTutorial_Panel",
  tutorial_string_3 = "iTutorial_Panel"
}
local function install()
  local menus = feedbackSystem and feedbackSystem.menusMaster
  if installed or not menus or type(menus.currentHUDSetTextVariable) ~= "function"
      or type(menus.currentHUDSetVariable) ~= "function" then return end
  local setText, setFlag = menus.currentHUDSetTextVariable, menus.currentHUDSetVariable
  menus.currentHUDSetTextVariable = function(variable, text, value, ...)
    if names[variable] then
      if type(text) == "string" and text ~= "" then
        prompts[variable] = {text, type(value) == "number" and value or nil}
      else
        prompts[variable] = nil
      end
    end
    return setText(variable, text, value, ...)
  end
  menus.currentHUDSetVariable = function(variable, state, ...)
    flags[variable] = state
    if variable == "iTutorial_Panel" and (not state or state == 0 or state == 9) then
      prompts.tutorial_textbox, prompts.tutorial_string_1 = nil, nil
      prompts.tutorial_string_2, prompts.tutorial_string_3 = nil, nil
    end
    return setFlag(variable, state, ...)
  end
  installed = true
end
local tick = world.tick
function world.tick()
  install()
  local result = tick()
  install()
  return result
end
function mission_hud_prompts()
  local dare = native_dare_hud and native_dare_hud()
  if dare then return dare end
  local result = {}
  for _, name in ipairs({"tutorial_textbox", "tutorial_string_1", "tutorial_string_2",
      "tutorial_string_3", "prompt_primary", "prompt_secondary", "middle_prompt"}) do
    local p, flag = prompts[name], flags[names[name]]
    if p and flag and flag ~= 0 and flag ~= 9 then result[#result+1] = p end
  end
  return result
end
