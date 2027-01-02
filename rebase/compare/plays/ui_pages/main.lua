-- For ui_pages.play: pages of the game's own interface, one after another with every key Q
local list = {
	{ "SplitScreen/SplitscreenMenus/SS_01_main_menu", nil, "menu_in" },
	{ "SinglePlayer/Pause/PauseMenu", "Text.PauseMenu_Resume" },
	{ "Online/Online/Competitive_Lobby" },
	{ "FrontEnd/Main/ChapterSelect" },
	{ "SplitScreen/SplitscreenMenus/SS_06_end_stat_tanner_win" },
}
local at = 0
redsf.on("key", function(e)
	if e.name == "Q" then
		at = at % #list + 1
		redsf.set("ui.away", "page")
		redsf.set("ui.page", "page", list[at][1])
		if list[at][3] then redsf.set("ui.play", "page", list[at][3], 0) end
		if list[at][2] then
			redsf.set("ui.touch", "page.go", "page", list[at][2])
			redsf.set("ui.hold", 1)
		end
	elseif e.name == "S" then -- the same page small, in another colour, its words changed
		redsf.set("ui.place", "page", 60, 60, 0.5)
		redsf.set("ui.colour", "page", 1, 0.6, 0.3, 1)
		redsf.set("ui.say", "page", "Text.PauseMenu_Resume", "WORDS OF A MOD")
	end
end)
redsf.on("ui.over", function(e) redsf.set("car.paint", e.name == "page.go" and 1 or 0) end)
redsf.on("ui.button", function() redsf.set("boost.points", 0) end)
