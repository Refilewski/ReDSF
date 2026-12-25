// Hotkeys that turn DLSS 5 and DLAA off and back on while playing, to compare (docs/dlss5-dlaa.md,
// "Hotkeys"). [DLSS5] ToggleKey and [DLAA] ToggleKey ([FSR] ToggleKey when FSR runs in DLAA's
// place), only for what the session started with: without DLSS 5 (Export and Helper, or SelfTest) or
// Enable in [DLAA] or [FSR] there is no key to read. The keys are read once a frame at Present (D5FrameEnd), on the press, while the
// game's window is in front.
//  - Off skips the feature's evaluate and its write-back. The helper and the feature stay, so on
//    is instant, and the first frame back goes with RESET (D5MakeFrame: the feature skipped the
//    frame before). Nothing is sent meanwhile: the frame numbers continue where they stopped.
//  - DLAA off also stops the jitter from the next frame and lets the game's MLAA run; back on, the
//    first DLAA frame is not jittered and the jitter starts after it (dlaa.inl), as at startup.
//  - ToggleIndicator: "DLSS 5 ON" and the like for 2 s in the top left corner, over the finished
//    frame (the HUD included), drawn with Clear rectangles from a built-in 5x7 font. Green is on,
//    red off, yellow on but not running (the helper or the feature is off for the session).
//  - ToggleIndicator=2: "DLSS 5" and "DLAA" in the same corner on every frame whose output that
//    feature actually put back, so recorded footage shows which is which. Nothing for a feature
//    that is off, stalled or not running; a key press shows nothing more.
// The same for post-FX, the tone map and sharpening (postfx.inl, docs/postfx.md): [PostFX]
// ToggleKey (F9), [ToneMap] ToggleKey (F8), [Sharpen] ToggleKey (F7), each only with its Enable.
// [PostFX] DebugKey (none by default) steps the helper's debug view through off, AO, GI, SSR,
// normals and depth; its line reads "DEBUG AO" and the like.
// [PostFX] CaptureKey (F3) writes the next frame's inputs to dsf_enhanced\captures for tuning the
// effects without the game (dsf-dlss5-offscreen --replay); its line reads "FRAME SAVED".

bool g_d5_nr_on = true;       // DLSS 5 runs (its hotkey turns it off)
bool g_dlaa_on = true;        // DLAA (or FSR in its place) runs
int g_toggle_indicator = 1;   // 0 none, 1 for 2 s after a press, 2 while the feature's output is on screen

constexpr DWORD kToggleIndicatorMs = 2000;

// The keys, in the indicator's order.
enum ToggleId : int
{
    TOGGLE_NR = 0,        // DLSS 5
    TOGGLE_AA = 1,        // DLAA or FSR
    TOGGLE_POSTFX = 2,
    TOGGLE_TONEMAP = 3,
    TOGGLE_SHARPEN = 4,
    TOGGLE_DEBUG = 5,     // steps g_postfx_debug, no on and off
    TOGGLE_WINDOWS = 6,
    TOGGLE_TEXTURES = 7,
    TOGGLE_GRAIN = 8,
    TOGGLE_CAPTURE = 9,   // one frame to a file, no on and off
    TOGGLE_COUNT = 10,
};

struct ToggleKey
{
    const char* feature = "";
    int vk = 0;                    // 0: no key
    char name[16] = {};            // as in the ini, for the log
    bool* on = nullptr;
    int* step = nullptr;           // TOGGLE_DEBUG: the value a press steps, 0..step_count-1
    int step_count = 0;
    bool down = false;
    bool showing = false;          // the indicator line is up
    DWORD shown_at = 0;            // GetTickCount at the press
};

ToggleKey g_toggle_keys[TOGGLE_COUNT];

// postfx.inl
bool PfxPostFxGone();
bool PfxPostFxShowing();
bool PfxToneMapGone();
bool PfxToneMapShowing();
bool PfxSharpenGone();
bool PfxSharpenShowing();
// window_parallax.inl
bool WpGone();
bool WpShowing();
// menu.inl
void MenuFrameEnd(IDirect3DDevice9* device);

// A key name (F1-F24, A-Z, 0-9, Insert, Delete, Home, End, PageUp, PageDown, Pause, ScrollLock)
// or a virtual-key code (decimal, or hex with 0x). Empty or 0: none.
int ToggleParseKey(const char* value)
{
    if (value[0] == '\0' || std::strcmp(value, "0") == 0) {
        return 0;
    }
    if (value[1] == '\0') {
        const char c = value[0] >= 'a' && value[0] <= 'z' ? static_cast<char>(value[0] - 'a' + 'A') : value[0];
        if ((c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')) {
            return c;
        }
    }
    if ((value[0] == 'F' || value[0] == 'f') && value[1] >= '1' && value[1] <= '9') {
        char* end = nullptr;
        const long n = std::strtol(value + 1, &end, 10);
        if (*end == '\0' && n >= 1 && n <= 24) {
            return VK_F1 + static_cast<int>(n) - 1;
        }
    }
    static const struct
    {
        const char* name;
        int vk;
    } kNames[] = {{"Insert", VK_INSERT}, {"Delete", VK_DELETE}, {"Home", VK_HOME}, {"End", VK_END}, {"PageUp", VK_PRIOR},
        {"PageDown", VK_NEXT}, {"Pause", VK_PAUSE}, {"ScrollLock", VK_SCROLL}};
    for (const auto& key : kNames) {
        if (_stricmp(value, key.name) == 0) {
            return key.vk;
        }
    }
    char* end = nullptr;
    const long code = std::strtol(value, &end, 0);
    if (end != value && *end == '\0' && code > 0 && code < 256) {
        return static_cast<int>(code);
    }
    return -1;
}

void ToggleReadKey(ToggleKey& key, const char* section, const char* feature, bool* on, const char* fallback, const char* ini_path,
    const char* ini_key = "ToggleKey")
{
    key.feature = feature;
    key.on = on;
    GetPrivateProfileStringA(section, ini_key, fallback, key.name, sizeof(key.name), ini_path);
    const int vk = ToggleParseKey(key.name);
    if (vk < 0) {
        Log("Toggle: [%s] %s=%s is not a key name or code; no hotkey for %s", section, ini_key, key.name, feature);
    }
    key.vk = std::max(vk, 0);
}

const char* ToggleIndicatorMode()
{
    return g_toggle_indicator == 2 ? "while running" : g_toggle_indicator == 1 ? "on" : "off";
}

int ToggleIdOf(const ToggleKey& key)
{
    return static_cast<int>(&key - g_toggle_keys);
}

// After LoadDlss5Config, LoadDlaaConfig and LoadPostFxConfig.
void LoadToggleConfig(const char* ini_path)
{
    g_toggle_indicator = ClampInt(GetPrivateProfileIntA("DLSS5", "ToggleIndicator", 1, ini_path), 0, 2);
    if (g_d5_nr) {
        ToggleReadKey(g_toggle_keys[TOGGLE_NR], "DLSS5", "DLSS 5", &g_d5_nr_on, "F10", ini_path);
    }
    if (g_dlaa_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_AA], g_aa_name, g_aa_name, &g_dlaa_on, "F11", ini_path);
    }
    if (g_postfx_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_POSTFX], "PostFX", "PostFX", &g_postfx_on, "F9", ini_path);
        ToggleKey& debug = g_toggle_keys[TOGGLE_DEBUG];
        ToggleReadKey(debug, "PostFX", "Debug", nullptr, "", ini_path, "DebugKey");
        debug.step = &g_postfx_debug;
        debug.step_count = kPfxDebugCount;   // DsfDlss5DebugView
        ToggleReadKey(g_toggle_keys[TOGGLE_CAPTURE], "PostFX", "Frame capture", &g_d5_capture, "F3", ini_path, "CaptureKey");
    }
    if (g_tm_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_TONEMAP], "ToneMap", "ToneMap", &g_tm_on, "F8", ini_path);
    }
    if (g_sharpen_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_SHARPEN], "Sharpen", "Sharpen", &g_sharpen_on, "F7", ini_path);
    }
    if (g_wp_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_WINDOWS], "Windows", "Windows", &g_wp_on, "F6", ini_path);
    }
    if (g_tex_hd_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_TEXTURES], "Textures", "Textures", &g_tex_hd_on, "F5", ini_path);
    }
    if (g_grain_enable) {
        ToggleReadKey(g_toggle_keys[TOGGLE_GRAIN], "Grain", "Grain removal", &g_grain_on, "F4", ini_path);
    }
    for (const ToggleKey& key : g_toggle_keys) {
        if (key.vk == 0) {
            continue;
        }
        if (ToggleIdOf(key) == TOGGLE_CAPTURE) {
            Log("Toggle: %s writes a frame's inputs to dsf_enhanced\\captures", key.name);
        } else if (key.step != nullptr) {
            Log("Toggle: PostFX debug view steps with %s (virtual key 0x%02X), indicator %s", key.name, key.vk, ToggleIndicatorMode());
        } else {
            Log("Toggle: %s on and off with %s (virtual key 0x%02X), indicator %s", key.feature, key.name, key.vk, ToggleIndicatorMode());
        }
    }
    // A key two of the new features share turns both (DLSS 5's and DLAA's keys are as before).
    for (int i = TOGGLE_POSTFX; i < TOGGLE_COUNT; ++i) {
        for (int j = 0; j < i; ++j) {
            if (g_toggle_keys[i].vk != 0 && g_toggle_keys[i].vk == g_toggle_keys[j].vk) {
                Log("Toggle: %s and %s share %s: one press works both", g_toggle_keys[j].feature, g_toggle_keys[i].feature, g_toggle_keys[i].name);
            }
        }
    }
}

// The window in front belongs to the game (any of its windows: the device's, a borderless one).
bool ToggleGameInFront()
{
    const HWND window = GetForegroundWindow();
    DWORD pid = 0;
    return window != nullptr && GetWindowThreadProcessId(window, &pid) != 0 && pid == GetCurrentProcessId();
}

// On: the feature's switch, or a debug view other than off.
bool ToggleIsOn(const ToggleKey& key)
{
    if (ToggleIdOf(key) == TOGGLE_CAPTURE) {
        return true;   // its line is green
    }
    return key.on != nullptr ? *key.on : key.step != nullptr && *key.step != 0;
}

// The feature can't run this session (yellow in the indicator): the helper failed, or gave up on it.
bool ToggleFeatureGone(const ToggleKey& key)
{
    switch (ToggleIdOf(key)) {
    case TOGGLE_POSTFX:
    case TOGGLE_DEBUG:
        return PfxPostFxGone();
    case TOGGLE_TONEMAP:
        return PfxToneMapGone();
    case TOGGLE_SHARPEN:
        return PfxSharpenGone();
    case TOGGLE_WINDOWS:
        return WpGone();
    case TOGGLE_TEXTURES:
        return TexHdGone();
    case TOGGLE_GRAIN:
        return false;
    case TOGGLE_CAPTURE:
        return !D5HelperHasCapture();
    default:
        break;
    }
    if (g_d5_self_test) {
        return false;
    }
    const D5Feature& f = g_d5_features[ToggleIdOf(key) == TOGGLE_AA ? D5AaFeature() : DSF_DLSS5_FEATURE_NR];
    return g_d5_bridge_state == D5_BRIDGE_FAILED || (g_d5_bridge_state == D5_BRIDGE_READY && f.state == D5_FEATURE_OFF);
}

// ToggleIndicator=2: this frame's output of the feature went back (into the scene or the
// pre-HUD frame), or was drawn (the tone map, the sharpening).
bool ToggleFeatureShowing(const ToggleKey& key)
{
    switch (ToggleIdOf(key)) {
    case TOGGLE_POSTFX:
        return PfxPostFxShowing();
    case TOGGLE_DEBUG:
        return g_postfx_on && PfxPostFxShowing();
    case TOGGLE_TONEMAP:
        return PfxToneMapShowing();
    case TOGGLE_SHARPEN:
        return PfxSharpenShowing();
    case TOGGLE_WINDOWS:
        return WpShowing();
    case TOGGLE_TEXTURES:
        return TexHdShowing();
    case TOGGLE_GRAIN:
        return GrainShowing();
    case TOGGLE_CAPTURE:
        return false;
    default:
        break;
    }
    const D5Feature& f = g_d5_features[ToggleIdOf(key) == TOGGLE_AA ? D5AaFeature() : DSF_DLSS5_FEATURE_NR];
    return f.composited_frame == g_d5_frame_index;
}

// ---------------------------------------------------------------------------------------
// The indicator: the 5x7 font of overlay_font.h.

const std::uint8_t* ToggleGlyphRows(char c)
{
    return overlay::GlyphRows(c);
}

// Appends text's lit pixels as rectangles of scale x scale screen pixels, one per run in a row.
int ToggleTextRects(const char* text, LONG x, LONG y, LONG scale, D3DRECT* rects, int count, int capacity)
{
    for (int i = 0; text[i] != '\0'; ++i) {
        const std::uint8_t* rows = ToggleGlyphRows(text[i]);
        const LONG left = x + i * 6 * scale;
        for (int row = 0; rows != nullptr && row < 7; ++row) {
            for (int column = 0; column < 5;) {
                if ((rows[row] & (0x10 >> column)) == 0) {
                    ++column;
                    continue;
                }
                const int start = column;
                while (column < 5 && (rows[row] & (0x10 >> column)) != 0) {
                    ++column;
                }
                if (count < capacity) {
                    rects[count++] = {left + start * scale, y + row * scale, left + column * scale, y + (row + 1) * scale};
                }
            }
        }
    }
    return count;
}

// A key's line: "DLSS 5 ON", "POSTFX OFF", "DEBUG AO"; the feature alone with ToggleIndicator=2.
// Upper case: the font has no lower case.
void ToggleLineText(const ToggleKey& key, char* text, size_t size)
{
    if (ToggleIdOf(key) == TOGGLE_CAPTURE) {
        std::snprintf(text, size, D5HelperHasCapture() ? "FRAME SAVED" : "NO CAPTURE");
    } else if (key.step != nullptr) {
        std::snprintf(text, size, "DEBUG %s", kPfxDebugNames[std::max(0, std::min(*key.step, kPfxDebugCount - 1))]);
    } else if (g_toggle_indicator == 2) {
        std::snprintf(text, size, "%s", key.feature);
    } else {
        std::snprintf(text, size, "%s %s", key.feature, *key.on ? "ON" : "OFF");
    }
    for (size_t i = 0; text[i] != '\0'; ++i) {
        if (text[i] >= 'a' && text[i] <= 'z') {
            text[i] = static_cast<char>(text[i] - 'a' + 'A');
        }
    }
}

// At Present: the lines whose time is not up, on the back buffer. Clear needs no shaders or
// vertex states, only the targets (all four saved and put back), the viewport, the scissor test
// and the colour write mask.
void ToggleDrawIndicator(IDirect3DDevice9* device)
{
    IDirect3DSurface9* back = nullptr;
    D3DSURFACE_DESC desc = {};
    if (FAILED(device->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &back)) || back == nullptr || FAILED(back->GetDesc(&desc))) {
        D5SafeRelease(back);
        return;
    }
    g_d5_internal = true;
    D5SavedTargets saved;
    D5SaveTargets(device, &saved);
    D3DVIEWPORT9 viewport = {};
    device->GetViewport(&viewport);
    DWORD scissor = FALSE;
    DWORD write_mask = 0xF;
    device->GetRenderState(D3DRS_SCISSORTESTENABLE, &scissor);
    device->GetRenderState(D3DRS_COLORWRITEENABLE, &write_mask);

    device->SetRenderTarget(0, back);   // the viewport becomes the whole back buffer
    for (DWORD i = 1; i < 4; ++i) {
        device->SetRenderTarget(i, nullptr);   // Clear writes every bound target
    }
    device->SetDepthStencilSurface(nullptr);
    device->SetRenderState(D3DRS_SCISSORTESTENABLE, FALSE);
    device->SetRenderState(D3DRS_COLORWRITEENABLE, 0xF);

    const LONG scale = std::max<LONG>(2, static_cast<LONG>(desc.Height) / 240);
    LONG y = 8 * scale;
    for (const ToggleKey& key : g_toggle_keys) {
        if (!key.showing) {
            continue;
        }
        char text[24] = {};
        ToggleLineText(key, text, sizeof(text));
        const LONG x = 8 * scale;
        const LONG width = static_cast<LONG>(std::strlen(text)) * 6 * scale - scale;
        const D3DRECT box = {x - 2 * scale, y - 2 * scale, x + width + 2 * scale, y + 9 * scale};
        g_d5_clear(device, 1, &box, D3DCLEAR_TARGET, D3DCOLOR_XRGB(0, 0, 0), 1.0f, 0);
        D3DRECT rects[320];
        const int count = ToggleTextRects(text, x, y, scale, rects, 0, 320);
        const D3DCOLOR colour = !ToggleIsOn(key) ? D3DCOLOR_XRGB(255, 80, 64) :
            ToggleFeatureGone(key)               ? D3DCOLOR_XRGB(255, 220, 0) :
                                                   D3DCOLOR_XRGB(64, 255, 64);
        g_d5_clear(device, static_cast<DWORD>(count), rects, D3DCLEAR_TARGET, colour, 1.0f, 0);
        y += 13 * scale;
    }

    D5RestoreTargets(device, &saved);
    device->SetViewport(&viewport);
    device->SetRenderState(D3DRS_SCISSORTESTENABLE, scissor);
    device->SetRenderState(D3DRS_COLORWRITEENABLE, write_mask);
    g_d5_internal = false;
    back->Release();
}

// D5FrameEnd, before DLAA decides the next frame's jitter.
void TogglesFrameEnd(IDirect3DDevice9* device)
{
    WorldBaseFrameEnd(device);   // [Debug] WorldBaseKey (world_base.inl)
    MenuFrameEnd(device);        // [Menu] Key (menu.inl)
    const bool running = g_toggle_indicator == 2;
    bool any_key = false;
    bool any_feature = false;
    for (const ToggleKey& key : g_toggle_keys) {
        any_key = any_key || key.vk != 0;
        any_feature = any_feature || key.on != nullptr || key.step != nullptr;
    }
    if (!any_key && !(running && any_feature)) {
        return;
    }
    const DWORD now = GetTickCount();
    bool shown = false;
    for (ToggleKey& key : g_toggle_keys) {
        if (key.on == nullptr && key.step == nullptr) {
            continue;   // the session didn't start with this feature
        }
        if (running) {
            key.showing = ToggleIsOn(key) && ToggleFeatureShowing(key);
        }
        if (key.vk == 0) {
            shown = shown || key.showing;
            continue;
        }
        const bool down = (GetAsyncKeyState(key.vk) & 0x8000) != 0;
        if (down && !key.down && ToggleGameInFront()) {
            key.showing = !running || key.showing;
            key.shown_at = now;
            if (key.step != nullptr) {
                *key.step = (*key.step + 1) % key.step_count;
                Log("Toggle: PostFX debug view %s (%s) from frame %ld%s", kPfxDebugNames[*key.step], key.name,
                    static_cast<long>(g_d5_frame_index + 1), *key.step != 0 && !g_postfx_on ? ", shown once PostFX is on" : "");
            } else if (ToggleIdOf(key) == TOGGLE_CAPTURE) {
                g_d5_capture = true;
            } else {
                *key.on = !*key.on;
                const int id = ToggleIdOf(key);
                Log("Toggle: %s %s (%s) from frame %ld%s", key.feature, *key.on ? "on" : "off", key.name,
                    static_cast<long>(g_d5_frame_index + 1),
                    !*key.on                  ? "" :
                    ToggleFeatureGone(key)    ? ", but it is off for this session (see above)" :
                    id <= TOGGLE_AA           ? ", its first frame with RESET" :
                                                "");
            }
        }
        key.down = down;
        if (!running) {
            key.showing = key.showing && now - key.shown_at < kToggleIndicatorMs;
        }
        shown = shown || key.showing;
    }
    if (shown && g_toggle_indicator != 0) {
        ToggleDrawIndicator(device);
    }
}
