// The in-game menu ([Menu] Key, Insert by default; docs/postfx.md, "Menu"): every effect on and
// off with its strength, one effect alone (SOLO), the helper's debug views (PREVIEW), everything
// off and back, and the NR level ("DLSS strength") of OptiScaler.ini beside the helper.
//  - Keys, while the game's window is in front: Insert opens and closes (Escape closes), up and
//    down choose a row, left and right change its strength or choice, Enter turns it on or off or
//    applies it. While the menu is open the game gets no key presses: DirectInput's
//    GetDeviceState and GetDeviceData are detoured (every keyboard's state reads as all up, its
//    buffer keeps only releases), until the menu's keys are let go after it closes.
//  - The NR level is written to OptiScaler.ini (a copy of it first, once a session, in
//    _backup\menu-<time>\ beside it, with undo.ps1) and the helper starts again (dlss5_bridge.inl,
//    D5RequestHelperRestart): OptiScaler reads its ini only at its start. Frames go without FSR
//    and post-FX for the second or two that takes.
//  - SAVE TO INI writes the switches and strengths of [PostFX] and [Sharpen] Strength to
//    dsf_enhanced.ini (a copy first, in _backup\menu-<time>\). The Enable keys stay as they are.
//  - Drawn at Present over the finished frame: the menu is drawn on the CPU (menu_model.h) into a
//    system-memory surface when its text changes, sent to a render target, and copied onto the
//    back buffer with StretchRect every frame.
// Every change and, when the menu closes, all its values go to the log ("Menu: ...").

int g_menu_vk = 0;
char g_menu_key_name[16] = {};
bool g_menu_polish = false;
char g_menu_ini_path[MAX_PATH] = {};
char g_menu_nr_ini[MAX_PATH] = {};   // OptiScaler.ini beside the helper
bool g_menu_open = false;
bool g_menu_show_status = false;     // [Menu] Status: what is on, in the corner, while the menu is closed
std::string g_menu_nr_short;         // the NR values in short (menu::NrShort), for the status
volatile LONG g_menu_block = 0;      // the game gets no key presses
int g_menu_selected = 0;             // index into MenuRows()
const char* menu::Texts::*g_menu_status = nullptr;   // a line under the rows for a while
DWORD g_menu_status_at = 0;
constexpr DWORD kMenuStatusMs = 3000;

static_assert(menu::kPreviewCount == kPfxDebugCount, "PREVIEW names the helper's debug views");
static_assert(menu::kSoloCount == PFX_SOLO_COUNT, "SOLO names postfx.inl's PfxSolo");

// ---------------------------------------------------------------------------------------
// What the menu changes, all of it (UNDO, everything off).

struct MenuState
{
    bool aa, postfx, ao, relief, gi, ssr, shafts, contact, sun_relief, windows, textures, grain, sharpen, tonemap;
    float ao_s, relief_s, gi_s, ssr_s, shafts_s, contact_s, grain_s, sharpen_stops;
    int preview, solo;
};

MenuState MenuCapture()
{
    return {g_dlaa_on, g_postfx_on, g_postfx_ao, g_postfx_relief_on, g_postfx_gi, g_postfx_ssr, g_postfx_shafts, g_postfx_contact,
        g_postfx_sun_relief, g_wp_on, g_tex_hd_on, g_grain_on, g_sharpen_on, g_tm_on, g_postfx_ao_params[0], g_postfx_relief[0], g_postfx_gi_params[0],
        g_postfx_ssr_params[0], g_postfx_shafts_params[0], g_postfx_contact_params[0], g_grain_removal, g_sharpen_stops, g_postfx_debug, g_postfx_solo};
}

void MenuApply(const MenuState& s)
{
    g_dlaa_on = s.aa;
    g_postfx_on = s.postfx;
    g_postfx_ao = s.ao;
    g_postfx_relief_on = s.relief;
    g_postfx_gi = s.gi;
    g_postfx_ssr = s.ssr;
    g_postfx_shafts = s.shafts;
    g_postfx_contact = s.contact;
    g_postfx_sun_relief = s.sun_relief;
    g_wp_on = s.windows;
    g_tex_hd_on = s.textures;
    g_grain_on = s.grain;
    g_sharpen_on = s.sharpen;
    g_tm_on = s.tonemap;
    g_postfx_ao_params[0] = s.ao_s;
    g_postfx_relief[0] = s.relief_s;
    g_postfx_gi_params[0] = s.gi_s;
    g_postfx_ssr_params[0] = s.ssr_s;
    g_postfx_shafts_params[0] = s.shafts_s;
    g_postfx_contact_params[0] = s.contact_s;
    g_grain_removal = s.grain_s;
    g_sharpen_stops = s.sharpen_stops;
    g_postfx_debug = s.preview;
    g_postfx_solo = s.solo;
}

MenuState g_menu_start = {};        // as the session started
MenuState g_menu_before_off = {};   // EVERYTHING off: what to bring back
bool g_menu_have_before_off = false;

// ---------------------------------------------------------------------------------------
// The rows.

struct MenuStrength
{
    int row;
    bool* on;
    float* value;
    float low, high, step;
    const char* section;     // for SAVE TO INI
    const char* key_on;      // [PostFX], (nullptr: off is saved as strength 0, or not at all outside [PostFX])
    const char* key_value;
};

const MenuStrength kMenuStrengths[] = {
    {menu::ROW_AO, &g_postfx_ao, &g_postfx_ao_params[0], 0.0f, 2.0f, 0.1f, "PostFX", "AO", "AOStrength"},
    {menu::ROW_RELIEF, &g_postfx_relief_on, &g_postfx_relief[0], 0.0f, 2.0f, 0.1f, "PostFX", nullptr, "Relief"},
    {menu::ROW_GI, &g_postfx_gi, &g_postfx_gi_params[0], 0.0f, 4.0f, 0.1f, "PostFX", "GI", "GIStrength"},
    {menu::ROW_SSR, &g_postfx_ssr, &g_postfx_ssr_params[0], 0.0f, 1.0f, 0.05f, "PostFX", "SSR", "SSRStrength"},
    {menu::ROW_SHAFTS, &g_postfx_shafts, &g_postfx_shafts_params[0], 0.0f, 2.0f, 0.05f, "PostFX", "SunShafts", "SunShaftsStrength"},
    {menu::ROW_CONTACT, &g_postfx_contact, &g_postfx_contact_params[0], 0.0f, 1.0f, 0.05f, "PostFX", "ContactShadows", "ContactStrength"},
    {menu::ROW_GRAIN, &g_grain_on, &g_grain_removal, 0.0f, 1.0f, 0.1f, "Grain", nullptr, "Removal"},
};

const MenuStrength* MenuStrengthOf(int row)
{
    for (const MenuStrength& s : kMenuStrengths) {
        if (s.row == row) {
            return &s;
        }
    }
    return nullptr;
}

// A row's on/off switch.
bool* MenuSwitchOf(int row)
{
    if (const MenuStrength* s = MenuStrengthOf(row)) {
        return s->on;
    }
    switch (row) {
    case menu::ROW_AA:
        return &g_dlaa_on;
    case menu::ROW_POSTFX:
        return &g_postfx_on;
    case menu::ROW_SUN_RELIEF:
        return &g_postfx_sun_relief;
    case menu::ROW_WINDOWS:
        return &g_wp_on;
    case menu::ROW_TEXTURES:
        return &g_tex_hd_on;
    case menu::ROW_SHARPEN:
        return &g_sharpen_on;
    case menu::ROW_TONEMAP:
        return &g_tm_on;
    case menu::ROW_STATUS:
        return &g_menu_show_status;
    default:
        return nullptr;
    }
}

// EVERYTHING: the switches it turns, those the session has.
bool* const kMenuMainSwitches[] = {&g_dlaa_on, &g_postfx_on, &g_sharpen_on, &g_wp_on, &g_tex_hd_on, &g_grain_on, &g_tm_on};
const bool* const kMenuMainEnables[] = {&g_dlaa_enable, &g_postfx_enable, &g_sharpen_enable, &g_wp_enable, &g_tex_hd_enable, &g_grain_enable, &g_tm_enable};

bool MenuAllOn()
{
    for (size_t i = 0; i < sizeof(kMenuMainSwitches) / sizeof(kMenuMainSwitches[0]); ++i) {
        if (*kMenuMainEnables[i] && *kMenuMainSwitches[i]) {
            return true;
        }
    }
    return false;
}

std::vector<int> MenuRows()
{
    std::vector<int> rows;
    for (int row = 0; row < menu::ROW_COUNT; ++row) {
        if (row != menu::ROW_TONEMAP || g_tm_enable) {
            rows.push_back(row);
        }
    }
    return rows;
}

// NR level: what OptiScaler.ini has (-1 values of no level, -2 no file or a key missing), what is
// chosen, and the helper's restart.
int g_menu_nr_applied = -2;
int g_menu_nr_pending = -2;
enum MenuNrStep : int
{
    MENU_NR_IDLE,
    MENU_NR_WANT_RESTART,   // the ini is written; the bridge restarts the helper once it can
    MENU_NR_RESTARTING,
    MENU_NR_FAILED,
};
MenuNrStep g_menu_nr_step = MENU_NR_IDLE;
DWORD g_menu_nr_started = 0;
bool g_menu_nr_backed_up = false;
bool g_menu_ini_backed_up = false;

bool D5RequestHelperRestart();   // dlss5_bridge.inl

bool MenuRowAvailable(int row)
{
    switch (row) {
    case menu::ROW_AA:
        return g_dlaa_enable;
    case menu::ROW_NR:
        return g_dlaa_enable && g_d5_helper && g_menu_nr_applied != -2;
    case menu::ROW_WINDOWS:
        return g_wp_enable;
    case menu::ROW_TEXTURES:
        return g_tex_hd_enable;
    case menu::ROW_GRAIN:
        return g_grain_enable;
    case menu::ROW_SHARPEN:
        return g_sharpen_enable;
    case menu::ROW_TONEMAP:
        return g_tm_enable;
    case menu::ROW_ALL:
    case menu::ROW_STATUS:
    case menu::ROW_SAVE:
    case menu::ROW_UNDO:
        return true;
    default:
        return g_postfx_enable;   // the post-FX rows, PREVIEW and SOLO
    }
}

// The helper is connected and has no sun: no shafts and no contact shadows.
bool MenuNoSun(int row)
{
    return (row == menu::ROW_SHAFTS || row == menu::ROW_CONTACT) && g_d5_bridge_state == D5_BRIDGE_READY && g_d5_helper_caps != 0 &&
        !PfxHelperHasSun();
}

int MenuSharpenPercent()
{
    return static_cast<int>(std::lround(std::exp2(-static_cast<double>(g_sharpen_stops)) * 100.0));
}

// A row's value as the menu shows it, and its colour.
std::string MenuValueText(int row, const menu::Texts& t, std::uint32_t* colour)
{
    std::uint32_t unused = 0;
    colour = colour != nullptr ? colour : &unused;
    *colour = menu::kWhite;
    if (!MenuRowAvailable(row)) {
        *colour = menu::kGrey;
        return row == menu::ROW_NR && g_dlaa_enable && g_d5_helper ? t.no_file : t.unavailable;
    }
    char text[64] = {};
    const auto on_off = [&](bool on) {
        *colour = on ? menu::kOn : menu::kOff;
        return std::string(on ? t.on : t.off);
    };
    switch (row) {
    case menu::ROW_ALL:
        return on_off(MenuAllOn());
    case menu::ROW_NR: {
        if (g_menu_nr_step == MENU_NR_WANT_RESTART || g_menu_nr_step == MENU_NR_RESTARTING) {
            *colour = menu::kYellow;
            return t.restarting;
        }
        if (g_menu_nr_step == MENU_NR_FAILED) {
            *colour = menu::kOff;
            return t.restart_failed;
        }
        const char* name = g_menu_nr_pending >= 0 ? t.nr[g_menu_nr_pending] : t.custom;
        if (g_menu_nr_pending != g_menu_nr_applied) {
            *colour = menu::kYellow;
            std::snprintf(text, sizeof(text), "< %s >  %s", name, t.apply);
        } else {
            *colour = g_menu_nr_applied == 0 ? menu::kOff : menu::kOn;
            std::snprintf(text, sizeof(text), "< %s >", name);
        }
        return text;
    }
    case menu::ROW_SHARPEN:
        std::snprintf(text, sizeof(text), "%-3s %d%%", g_sharpen_on ? t.on : t.off, MenuSharpenPercent());
        *colour = g_sharpen_on ? menu::kOn : menu::kOff;
        return text;
    case menu::ROW_PREVIEW:
        *colour = g_postfx_debug != 0 ? menu::kYellow : menu::kWhite;
        std::snprintf(text, sizeof(text), "< %s >", t.preview[ClampInt(g_postfx_debug, 0, menu::kPreviewCount - 1)]);
        return text;
    case menu::ROW_SOLO:
        *colour = g_postfx_solo != 0 ? menu::kYellow : menu::kWhite;
        std::snprintf(text, sizeof(text), "< %s >", t.solo[ClampInt(g_postfx_solo, 0, menu::kSoloCount - 1)]);
        return text;
    case menu::ROW_SAVE:
    case menu::ROW_UNDO:
        *colour = menu::kGrey;
        return t.run;
    default:
        break;
    }
    if (MenuNoSun(row)) {
        *colour = menu::kGrey;
        return t.no_sun;
    }
    if (const MenuStrength* s = MenuStrengthOf(row)) {
        std::snprintf(text, sizeof(text), "%-3s %.2f", *s->on ? t.on : t.off, static_cast<double>(*s->value));
        *colour = *s->on ? menu::kOn : menu::kOff;
        return text;
    }
    bool* on = MenuSwitchOf(row);
    return on != nullptr ? on_off(*on) : std::string();
}

void MenuLogRow(int row)
{
    Log("Menu: %s %s", menu::kTextsEn.row[row], MenuValueText(row, menu::kTextsEn, nullptr).c_str());
}

void MenuLogSummary(const char* when)
{
    std::string all;
    for (int row : MenuRows()) {
        if (row == menu::ROW_SAVE || row == menu::ROW_UNDO) {
            continue;
        }
        all += all.empty() ? "" : ", ";
        all += menu::kTextsEn.row[row];
        all += " ";
        all += MenuValueText(row, menu::kTextsEn, nullptr);
    }
    Log("Menu: %s: %s", when, all.c_str());
}

void MenuSetStatus(const char* menu::Texts::*status)
{
    g_menu_status = status;
    g_menu_status_at = GetTickCount();
}

// ---------------------------------------------------------------------------------------
// Files: read whole, a copy in _backup\menu-<time>\ beside the file (with undo.ps1), written
// through a temporary file.

bool MenuReadFile(const char* path, std::string* text)
{
    FILE* file = std::fopen(path, "rb");
    if (file == nullptr) {
        return false;
    }
    text->clear();
    char buffer[16384];
    size_t n = 0;
    while ((n = std::fread(buffer, 1, sizeof(buffer), file)) > 0) {
        text->append(buffer, n);
    }
    const bool ok = std::ferror(file) == 0;
    std::fclose(file);
    return ok;
}

bool MenuWriteFile(const char* path, const std::string& text)
{
    char temp[MAX_PATH + 16] = {};
    std::snprintf(temp, sizeof(temp), "%s.menu-tmp", path);
    FILE* file = std::fopen(temp, "wb");
    if (file == nullptr) {
        return false;
    }
    const bool written = std::fwrite(text.data(), 1, text.size(), file) == text.size();
    const bool closed = std::fclose(file) == 0;
    if (!written || !closed || !MoveFileExA(temp, path, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) {
        Log("Menu: could not write %s (error %lu)", path, GetLastError());
        DeleteFileA(temp);
        return false;
    }
    return true;
}

bool MenuBackup(const char* path)
{
    char dir[MAX_PATH] = {};
    std::snprintf(dir, sizeof(dir), "%s", path);
    char* slash = std::strrchr(dir, '\\');
    if (slash == nullptr) {
        return false;
    }
    const std::string name = slash + 1;
    *slash = '\0';
    SYSTEMTIME now = {};
    GetLocalTime(&now);
    char backup[MAX_PATH] = {};
    std::snprintf(backup, sizeof(backup), "%s\\_backup", dir);
    CreateDirectoryA(backup, nullptr);
    std::snprintf(backup, sizeof(backup), "%s\\_backup\\menu-%04u-%02u-%02u-%02u%02u%02u", dir, now.wYear, now.wMonth, now.wDay, now.wHour,
        now.wMinute, now.wSecond);
    CreateDirectoryA(backup, nullptr);
    const std::string copy = std::string(backup) + "\\" + name;
    if (!CopyFileA(path, copy.c_str(), TRUE)) {
        Log("Menu: could not copy %s to %s (error %lu); not changing it", path, copy.c_str(), GetLastError());
        return false;
    }
    const std::string undo = "# Puts back " + name + " as it was before the in-game menu changed it.\r\nCopy-Item -LiteralPath (Join-Path $PSScriptRoot '" +
        name + "') -Destination '" + path + "' -Force\r\n";
    MenuWriteFile((std::string(backup) + "\\undo.ps1").c_str(), undo);
    Log("Menu: copy of %s in %s", path, backup);
    return true;
}

// SAVE TO INI.
bool MenuSaveIni()
{
    std::string text;
    if (!MenuReadFile(g_menu_ini_path, &text)) {
        Log("Menu: could not read %s", g_menu_ini_path);
        return false;
    }
    if (!g_menu_ini_backed_up && !(g_menu_ini_backed_up = MenuBackup(g_menu_ini_path))) {
        return false;
    }
    for (const MenuStrength& s : kMenuStrengths) {
        if (s.key_on != nullptr) {
            menu::IniSet(&text, s.section, s.key_on, *s.on ? "1" : "0");
            menu::IniSet(&text, s.section, s.key_value, menu::FormatNumber(*s.value));
        } else if (s.row == menu::ROW_GRAIN) {
            menu::IniSet(&text, s.section, s.key_value, menu::FormatNumber(*s.value));
        } else {
            menu::IniSet(&text, s.section, s.key_value, menu::FormatNumber(*s.on ? *s.value : 0.0f));
        }
    }
    menu::IniSet(&text, "PostFX", "SunRelief", g_postfx_sun_relief ? "1" : "0");
    menu::IniSet(&text, "Sharpen", "Strength", menu::FormatNumber(g_sharpen_stops));
    menu::IniSet(&text, "Menu", "Status", g_menu_show_status ? "1" : "0");
    if (!MenuWriteFile(g_menu_ini_path, text)) {
        return false;
    }
    MenuLogSummary("saved to dsf_enhanced.ini");
    return true;
}

// Enter on the NR row: the chosen level into OptiScaler.ini, then the helper's restart.
void MenuNrApply()
{
    if (g_menu_nr_pending < 0 || g_menu_nr_pending == g_menu_nr_applied || g_menu_nr_step == MENU_NR_WANT_RESTART ||
        g_menu_nr_step == MENU_NR_RESTARTING) {
        return;
    }
    std::string text;
    if (!MenuReadFile(g_menu_nr_ini, &text) || (!g_menu_nr_backed_up && !(g_menu_nr_backed_up = MenuBackup(g_menu_nr_ini)))) {
        MenuSetStatus(&menu::Texts::save_failed);
        return;
    }
    menu::NrApply(&text, g_menu_nr_pending);
    if (menu::NrLevelOf(text) != g_menu_nr_pending || !MenuWriteFile(g_menu_nr_ini, text)) {
        Log("Menu: NR level %d not written to %s", g_menu_nr_pending, g_menu_nr_ini);
        MenuSetStatus(&menu::Texts::save_failed);
        return;
    }
    Log("Menu: NR level %d (%s) written to %s; the helper starts again", g_menu_nr_pending, menu::kTextsEn.nr[g_menu_nr_pending], g_menu_nr_ini);
    g_menu_nr_applied = g_menu_nr_pending;
    g_menu_nr_short = menu::NrShort(text);
    g_menu_nr_step = MENU_NR_WANT_RESTART;
    g_menu_nr_started = GetTickCount();
}

// Every frame, open or not: the helper's restart.
void MenuNrTick()
{
    const LONG bridge = g_d5_bridge_state;
    if (g_menu_nr_step == MENU_NR_WANT_RESTART) {
        if (bridge == D5_BRIDGE_OFF) {
            g_menu_nr_step = MENU_NR_IDLE;   // not started yet: it reads the new ini when it does
        } else if (bridge == D5_BRIDGE_FAILED) {
            g_menu_nr_step = MENU_NR_FAILED;
        } else if (D5RequestHelperRestart()) {
            g_menu_nr_step = MENU_NR_RESTARTING;
        }
        return;
    }
    if (g_menu_nr_step != MENU_NR_RESTARTING) {
        return;
    }
    const D5Feature& aa = g_d5_features[D5AaFeature()];
    if (bridge == D5_BRIDGE_FAILED || (bridge == D5_BRIDGE_READY && aa.state == D5_FEATURE_OFF)) {
        g_menu_nr_step = MENU_NR_FAILED;
        Log("Menu: the helper did not come back after the NR change (see above)");
    } else if (bridge == D5_BRIDGE_READY && (aa.state == D5_FEATURE_RUNNING || !g_dlaa_on)) {
        g_menu_nr_step = MENU_NR_IDLE;
        Log("Menu: NR level %d running, %lu ms after Enter", g_menu_nr_applied, GetTickCount() - g_menu_nr_started);
    }
}

// ---------------------------------------------------------------------------------------
// Acting on a row: dir -1 left, +1 right, 0 Enter.

float MenuStep(float value, float step, int dir, float low, float high)
{
    const float stepped = std::round(value / step + static_cast<float>(dir)) * step;
    return std::max(low, std::min(high, stepped));
}

void MenuAct(int row, int dir)
{
    if (!MenuRowAvailable(row)) {
        return;
    }
    switch (row) {
    case menu::ROW_ALL:
        if (MenuAllOn()) {
            g_menu_before_off = MenuCapture();
            g_menu_have_before_off = true;
            for (bool* on : kMenuMainSwitches) {
                *on = false;
            }
        } else if (g_menu_have_before_off) {
            // Only the main switches come back; what was set meanwhile stays.
            g_dlaa_on = g_menu_before_off.aa;
            g_postfx_on = g_menu_before_off.postfx;
            g_sharpen_on = g_menu_before_off.sharpen;
            g_wp_on = g_menu_before_off.windows;
            g_tex_hd_on = g_menu_before_off.textures;
            g_grain_on = g_menu_before_off.grain;
            g_tm_on = g_menu_before_off.tonemap;
        } else {
            for (bool* on : kMenuMainSwitches) {
                *on = true;
            }
        }
        break;
    case menu::ROW_NR:
        if (dir == 0) {
            MenuNrApply();
            return;
        }
        g_menu_nr_pending = g_menu_nr_pending < 0 ? 0 : ClampInt(g_menu_nr_pending + dir, 0, menu::kNrLevelCount - 1);
        if (g_menu_nr_step == MENU_NR_FAILED) {
            g_menu_nr_step = MENU_NR_IDLE;
        }
        return;   // not applied yet: nothing to log
    case menu::ROW_SHARPEN:
        if (dir == 0) {
            g_sharpen_on = !g_sharpen_on;
        } else {
            g_sharpen_stops = MenuStep(g_sharpen_stops, 0.25f, -dir, 0.0f, 2.0f);   // right: stronger, fewer stops
        }
        break;
    case menu::ROW_PREVIEW:
        g_postfx_debug = dir == 0 ? 0 : (g_postfx_debug + dir + kPfxDebugCount) % kPfxDebugCount;
        break;
    case menu::ROW_SOLO:
        g_postfx_solo = dir == 0 ? 0 : (g_postfx_solo + dir + PFX_SOLO_COUNT) % PFX_SOLO_COUNT;
        break;
    case menu::ROW_SAVE:
        if (dir == 0) {
            MenuSetStatus(MenuSaveIni() ? &menu::Texts::saved : &menu::Texts::save_failed);
        }
        return;
    case menu::ROW_UNDO:
        if (dir == 0) {
            MenuApply(g_menu_start);
            g_menu_nr_pending = g_menu_nr_applied;
            g_menu_have_before_off = false;
            MenuSetStatus(&menu::Texts::undone);
            MenuLogSummary("changes undone");
        }
        return;
    default:
        if (const MenuStrength* s = MenuStrengthOf(row)) {
            if (dir == 0) {
                *s->on = !*s->on;
            } else {
                *s->value = MenuStep(*s->value, s->step, dir, s->low, s->high);
            }
        } else if (bool* on = MenuSwitchOf(row)) {
            *on = !*on;
        }
        break;
    }
    MenuLogRow(row);
}

// ---------------------------------------------------------------------------------------
// Keys.

enum MenuKeyId : int
{
    MENU_KEY_OPEN = 0,
    MENU_KEY_ESCAPE,
    MENU_KEY_UP,
    MENU_KEY_DOWN,
    MENU_KEY_LEFT,
    MENU_KEY_RIGHT,
    MENU_KEY_ENTER,
    MENU_KEY_COUNT,
};

struct MenuKey
{
    int vk;
    bool repeats;
    bool down;
    DWORD next_repeat;
};

MenuKey g_menu_keys[MENU_KEY_COUNT] = {
    {0, false}, {VK_ESCAPE, false}, {VK_UP, true}, {VK_DOWN, true}, {VK_LEFT, true}, {VK_RIGHT, true}, {VK_RETURN, false}};

// The press, and while held, again after 0.4 s and every 70 ms.
bool MenuKeyFires(MenuKey& key, DWORD now)
{
    const bool down = (GetAsyncKeyState(key.vk) & 0x8000) != 0;
    bool fire = false;
    if (down && !key.down) {
        fire = true;
        key.next_repeat = now + 400;
    } else if (down && key.repeats && static_cast<LONG>(now - key.next_repeat) >= 0) {
        fire = true;
        key.next_repeat = now + 70;
    }
    key.down = down;
    return fire;
}

// ---------------------------------------------------------------------------------------
// DirectInput: the game reads the keyboard through it, so the arrows would also steer.

using MenuDiStateFn = HRESULT(STDMETHODCALLTYPE*)(IUnknown*, DWORD, LPVOID);
using MenuDiDataFn = HRESULT(STDMETHODCALLTYPE*)(IUnknown*, DWORD, LPDIDEVICEOBJECTDATA, LPDWORD, DWORD);
MenuDiStateFn g_menu_di_state[2] = {};   // A, W
MenuDiDataFn g_menu_di_data[2] = {};

// GetDeviceData doesn't say what the device is: asked once per device.
struct MenuDiDevice
{
    IUnknown* device;
    bool keyboard;
};
SRWLOCK g_menu_di_lock = SRWLOCK_INIT;
MenuDiDevice g_menu_di_devices[32] = {};
int g_menu_di_device_count = 0;

bool MenuDiIsKeyboard(IUnknown* device)
{
    AcquireSRWLockShared(&g_menu_di_lock);
    for (int i = 0; i < g_menu_di_device_count; ++i) {
        if (g_menu_di_devices[i].device == device) {
            const bool keyboard = g_menu_di_devices[i].keyboard;
            ReleaseSRWLockShared(&g_menu_di_lock);
            return keyboard;
        }
    }
    ReleaseSRWLockShared(&g_menu_di_lock);
    DIDEVCAPS caps = {};
    caps.dwSize = sizeof(caps);
    // GetCapabilities is the same in the A and W interfaces.
    const bool keyboard = SUCCEEDED(reinterpret_cast<IDirectInputDevice8A*>(device)->GetCapabilities(&caps)) &&
        GET_DIDEVICE_TYPE(caps.dwDevType) == DI8DEVTYPE_KEYBOARD;
    AcquireSRWLockExclusive(&g_menu_di_lock);
    if (g_menu_di_device_count < static_cast<int>(sizeof(g_menu_di_devices) / sizeof(g_menu_di_devices[0]))) {
        g_menu_di_devices[g_menu_di_device_count++] = {device, keyboard};
    }
    ReleaseSRWLockExclusive(&g_menu_di_lock);
    return keyboard;
}

template <int W>
HRESULT STDMETHODCALLTYPE MenuDiGetDeviceState(IUnknown* self, DWORD size, LPVOID data)
{
    const HRESULT hr = g_menu_di_state[W](self, size, data);
    // 256 bytes: a keyboard's state (a mouse's is 16 or 20, a joystick's 80 or 272).
    if (SUCCEEDED(hr) && g_menu_block != 0 && size == 256 && data != nullptr) {
        std::memset(data, 0, size);
    }
    return hr;
}

template <int W>
HRESULT STDMETHODCALLTYPE MenuDiGetDeviceData(IUnknown* self, DWORD object_size, LPDIDEVICEOBJECTDATA data, LPDWORD count, DWORD flags)
{
    const HRESULT hr = g_menu_di_data[W](self, object_size, data, count, flags);
    if (SUCCEEDED(hr) && g_menu_block != 0 && data != nullptr && count != nullptr && *count > 0 && object_size >= 8 && MenuDiIsKeyboard(self)) {
        auto* bytes = reinterpret_cast<std::uint8_t*>(data);
        DWORD kept = 0;
        for (DWORD i = 0; i < *count; ++i) {
            const auto* event = reinterpret_cast<const DIDEVICEOBJECTDATA*>(bytes + static_cast<size_t>(i) * object_size);
            if ((event->dwData & 0x80) == 0) {   // a release: kept, so no key stays down in the game
                if (kept != i) {
                    std::memmove(bytes + static_cast<size_t>(kept) * object_size, event, object_size);
                }
                ++kept;
            }
        }
        *count = kept;
    }
    return hr;
}

// Once, at the first frame: a keyboard device of our own, A and W, gives the functions to detour.
void MenuHookDirectInput()
{
    static bool done = false;
    if (done) {
        return;
    }
    done = true;
    HMODULE dinput = LoadLibraryA("dinput8.dll");
    using CreateFn = HRESULT(WINAPI*)(HINSTANCE, DWORD, REFIID, LPVOID*, LPUNKNOWN);
    auto create = dinput != nullptr ? reinterpret_cast<CreateFn>(GetProcAddress(dinput, "DirectInput8Create")) : nullptr;
    if (create == nullptr) {
        Log("Menu: no dinput8.dll; the game also gets the menu's keys");
        return;
    }
    const MenuDiStateFn states[2] = {&MenuDiGetDeviceState<0>, &MenuDiGetDeviceState<1>};
    const MenuDiDataFn datas[2] = {&MenuDiGetDeviceData<0>, &MenuDiGetDeviceData<1>};
    for (int w = 0; w < 2; ++w) {
        void* object = nullptr;
        if (FAILED(create(GetModuleHandleA(nullptr), DIRECTINPUT_VERSION, w != 0 ? IID_IDirectInput8W : IID_IDirectInput8A, &object, nullptr)) ||
            object == nullptr) {
            Log("Menu: DirectInput8Create (%s) failed; the game may also get the menu's keys", w != 0 ? "W" : "A");
            continue;
        }
        auto* input = static_cast<IDirectInput8A*>(object);   // CreateDevice is the same in A and W
        IDirectInputDevice8A* device = nullptr;
        if (SUCCEEDED(input->CreateDevice(GUID_SysKeyboard, &device, nullptr)) && device != nullptr) {
            void** vtable = *reinterpret_cast<void***>(device);
            D5Hook(vtable, 9, reinterpret_cast<void*>(states[w]), reinterpret_cast<void**>(&g_menu_di_state[w]),
                w != 0 ? "IDirectInputDevice8W::GetDeviceState" : "IDirectInputDevice8A::GetDeviceState");
            D5Hook(vtable, 10, reinterpret_cast<void*>(datas[w]), reinterpret_cast<void**>(&g_menu_di_data[w]),
                w != 0 ? "IDirectInputDevice8W::GetDeviceData" : "IDirectInputDevice8A::GetDeviceData");
            device->Release();
        }
        input->Release();
    }
}

// ---------------------------------------------------------------------------------------
// Drawing: the menu, and the status while it is closed, each in its own pair of surfaces.

struct MenuSurface
{
    IDirect3DSurface9* sys = nullptr;   // system memory: the CPU's picture
    IDirect3DSurface9* rt = nullptr;    // default pool: StretchRect's source
    int width = 0;
    int height = 0;
    std::string drawn;                  // the text of what rt holds
    bool failed = false;
};

MenuSurface g_menu_surface;
MenuSurface g_status_surface;

void MenuRelease(MenuSurface& m)
{
    D5SafeRelease(m.rt);
    D5SafeRelease(m.sys);
    m.drawn.clear();
}

// Dlss5OnReset (through PfxOnReset): the default pool goes.
void MenuOnReset()
{
    MenuRelease(g_menu_surface);
    MenuRelease(g_status_surface);
}

double g_menu_fps = 0.0;
LARGE_INTEGER g_menu_fps_since = {};
int g_menu_fps_frames = 0;

void MenuFpsTick()
{
    LARGE_INTEGER now = {};
    LARGE_INTEGER frequency = {};
    QueryPerformanceCounter(&now);
    QueryPerformanceFrequency(&frequency);
    if (g_menu_fps_since.QuadPart == 0) {
        g_menu_fps_since = now;
        return;
    }
    ++g_menu_fps_frames;
    const double seconds = static_cast<double>(now.QuadPart - g_menu_fps_since.QuadPart) / static_cast<double>(frequency.QuadPart);
    if (seconds >= 0.5) {
        g_menu_fps = g_menu_fps_frames / seconds;
        g_menu_fps_frames = 0;
        g_menu_fps_since = now;
    }
}

std::vector<menu::Line> MenuLines(const menu::Texts& t)
{
    std::vector<menu::Line> lines;
    char title[96] = {};
    std::snprintf(title, sizeof(title), "%s   %d %s", t.title, static_cast<int>(g_menu_fps + 0.5), t.fps);
    lines.push_back({title, "", menu::kTitle, menu::kTitle});
    const std::vector<int> rows = MenuRows();
    for (size_t i = 0; i < rows.size(); ++i) {
        const int row = rows[i];
        menu::Line line;
        line.left = t.row[row];
        line.right = MenuValueText(row, t, &line.right_colour);
        line.left_colour = MenuRowAvailable(row) ? menu::kWhite : menu::kGrey;
        line.selected = static_cast<int>(i) == g_menu_selected;
        line.gap_before = row == menu::ROW_ALL || row == menu::ROW_POSTFX || row == menu::ROW_WINDOWS || row == menu::ROW_PREVIEW ||
            row == menu::ROW_SAVE;
        lines.push_back(line);
    }
    if (g_menu_status != nullptr && GetTickCount() - g_menu_status_at < kMenuStatusMs) {
        menu::Line status = {t.*g_menu_status, "", menu::kYellow, menu::kYellow};
        status.gap_before = true;
        lines.push_back(status);
    }
    menu::Line hint1 = {t.hint1, "", menu::kGrey, menu::kGrey};
    hint1.gap_before = true;
    lines.push_back(hint1);
    lines.push_back({t.hint2, "", menu::kGrey, menu::kGrey});
    return lines;
}

std::string MenuKeyOf(const std::vector<menu::Line>& lines, int scale)
{
    std::string key = std::to_string(scale);
    char colours[48] = {};
    for (const menu::Line& line : lines) {
        std::snprintf(colours, sizeof(colours), "|%08X%08X%d%d|", line.left_colour, line.right_colour, line.selected ? 1 : 0,
            line.gap_before ? 1 : 0);
        key += line.left + colours + line.right;
    }
    return key;
}

bool MenuUpload(IDirect3DDevice9* device, MenuSurface& m, const menu::Picture& picture, D3DFORMAT format)
{
    if (m.rt == nullptr || m.width != picture.width || m.height != picture.height) {
        MenuRelease(m);
        const UINT w = static_cast<UINT>(picture.width);
        const UINT h = static_cast<UINT>(picture.height);
        HRESULT hr = device->CreateRenderTarget(w, h, format, D3DMULTISAMPLE_NONE, 0, FALSE, &m.rt, nullptr);
        if (SUCCEEDED(hr)) {
            hr = device->CreateOffscreenPlainSurface(w, h, format, D3DPOOL_SYSTEMMEM, &m.sys, nullptr);
        }
        if (FAILED(hr) || m.rt == nullptr || m.sys == nullptr) {
            Log("Menu: its %ux%u surfaces could not be created (0x%08lX); not drawn", w, h, static_cast<unsigned long>(hr));
            MenuRelease(m);
            return false;
        }
        m.width = picture.width;
        m.height = picture.height;
    }
    D3DLOCKED_RECT locked = {};
    if (FAILED(m.sys->LockRect(&locked, nullptr, 0))) {
        return false;
    }
    for (int y = 0; y < picture.height; ++y) {
        std::memcpy(static_cast<std::uint8_t*>(locked.pBits) + static_cast<size_t>(y) * locked.Pitch,
            picture.pixels.data() + static_cast<size_t>(y) * picture.width, static_cast<size_t>(picture.width) * 4);
    }
    m.sys->UnlockRect();
    return SUCCEEDED(device->UpdateSurface(m.sys, nullptr, m.rt, nullptr));
}

// The status: the effects as they are now, short, for screenshots.
std::vector<menu::Line> MenuStatusLines(const menu::Texts& t)
{
    std::vector<menu::Line> lines;
    char title[48] = {};
    std::snprintf(title, sizeof(title), "DSF   %d %s", static_cast<int>(g_menu_fps + 0.5), t.fps);
    lines.push_back({title, "", menu::kTitle, menu::kTitle});
    for (int row : MenuRows()) {
        if (t.short_row[row] == nullptr || !MenuRowAvailable(row)) {
            continue;
        }
        menu::Line line;
        line.left = t.short_row[row];
        line.right = MenuValueText(row, t, &line.right_colour);
        if (row == menu::ROW_NR && g_menu_nr_step == MENU_NR_IDLE) {
            const char* name = g_menu_nr_applied >= 0 ? t.nr[g_menu_nr_applied] : t.custom;
            line.right = g_menu_nr_short.empty() ? std::string(name) : std::string(name) + " " + g_menu_nr_short;
        }
        lines.push_back(line);
    }
    return lines;
}

// One picture onto the back buffer at (x, y); right-aligned when x < 0 (x from the right edge).
void MenuBlit(IDirect3DDevice9* device, IDirect3DSurface9* back, const D3DSURFACE_DESC& desc, MenuSurface& m,
    const std::vector<menu::Line>& lines, int scale, LONG x, LONG y)
{
    if (m.failed) {
        return;
    }
    const std::string key = MenuKeyOf(lines, scale);
    bool ready = m.rt != nullptr && key == m.drawn;
    if (!ready) {
        const D3DFORMAT format = desc.Format == D3DFMT_A8R8G8B8 || desc.Format == D3DFMT_X8R8G8B8 ? desc.Format : D3DFMT_X8R8G8B8;
        ready = MenuUpload(device, m, menu::Render(lines, scale), format);
        m.drawn = ready ? key : std::string();
        m.failed = m.rt == nullptr;
    }
    if (!ready) {
        return;
    }
    if (x < 0) {
        x = std::max<LONG>(0, static_cast<LONG>(desc.Width) + x - m.width);
    }
    const LONG w = std::min<LONG>(m.width, static_cast<LONG>(desc.Width) - x);
    const LONG h = std::min<LONG>(m.height, static_cast<LONG>(desc.Height) - y);
    if (w <= 0 || h <= 0) {
        return;
    }
    const RECT source = {0, 0, w, h};
    const RECT target = {x, y, x + w, y + h};
    if (g_d5_stretch_rect != nullptr) {
        g_d5_stretch_rect(device, m.rt, &source, back, &target, D3DTEXF_NONE);
    } else {
        device->StretchRect(m.rt, &source, back, &target, D3DTEXF_NONE);
    }
}

void MenuDraw(IDirect3DDevice9* device)
{
    IDirect3DSurface9* back = nullptr;
    D3DSURFACE_DESC desc = {};
    if (FAILED(device->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &back)) || back == nullptr || FAILED(back->GetDesc(&desc))) {
        D5SafeRelease(back);
        return;
    }
    g_d5_internal = true;
    const int scale = std::max(2, static_cast<int>(desc.Height) / 600);
    const menu::Texts& t = menu::TextsFor(g_menu_polish);
    if (g_menu_open) {
        MenuBlit(device, back, desc, g_menu_surface, MenuLines(t), scale, 16 * scale, static_cast<LONG>(desc.Height) / 5);
    } else {
        MenuBlit(device, back, desc, g_status_surface, MenuStatusLines(t), scale, -8 * scale, 8 * scale);
    }
    g_d5_internal = false;
    back->Release();
}

// ---------------------------------------------------------------------------------------

// After LoadToggleConfig (the key names) and LoadDlss5Config (the helper's folder).
void LoadMenuConfig(const char* ini_path)
{
    GetPrivateProfileStringA("Menu", "Key", "Insert", g_menu_key_name, sizeof(g_menu_key_name), ini_path);
    const int vk = ToggleParseKey(g_menu_key_name);
    if (vk < 0) {
        Log("Menu: [Menu] Key=%s is not a key name or code; no menu", g_menu_key_name);
    }
    g_menu_vk = std::max(vk, 0);
    char language[8] = {};
    GetPrivateProfileStringA("Menu", "Language", "en", language, sizeof(language), ini_path);
    g_menu_polish = _stricmp(language, "pl") == 0;
    g_menu_show_status = GetPrivateProfileIntA("Menu", "Status", 0, ini_path) != 0;
    std::snprintf(g_menu_ini_path, sizeof(g_menu_ini_path), "%s", ini_path);
    if (g_menu_vk == 0) {
        return;
    }
    g_menu_keys[MENU_KEY_OPEN].vk = g_menu_vk;
    for (const ToggleKey& toggle : g_toggle_keys) {
        if (toggle.vk == g_menu_vk) {
            Log("Menu: %s also turns %s on and off", g_menu_key_name, toggle.feature);
        }
    }
    // OptiScaler.ini beside the helper.
    std::snprintf(g_menu_nr_ini, sizeof(g_menu_nr_ini), "%s", g_d5_helper_path);
    char* slash = std::strrchr(g_menu_nr_ini, '\\');
    std::string text;
    if (slash != nullptr) {
        std::snprintf(slash + 1, sizeof(g_menu_nr_ini) - static_cast<size_t>(slash + 1 - g_menu_nr_ini), "OptiScaler.ini");
        g_menu_nr_applied = MenuReadFile(g_menu_nr_ini, &text) ? menu::NrLevelOf(text) : -2;
        g_menu_nr_short = menu::NrShort(text);
    }
    g_menu_nr_pending = g_menu_nr_applied;
    // The sun is noted only as its shaders are created: read from the start, so the menu can turn on
    // what the ini had off.
    if (g_postfx_enable && !g_postfx_sun) {
        g_postfx_sun = true;
        Log("Menu: the game's sun is read from the start (the menu can turn on the shafts and contact shadows)");
    }
    g_menu_start = MenuCapture();
    Log("Menu: %s (virtual key 0x%02X) opens it, language %s; NR level %s in %s", g_menu_key_name, g_menu_vk, g_menu_polish ? "pl" : "en",
        g_menu_nr_applied >= 0 ? menu::kTextsEn.nr[g_menu_nr_applied] : g_menu_nr_applied == -1 ? "custom" : "unknown (no file or a key missing)",
        g_menu_nr_ini[0] != '\0' ? g_menu_nr_ini : "(no helper path)");
}

// TogglesFrameEnd, at Present, over the finished frame.
void MenuFrameEnd(IDirect3DDevice9* device)
{
    if (g_menu_vk == 0) {
        return;
    }
    MenuHookDirectInput();
    MenuFpsTick();
    MenuNrTick();
    const DWORD now = GetTickCount();
    bool fired[MENU_KEY_COUNT] = {};
    bool held = false;
    for (int i = 0; i < MENU_KEY_COUNT; ++i) {
        fired[i] = MenuKeyFires(g_menu_keys[i], now);
        held = held || g_menu_keys[i].down;
    }
    const bool front = ToggleGameInFront();
    if (front && (fired[MENU_KEY_OPEN] || (fired[MENU_KEY_ESCAPE] && g_menu_open))) {
        g_menu_open = !g_menu_open;
        if (g_menu_open) {
            Log("Menu: open (frame %ld)", static_cast<long>(g_d5_frame_index));
        } else {
            MenuLogSummary("closed");
        }
    } else if (g_menu_open && front) {
        const std::vector<int> rows = MenuRows();
        const int count = static_cast<int>(rows.size());
        g_menu_selected = ClampInt(g_menu_selected, 0, count - 1);
        if (fired[MENU_KEY_UP]) {
            g_menu_selected = (g_menu_selected + count - 1) % count;
        }
        if (fired[MENU_KEY_DOWN]) {
            g_menu_selected = (g_menu_selected + 1) % count;
        }
        const int row = rows[g_menu_selected];
        if (fired[MENU_KEY_LEFT]) {
            MenuAct(row, -1);
        }
        if (fired[MENU_KEY_RIGHT]) {
            MenuAct(row, +1);
        }
        if (fired[MENU_KEY_ENTER]) {
            MenuAct(row, 0);
        }
    }
    // Shut to the game while open, and after until the menu's keys are let go.
    InterlockedExchange(&g_menu_block, g_menu_open || (g_menu_block != 0 && held) ? 1 : 0);
    if (g_menu_open || g_menu_show_status) {
        MenuDraw(device);
    }
}
