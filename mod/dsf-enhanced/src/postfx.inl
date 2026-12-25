// Post-FX, the tone map and sharpening, game side (docs/postfx.md). Everything here is off unless
// dsf_enhanced.ini turns it on:
//  - [PostFX] Enable: screen-space ambient occlusion, one-bounce GI and reflections, run by the
//    helper on the HDR scene at the scene end, before FSR or DLAA (so it needs one of them). The
//    game sends FRAME_PARAMS (the camera, the settings) right before the anti-aliasing's FRAME and
//    sets FRAME_POSTFX, only to a helper that offers DSF_DLSS5_CAP_FRAME_PARAMS: an older one
//    would drop the connection on the unknown message. With the anti-aliasing off by its key, the
//    frame still goes to the helper with FRAME_BYPASS, for the post-FX alone; such a frame is not
//    anti-aliased, so jitter, MipBias and the MLAA skip stay off as with the anti-aliasing off.
//    Every AA FRAME gets a FRAME_PARAMS when the helper offers them, also with [PostFX] off: the
//    helper takes near, far and the field of view from it (FSR's camera settings).
//    The sun shafts and contact shadows also need the game's sun, read from the constants of its lit
//    pixel shaders (PfxSunDraw), and a helper that offers DSF_DLSS5_CAP_SUN.
//  - [ToneMap] Enable: the game's tone map pixel shader, recognised by its constant table when
//    the game creates it, is swapped at SetPixelShader for one of ours with another curve
//    (postfx_shaders.h). The game's constants and textures stay where they were; ours are c200-c208.
//  - [Sharpen] Enable: RCAS (FSR 1's sharpening) on the finished frame at the pre-HUD point (the
//    composite + HUD pass before its draw 2): a copy of the frame, then a full-screen pass from the
//    copy back into it, so the HUD drawn after it stays crisp and unsharpened.
// Each has a hotkey (toggles.inl). All need the DLSS 5 device hooks (dlss5_feed.inl, D5TracksDraws).

// [PostFX]
bool g_postfx_enable = false;
bool g_postfx_on = true;        // its hotkey
bool g_postfx_ao = true;
bool g_postfx_gi = true;
bool g_postfx_ssr = true;
float g_postfx_ao_params[4] = {1.0f, 1.5f, 0.6f, 0.0f};    // strength, radius (m), sunlit protection, full resolution
float g_postfx_gi_params[4] = {1.0f, 6.0f, 1.0f, 0.0f};    // strength, ray length (m), saturation, full resolution
float g_postfx_ssr_params[4] = {0.5f, 60.0f, 0.3f, 0.9f};  // strength, max distance (m), wetness, min cos(normal, up)
float g_postfx_temporal = 0.0f;  // history weight, 0 = the helper's default
float g_postfx_relief[2] = {0.0f, 0.04f};  // strength, feature size (m)
bool g_postfx_shafts = true;
float g_postfx_shafts_params[4] = {0.25f, 150.0f, 0.5f, 0.0f};  // strength, haze distance (m), the sun's hue
bool g_postfx_contact = true;
float g_postfx_contact_params[4] = {0.35f, 0.8f, 0.4f, 0.0f};   // strength, ray length (m), thickness (m)
bool g_postfx_sun_relief = false;  // AO and relief use the game's sun too, in place of a guess
bool g_postfx_sun = false;         // any of the three is on (or the menu is there): the sun is read
bool g_postfx_relief_on = true;    // the menu's switch for the relief (Relief=0 is off too)
int g_postfx_solo = 0;             // the menu's SOLO: 0 every effect that is on, else only this one (PfxSolo)
int g_postfx_debug = 0;          // DsfDlss5DebugView; its key cycles it

// [ToneMap]
bool g_tm_enable = false;
bool g_tm_on = true;
const pfx::Curve* g_tm_curve = &pfx::kCurves[1];
float g_tm_exposure_bias = 0.0f;   // EV
float g_tm_saturation = 1.0f;
bool g_tm_white_normalize = true;
float g_tm_game_lut_mix = 0.5f;
float g_tm_grain = 0.0f;
float g_tm_vignette = 0.0f;
bool g_tm_dither = true;
int g_tm_output_encode = -1;   // -1 auto (as the shader it replaces), 0 never, 1 sRGB

// [Sharpen]
bool g_sharpen_enable = false;
bool g_sharpen_on = true;
float g_sharpen_stops = 0.35f;   // RCAS: 0 the strongest, each stop halves it

constexpr int kPfxDebugCount = 8;
const char* const kPfxDebugNames[kPfxDebugCount] = {"OFF", "AO", "GI", "SSR", "NORMALS", "DEPTH", "SHAFTS", "CONTACT"};

// A number in [low, high]; missing, empty ("Key=") or not a number gives fallback.
float PfxReadFloat(const char* section, const char* key, float fallback, float low, float high, const char* ini_path)
{
    char text[64] = {};
    GetPrivateProfileStringA(section, key, "", text, sizeof(text), ini_path);
    char* end = nullptr;
    const double value = std::strtod(text, &end);
    if (text[0] == '\0' || end == text || !std::isfinite(value)) {
        return fallback;
    }
    return std::max(low, std::min(static_cast<float>(value), high));
}

// After LoadDlaaConfig (PostFX needs its anti-aliasing), before LoadToggleConfig (the hotkeys).
void LoadPostFxConfig(const char* ini_path)
{
    g_postfx_enable = GetPrivateProfileIntA("PostFX", "Enable", 0, ini_path) != 0;
    g_postfx_ao = GetPrivateProfileIntA("PostFX", "AO", 1, ini_path) != 0;
    g_postfx_ao_params[0] = PfxReadFloat("PostFX", "AOStrength", 1.0f, 0.0f, 2.0f, ini_path);
    g_postfx_ao_params[1] = PfxReadFloat("PostFX", "AORadius", 1.5f, 0.1f, 10.0f, ini_path);
    g_postfx_ao_params[2] = PfxReadFloat("PostFX", "AOSunlitProtect", 0.6f, 0.0f, 1.0f, ini_path);
    g_postfx_ao_params[3] = GetPrivateProfileIntA("PostFX", "AOFullRes", 0, ini_path) != 0 ? 1.0f : 0.0f;
    g_postfx_gi = GetPrivateProfileIntA("PostFX", "GI", 1, ini_path) != 0;
    g_postfx_gi_params[0] = PfxReadFloat("PostFX", "GIStrength", 1.0f, 0.0f, 4.0f, ini_path);
    g_postfx_gi_params[1] = PfxReadFloat("PostFX", "GIRayLength", 6.0f, 0.5f, 50.0f, ini_path);
    g_postfx_gi_params[2] = PfxReadFloat("PostFX", "GISaturation", 1.0f, 0.0f, 2.0f, ini_path);
    g_postfx_gi_params[3] = GetPrivateProfileIntA("PostFX", "GIFullRes", 0, ini_path) != 0 ? 1.0f : 0.0f;
    g_postfx_ssr = GetPrivateProfileIntA("PostFX", "SSR", 1, ini_path) != 0;
    g_postfx_ssr_params[0] = PfxReadFloat("PostFX", "SSRStrength", 0.5f, 0.0f, 1.0f, ini_path);
    g_postfx_ssr_params[1] = PfxReadFloat("PostFX", "SSRMaxDistance", 60.0f, 1.0f, 500.0f, ini_path);
    g_postfx_ssr_params[2] = PfxReadFloat("PostFX", "SSRWetness", 0.3f, 0.0f, 1.0f, ini_path);
    g_postfx_ssr_params[3] = PfxReadFloat("PostFX", "SSRMinUp", 0.9f, 0.0f, 1.0f, ini_path);
    g_postfx_temporal = PfxReadFloat("PostFX", "TemporalWeight", 0.0f, 0.0f, 0.98f, ini_path);
    g_postfx_relief[0] = PfxReadFloat("PostFX", "Relief", 0.0f, 0.0f, 2.0f, ini_path);
    g_postfx_relief[1] = PfxReadFloat("PostFX", "ReliefSize", 0.04f, 0.005f, 0.5f, ini_path);
    g_postfx_debug = ClampInt(GetPrivateProfileIntA("PostFX", "Debug", 0, ini_path), 0, kPfxDebugCount - 1);
    g_postfx_shafts = GetPrivateProfileIntA("PostFX", "SunShafts", 1, ini_path) != 0;
    g_postfx_shafts_params[0] = PfxReadFloat("PostFX", "SunShaftsStrength", 0.25f, 0.0f, 2.0f, ini_path);
    g_postfx_shafts_params[1] = PfxReadFloat("PostFX", "SunShaftsHaze", 150.0f, 5.0f, 5000.0f, ini_path);
    g_postfx_shafts_params[2] = PfxReadFloat("PostFX", "SunShaftsTint", 0.5f, 0.0f, 1.0f, ini_path);
    g_postfx_contact = GetPrivateProfileIntA("PostFX", "ContactShadows", 1, ini_path) != 0;
    g_postfx_contact_params[0] = PfxReadFloat("PostFX", "ContactStrength", 0.35f, 0.0f, 1.0f, ini_path);
    g_postfx_contact_params[1] = PfxReadFloat("PostFX", "ContactLength", 0.8f, 0.05f, 5.0f, ini_path);
    g_postfx_contact_params[2] = PfxReadFloat("PostFX", "ContactThickness", 0.4f, 0.02f, 5.0f, ini_path);
    g_postfx_sun_relief = GetPrivateProfileIntA("PostFX", "SunRelief", 0, ini_path) != 0;
    if (g_postfx_enable && !g_dlaa_enable) {
        Log("PostFX: Enable=1 needs [FSR] Enable=1 or [DLAA] Enable=1: the helper runs the post-FX at the anti-aliasing's point, on its "
            "inputs; post-FX off");
        g_postfx_enable = false;
    }
    g_postfx_sun = g_postfx_enable && (g_postfx_shafts || g_postfx_contact || g_postfx_sun_relief || g_postfx_debug >= DSF_DLSS5_DEBUG_SHAFTS);
    if (g_postfx_enable) {
        Log("PostFX: Enable=1 AO=%d (strength %.2f, radius %.2f m, sunlit protection %.2f, %s resolution) GI=%d (strength %.2f, rays %.1f m, "
            "saturation %.2f, %s resolution) SSR=%d (strength %.2f, up to %.0f m, wetness %.2f, surfaces with up >= %.2f) TemporalWeight=%.2f%s "
            "Debug=%s, by the helper before %s",
            g_postfx_ao ? 1 : 0, static_cast<double>(g_postfx_ao_params[0]), static_cast<double>(g_postfx_ao_params[1]),
            static_cast<double>(g_postfx_ao_params[2]), g_postfx_ao_params[3] != 0.0f ? "full" : "half", g_postfx_gi ? 1 : 0,
            static_cast<double>(g_postfx_gi_params[0]), static_cast<double>(g_postfx_gi_params[1]), static_cast<double>(g_postfx_gi_params[2]),
            g_postfx_gi_params[3] != 0.0f ? "full" : "half", g_postfx_ssr ? 1 : 0, static_cast<double>(g_postfx_ssr_params[0]),
            static_cast<double>(g_postfx_ssr_params[1]), static_cast<double>(g_postfx_ssr_params[2]), static_cast<double>(g_postfx_ssr_params[3]),
            static_cast<double>(g_postfx_temporal), g_postfx_temporal == 0.0f ? " (the helper's default)" : "", kPfxDebugNames[g_postfx_debug],
            g_aa_name);
        Log("PostFX: Relief %.2f, feature size %.3f m", static_cast<double>(g_postfx_relief[0]), static_cast<double>(g_postfx_relief[1]));
        Log("PostFX: SunShafts=%d (strength %.2f, haze %.0f m, the sun's hue %.2f) ContactShadows=%d (strength %.2f, up to %.2f m, thickness %.2f m) "
            "SunRelief=%d",
            g_postfx_shafts ? 1 : 0, static_cast<double>(g_postfx_shafts_params[0]), static_cast<double>(g_postfx_shafts_params[1]),
            static_cast<double>(g_postfx_shafts_params[2]), g_postfx_contact ? 1 : 0, static_cast<double>(g_postfx_contact_params[0]),
            static_cast<double>(g_postfx_contact_params[1]), static_cast<double>(g_postfx_contact_params[2]), g_postfx_sun_relief ? 1 : 0);
    }

    g_tm_enable = GetPrivateProfileIntA("ToneMap", "Enable", 0, ini_path) != 0;
    char curve[32] = {};
    GetPrivateProfileStringA("ToneMap", "Curve", "aces", curve, sizeof(curve), ini_path);
    g_tm_curve = pfx::FindCurve(curve);
    if (g_tm_curve == nullptr) {
        if (g_tm_enable) {
            Log("ToneMap: Curve=%s is not one of game, aces, agx, agx-punchy, hable, lottes, narkowicz; aces is used", curve);
        }
        g_tm_curve = pfx::FindCurve("aces");
    }
    g_tm_exposure_bias = PfxReadFloat("ToneMap", "ExposureBias", 0.0f, -4.0f, 4.0f, ini_path);
    g_tm_saturation = PfxReadFloat("ToneMap", "Saturation", 1.0f, 0.0f, 2.0f, ini_path);
    g_tm_white_normalize = GetPrivateProfileIntA("ToneMap", "WhiteNormalize", 1, ini_path) != 0;
    // The game's LUTs were graded on its own curve: in full with it, half with another.
    g_tm_game_lut_mix = PfxReadFloat("ToneMap", "GameLutMix", g_tm_curve->tonemap == 0 ? 1.0f : 0.5f, 0.0f, 1.0f, ini_path);
    g_tm_grain = PfxReadFloat("ToneMap", "Grain", 0.0f, 0.0f, 0.5f, ini_path);
    g_tm_vignette = PfxReadFloat("ToneMap", "Vignette", 0.0f, 0.0f, 1.0f, ini_path);
    g_tm_dither = GetPrivateProfileIntA("ToneMap", "Dither", 1, ini_path) != 0;
    char encode[16] = {};
    GetPrivateProfileStringA("ToneMap", "OutputEncode", "auto", encode, sizeof(encode), ini_path);
    g_tm_output_encode = std::strcmp(encode, "1") == 0 ? 1 : std::strcmp(encode, "0") == 0 ? 0 : -1;
    if (g_tm_output_encode < 0 && _stricmp(encode, "auto") != 0 && g_tm_enable) {
        Log("ToneMap: OutputEncode=%s is not auto, 0 or 1; auto is used", encode);
    }
    if (g_tm_enable) {
        Log("ToneMap: Enable=1 Curve=%s ExposureBias=%+.2f EV Saturation=%.2f WhiteNormalize=%d (curve factor %.3f) GameLutMix=%.2f Grain=%.2f "
            "Vignette=%.2f Dither=%d OutputEncode=%s; the game's tone map shader, once it is created, is drawn with DSF Enhanced's",
            g_tm_curve->name, static_cast<double>(g_tm_exposure_bias), static_cast<double>(g_tm_saturation), g_tm_white_normalize ? 1 : 0,
            static_cast<double>(g_tm_curve->tonemap == 0 ? 1.0f : g_tm_white_normalize ? g_tm_curve->k_white : g_tm_curve->k_plain),
            static_cast<double>(g_tm_game_lut_mix), static_cast<double>(g_tm_grain), static_cast<double>(g_tm_vignette), g_tm_dither ? 1 : 0,
            g_tm_output_encode < 0 ? "auto" : g_tm_output_encode == 1 ? "1" : "0");
    }

    g_sharpen_enable = GetPrivateProfileIntA("Sharpen", "Enable", 0, ini_path) != 0;
    g_sharpen_stops = PfxReadFloat("Sharpen", "Strength", 0.35f, 0.0f, 2.0f, ini_path);
    if (g_sharpen_enable) {
        Log("Sharpen: Enable=1 Strength=%.2f stops (RCAS sharpness %.3f), on the finished frame before the HUD", static_cast<double>(g_sharpen_stops),
            std::exp2(-static_cast<double>(g_sharpen_stops)));
    }
}

// dlss5_feed.inl, D5TracksDraws: the pre-HUD point (Sharpen), the scene end and its camera
// (PostFX), the shader hooks (ToneMap).
bool PfxWantsDeviceHooks()
{
    return g_postfx_enable || g_tm_enable || g_sharpen_enable;
}

// Skips, by reason: the first three and every 1000th, with the count.
enum PfxSkipReason
{
    kPfxSkipNoCamera = 0,
    kPfxSkipSharpenTarget = 1,
    kPfxSkipCount = 2,
};
LONG g_pfx_skips[kPfxSkipCount] = {};

void PfxSkipped(PfxSkipReason reason, const char* fmt, ...)
{
    const LONG n = ++g_pfx_skips[reason];
    if (n > 3 && n % 1000 != 0) {
        return;
    }
    char text[384] = {};
    va_list args;
    va_start(args, fmt);
    std::vsnprintf(text, sizeof(text), fmt, args);
    va_end(args);
    Log("%s (%ld times so far)", text, static_cast<long>(n));
}

void PfxSetPsConstants(IDirect3DDevice9* device, UINT start, const float* data, UINT count)
{
    // Past ProxySetPixelShaderConstantF (it rescales the game's c10-c15 distances).
    if (g_real_set_pixel_shader_constant_f != nullptr) {
        g_real_set_pixel_shader_constant_f(device, start, data, count);
    } else {
        device->SetPixelShaderConstantF(start, data, count);
    }
}

// A pixel shader of ours, created past the CreatePixelShader hook. Null (logged) on failure.
IDirect3DPixelShader9* PfxCompile(IDirect3DDevice9* device, const char* source, size_t size, const D3D_SHADER_MACRO* defines,
    const char* profile, const char* what)
{
    static D3DCompileFn compile = nullptr;
    static bool looked = false;
    if (!looked) {
        looked = true;
        HMODULE compiler = LoadLibraryA("d3dcompiler_47.dll");
        compile = compiler != nullptr ? reinterpret_cast<D3DCompileFn>(GetProcAddress(compiler, "D3DCompile")) : nullptr;
    }
    if (compile == nullptr) {
        Log("%s: d3dcompiler_47.dll not found", what);
        return nullptr;
    }
    ID3DBlob* code = nullptr;
    ID3DBlob* errors = nullptr;
    const HRESULT hr = compile(source, size, "dsf_postfx", defines, nullptr, "main", profile, 0, 0, &code, &errors);
    if (FAILED(hr) || code == nullptr) {
        Log("%s: the shader did not compile (%s): %s", what, profile, errors != nullptr ? static_cast<const char*>(errors->GetBufferPointer()) : "?");
        D5SafeRelease(errors);
        D5SafeRelease(code);
        return nullptr;
    }
    D5SafeRelease(errors);
    IDirect3DPixelShader9* shader = nullptr;
    const auto* function = static_cast<const DWORD*>(code->GetBufferPointer());
    const HRESULT created = g_d5_create_pixel_shader != nullptr ?
        g_d5_create_pixel_shader(device, function, reinterpret_cast<void**>(&shader)) : device->CreatePixelShader(function, &shader);
    code->Release();
    if (FAILED(created) || shader == nullptr) {
        Log("%s: CreatePixelShader failed 0x%08lX", what, static_cast<unsigned long>(created));
        return nullptr;
    }
    return shader;
}

// ---------------------------------------------------------------------------------------
// Post-FX: FRAME_PARAMS (dlss5_bridge.inl sends it, D5ExchangeFrame).

pfx::UpTracker g_pfx_up;
float g_pfx_world_up[4] = {};
DsfDlss5FrameParams g_pfx_camera = {};   // the camera fields of the last frame that had a usable one
bool g_pfx_have_camera = false;
LONG g_pfx_camera_frame = -1;            // the frame g_pfx_camera_valid is for
bool g_pfx_camera_valid = false;         // this frame's view-projection gave the camera
LONG g_pfx_postfx_sent_frame = -1;       // FRAME_POSTFX went out for this frame
LONG g_pfx_postfx_frame = -1;            // and the output with post-FX went back into the scene
int g_pfx_window_postfx_frames = 0;      // FrameTimeLog
int g_pfx_window_bypass_frames = 0;
double g_pfx_window_bypass_ms = 0.0;
int g_pfx_window_tm_frames = 0;
int g_pfx_window_sharpen_frames = 0;
double g_pfx_window_sharpen_ms = 0.0;

bool PfxHelperHasFrameParams()
{
    return (static_cast<DWORD>(g_d5_helper_caps) & DSF_DLSS5_CAP_FRAME_PARAMS) != 0;
}

bool PfxHelperHasSun()
{
    return (static_cast<DWORD>(g_d5_helper_caps) & DSF_DLSS5_CAP_SUN) != 0;
}

// The menu's SOLO (menu.inl): one effect alone, whatever its own switch says.
enum PfxSolo : int
{
    PFX_SOLO_NONE = 0,
    PFX_SOLO_AO,
    PFX_SOLO_RELIEF,
    PFX_SOLO_GI,
    PFX_SOLO_SSR,
    PFX_SOLO_SHAFTS,
    PFX_SOLO_CONTACT,
    PFX_SOLO_COUNT,   // menu::kSoloCount
};

struct PfxWanted
{
    bool ao, relief, gi, ssr, shafts, contact;
};

PfxWanted PfxWantedEffects()
{
    const bool relief = g_postfx_relief[0] > 0.0f;
    const int solo = g_postfx_solo;
    if (solo != PFX_SOLO_NONE) {
        return {solo == PFX_SOLO_AO, solo == PFX_SOLO_RELIEF && relief, solo == PFX_SOLO_GI, solo == PFX_SOLO_SSR, solo == PFX_SOLO_SHAFTS,
            solo == PFX_SOLO_CONTACT};
    }
    return {g_postfx_ao, g_postfx_relief_on && relief, g_postfx_gi, g_postfx_ssr, g_postfx_shafts, g_postfx_contact};
}

std::uint32_t PfxEffects()
{
    const PfxWanted w = PfxWantedEffects();
    const std::uint32_t sun = (w.shafts ? DSF_DLSS5_FX_SHAFTS : 0u) | (w.contact ? DSF_DLSS5_FX_CONTACT : 0u);
    const std::uint32_t effects = (w.ao ? DSF_DLSS5_FX_AO : 0u) | (w.gi ? DSF_DLSS5_FX_GI : 0u) | (w.ssr ? DSF_DLSS5_FX_SSR : 0u) |
        (PfxHelperHasSun() ? sun : 0u);
    // The helper draws the relief (post[1]) on any frame with an effect: alone, it goes with AO at
    // strength 0 (PfxMakeFrameParams).
    return effects == 0 && w.relief ? DSF_DLSS5_FX_AO : effects;
}

// The game's sun: where each lit pixel shader keeps it (noted when the game creates it), and what those
// registers hold at the first draws of the scene, read back from the device. Render thread, but for the
// table.
SRWLOCK g_pfx_sun_lock = SRWLOCK_INIT;
std::unordered_map<const void*, pfx::SunRegisters> g_pfx_sun_shaders;
volatile LONG g_pfx_sun_generation = 0;   // bumped on every change: drops PfxSunDraw's lookup cache
pfx::SunVote g_pfx_sun_vote;
LONG g_pfx_sun_vote_frame = -1;
float g_pfx_sun_dir[4] = {};              // FRAME_PARAMS::sun_dir
float g_pfx_sun_color[3] = {};
LONG g_pfx_sun_frame = -1;                // the last frame that gave it
constexpr LONG kPfxSunKeepFrames = 120;   // without a lit draw that long the sun counts as unknown

// D5CreatePixelShader, with g_postfx_sun: every shader the game creates.
void PfxNoteSunShader(const void* shader, const DWORD* function)
{
    const pfx::SunRegisters registers = pfx::FindSunRegisters(function);
    const bool usable = registers.direction >= 0 && registers.colour >= 0;
    AcquireSRWLockExclusive(&g_pfx_sun_lock);
    if (usable) {
        g_pfx_sun_shaders[shader] = registers;
    } else {
        g_pfx_sun_shaders.erase(shader);   // a released shader's address, reused
    }
    ReleaseSRWLockExclusive(&g_pfx_sun_lock);
    InterlockedIncrement(&g_pfx_sun_generation);
    static volatile LONG said = 0;
    if (usable && InterlockedExchange(&said, 1) == 0) {
        Log("PostFX: pixel shader %08lX has the sun's direction in c%d and its colour in c%d; the sun is read from such shaders",
            static_cast<unsigned long>(D5HashBytecode(function)), registers.direction, registers.colour);
    }
}

// D5BeforeDraw, in the scene pass: the game has set the draw's constants.
void PfxSunDraw(IDirect3DDevice9* device)
{
    if (g_pfx_sun_vote_frame != g_d5_frame_index) {
        g_pfx_sun_vote_frame = g_d5_frame_index;
        g_pfx_sun_vote = pfx::SunVote();
    }
    if (g_pfx_sun_vote.Full() || g_d5.ps == nullptr) {
        return;
    }
    static const void* cached_shader = nullptr;
    static pfx::SunRegisters cached;
    static LONG cached_generation = -1;
    const LONG generation = g_pfx_sun_generation;
    if (g_d5.ps != cached_shader || generation != cached_generation) {
        AcquireSRWLockShared(&g_pfx_sun_lock);
        const auto it = g_pfx_sun_shaders.find(g_d5.ps);
        cached = it != g_pfx_sun_shaders.end() ? it->second : pfx::SunRegisters();
        ReleaseSRWLockShared(&g_pfx_sun_lock);
        cached_shader = g_d5.ps;
        cached_generation = generation;
    }
    if (cached.direction < 0) {
        return;
    }
    float direction[4] = {};
    float colour[4] = {};
    const HRESULT hr = device->GetPixelShaderConstantF(static_cast<UINT>(cached.direction), direction, 1);
    if (FAILED(hr) || FAILED(device->GetPixelShaderConstantF(static_cast<UINT>(cached.colour), colour, 1))) {
        static bool said = false;
        if (!said) {
            said = true;
            Log("PostFX: the device does not give pixel shader constants back (0x%08lX): no sun, so no sun shafts and contact shadows",
                static_cast<unsigned long>(hr));
        }
        g_pfx_sun_vote.reads = pfx::kSunReads;   // not again this frame
        return;
    }
    g_pfx_sun_vote.Add(direction, colour);
}

// At the scene end: this frame's vote into g_pfx_sun_dir. False while the sun is not known.
bool PfxUpdateSun()
{
    const pfx::SunVote::Candidate* sun = g_pfx_sun_vote_frame == g_d5_frame_index ? g_pfx_sun_vote.Winner() : nullptr;
    if (sun != nullptr) {
        const float* d = sun->towards;
        const bool moved = g_pfx_sun_dir[3] == 0.0f || d[0] * g_pfx_sun_dir[0] + d[1] * g_pfx_sun_dir[1] + d[2] * g_pfx_sun_dir[2] < 0.9994f;   // 2 degrees
        std::memcpy(g_pfx_sun_dir, d, 3 * sizeof(float));
        std::memcpy(g_pfx_sun_color, sun->colour, sizeof(g_pfx_sun_color));
        g_pfx_sun_dir[3] = 1.0f;
        g_pfx_sun_frame = g_d5_frame_index;
        static int lines = 0;
        if (moved && lines < 20) {
            ++lines;
            Log("PostFX: the sun from frame %ld: towards %.3f %.3f %.3f (%.1f degrees above the horizon if Y is up), colour %.3f %.3f %.3f, %d of %d "
                "draws agree",
                static_cast<long>(g_d5_frame_index), static_cast<double>(d[0]), static_cast<double>(d[1]), static_cast<double>(d[2]),
                std::asin(std::max(-1.0, std::min(1.0, static_cast<double>(d[1])))) * 57.29577951308232, static_cast<double>(sun->colour[0]),
                static_cast<double>(sun->colour[1]), static_cast<double>(sun->colour[2]), sun->votes, g_pfx_sun_vote.reads);
        }
    } else if (g_pfx_sun_dir[3] != 0.0f && g_d5_frame_index - g_pfx_sun_frame > kPfxSunKeepFrames) {
        g_pfx_sun_dir[3] = 0.0f;
    }
    return g_pfx_sun_dir[3] != 0.0f;
}

// Post-FX are wanted on this frame (the camera aside).
bool PfxActive()
{
    return g_postfx_enable && g_postfx_on && PfxHelperHasFrameParams() && (PfxEffects() != 0 || g_postfx_debug != 0);
}

// This frame's camera, once a frame (the scene end has solved the view-projection by then).
bool PfxUpdateCamera()
{
    if (g_pfx_camera_frame == g_d5_frame_index) {
        return g_pfx_camera_valid;
    }
    g_pfx_camera_frame = g_d5_frame_index;
    g_pfx_camera_valid = false;
    if (!g_d5_vp_valid) {
        return false;
    }
    DsfDlss5FrameParams p = {};
    pfx::Camera cam;
    if (!pfx::FillCamera(g_d5_vp_current, g_d5_vp_previous_valid ? g_d5_vp_previous : nullptr, &p, &cam)) {
        if (g_postfx_enable) {
            PfxSkipped(kPfxSkipNoCamera, "PostFX: frame %ld's view-projection gives no usable camera; no post-FX on it",
                static_cast<long>(g_d5_frame_index));
        }
        return false;
    }
    const int axis_before = g_pfx_up.axis;
    const float confident_before = g_pfx_world_up[3];
    pfx::TrackUp(&g_pfx_up, cam.up, g_pfx_world_up);
    static int up_lines = 0;
    if ((g_pfx_world_up[3] != confident_before || (g_pfx_world_up[3] != 0.0f && g_pfx_up.axis != axis_before)) && up_lines < 10) {
        ++up_lines;
        Log("PostFX: world up %s%c%s from frame %ld (the camera's up vector, averaged)", g_pfx_up.sign < 0 ? "-" : "+", 'X' + g_pfx_up.axis,
            g_pfx_world_up[3] != 0.0f ? "" : " uncertain", static_cast<long>(g_d5_frame_index));
    }
    if (!g_pfx_have_camera) {
        // The derivation against dlss5_feed.inl's own camera solve, once.
        double position[3] = {}, direction[3] = {}, scale_x = 0.0;
        const bool feed = D5CameraOf(g_d5_vp_current, position, direction, &scale_x);
        const double off = feed ? std::sqrt((position[0] - cam.position[0]) * (position[0] - cam.position[0]) +
            (position[1] - cam.position[1]) * (position[1] - cam.position[1]) + (position[2] - cam.position[2]) * (position[2] - cam.position[2])) : -1.0;
        Log("PostFX: camera from frame %ld: near %.3f m, far %.0f m, field of view %.1f x %.1f degrees, at %.2f %.2f %.2f (%.3g m from "
            "D5CameraOf's), looking %.3f %.3f %.3f",
            static_cast<long>(g_d5_frame_index), cam.near_m, cam.far_m, 2.0 * std::atan(cam.tan_half_x) * 57.29577951308232,
            2.0 * std::atan(cam.tan_half_y) * 57.29577951308232, cam.position[0], cam.position[1], cam.position[2], off, cam.forward[0],
            cam.forward[1], cam.forward[2]);
    }
    std::memcpy(g_pfx_camera.view_proj, p.view_proj, sizeof(p.view_proj));
    std::memcpy(g_pfx_camera.inv_view_proj, p.inv_view_proj, sizeof(p.inv_view_proj));
    std::memcpy(g_pfx_camera.prev_view_proj, p.prev_view_proj, sizeof(p.prev_view_proj));
    std::memcpy(g_pfx_camera.view, p.view, sizeof(p.view));
    std::memcpy(g_pfx_camera.proj, p.proj, sizeof(p.proj));
    g_pfx_have_camera = true;
    g_pfx_camera_valid = true;
    return true;
}

// FRAME_PARAMS for FRAME n of the anti-aliasing feature. False before any frame had a camera:
// nothing is sent and the helper uses its default camera. Without a camera this frame the last
// one goes (FSR's near, far and field of view hardly change) with no post-FX.
bool PfxMakeFrameParams(DsfDlss5Feature feature, std::uint64_t n, DsfDlss5FrameParams* p)
{
    const bool camera = PfxUpdateCamera();
    if (!g_pfx_have_camera) {
        return false;
    }
    *p = g_pfx_camera;
    p->frame = n;
    p->feature = static_cast<std::uint32_t>(feature);
    std::memcpy(p->world_up, g_pfx_world_up, sizeof(p->world_up));
    // sun_dir: w = 0, unknown, unless something uses it. An older helper would use it for AO and relief
    // whatever SunRelief says.
    if (g_postfx_sun && PfxUpdateSun() && (PfxHelperHasSun() || g_postfx_sun_relief)) {
        std::memcpy(p->sun_dir, g_pfx_sun_dir, sizeof(p->sun_dir));
        std::memcpy(p->sun_color, g_pfx_sun_color, sizeof(g_pfx_sun_color));
    }
    p->sun_color[3] = g_postfx_sun_relief ? 0.0f : 1.0f;
    std::memcpy(p->shafts, g_postfx_shafts_params, sizeof(p->shafts));
    std::memcpy(p->contact, g_postfx_contact_params, sizeof(p->contact));
    std::memcpy(p->ao, g_postfx_ao_params, sizeof(p->ao));
    std::memcpy(p->gi, g_postfx_gi_params, sizeof(p->gi));
    std::memcpy(p->ssr, g_postfx_ssr_params, sizeof(p->ssr));
    p->post[0] = g_postfx_temporal;
    const PfxWanted wanted = PfxWantedEffects();
    if (!wanted.ao) {
        p->ao[0] = 0.0f;   // AO there only to carry the relief, or off
    }
    p->post[1] = wanted.relief ? g_postfx_relief[0] : 0.0f;
    p->post[2] = g_postfx_relief[1];
    const bool active = camera && PfxActive();
    p->effects = active ? PfxEffects() : 0u;
    p->debug_view = active ? static_cast<std::uint32_t>(g_postfx_debug) : 0u;
    if (active) {
        g_pfx_postfx_sent_frame = g_d5_frame_index;
    }
    return true;
}

// The frame's output went back into the scene (D5BridgeFrame).
void PfxNoteOutput(bool bypass, double ms)
{
    if (g_pfx_postfx_sent_frame != g_d5_frame_index || g_pfx_postfx_frame == g_d5_frame_index) {
        return;
    }
    g_pfx_postfx_frame = g_d5_frame_index;
    ++g_pfx_window_postfx_frames;
    if (bypass) {
        ++g_pfx_window_bypass_frames;
        g_pfx_window_bypass_ms += ms;
    }
}

// D5LeavePass, with the anti-aliasing off by its key: the scene still goes to the helper for the
// post-FX (FRAME_BYPASS). Also while the bridge has not started, so that it does.
bool PfxWantsBypassFrame()
{
    if (!g_postfx_enable || !g_postfx_on) {
        return false;
    }
    if (g_d5_bridge_state == D5_BRIDGE_OFF) {
        return true;
    }
    return PfxActive() && g_d5_vp_valid;
}

void PfxBypassFrame(IDirect3DDevice9* device)
{
    g_d5_aa_postfx_only = true;
    D5BridgeFrame(device, D5_RUN_DLAA);
    g_d5_aa_postfx_only = false;
}

// The hotkey indicator (toggles.inl): yellow when post-FX can't run this session.
bool PfxPostFxGone()
{
    if (g_d5_bridge_state == D5_BRIDGE_FAILED) {
        return true;
    }
    return g_d5_bridge_state == D5_BRIDGE_READY && (g_d5_features[D5AaFeature()].state == D5_FEATURE_OFF || !PfxHelperHasFrameParams());
}

bool PfxPostFxShowing()
{
    return g_pfx_postfx_frame == g_d5_frame_index;
}

// ---------------------------------------------------------------------------------------
// The tone map. The game's shader objects that are its tone map, by layout, in a small table:
// the game makes one or two, and an address reused by another shader drops its entry.

struct PfxToneMapTarget
{
    const void* shader;
    int layout;
    bool srgb;   // the shader encodes sRGB itself (OutputEncode=auto)
};

constexpr int kPfxToneMapSlots = 16;
SRWLOCK g_tm_lock = SRWLOCK_INIT;
PfxToneMapTarget g_tm_targets[kPfxToneMapSlots] = {};
int g_tm_next_slot = 0;
volatile LONG g_tm_known = 0;   // entries ever added: SetPixelShader looks only once there is one
SRWLOCK g_tm_compile_lock = SRWLOCK_INIT;
IDirect3DPixelShader9* g_tm_variant[2] = {};
bool g_tm_variant_failed[2] = {};
LONG g_tm_bound_frame = -1;

IDirect3DPixelShader9* PfxToneMapVariant(IDirect3DDevice9* device, int layout)
{
    AcquireSRWLockExclusive(&g_tm_compile_lock);
    if (g_tm_variant[layout] == nullptr && !g_tm_variant_failed[layout]) {
        char layout_text[4] = {};
        char tonemap_text[4] = {};
        std::snprintf(layout_text, sizeof(layout_text), "%d", layout);
        std::snprintf(tonemap_text, sizeof(tonemap_text), "%d", g_tm_curve->tonemap);
        const D3D_SHADER_MACRO defines[] = {{"DSF_LAYOUT", layout_text}, {"TONEMAP", tonemap_text}, {nullptr, nullptr}};
        const double start = D5NowMs();
        g_tm_variant[layout] = PfxCompile(device, pfx::kToneMapShaderSource, sizeof(pfx::kToneMapShaderSource) - 1, defines, "ps_3_0", "ToneMap");
        if (g_tm_variant[layout] == nullptr) {
            g_tm_variant_failed[layout] = true;
            Log("ToneMap: the game's own tone map stays");
        } else {
            Log("ToneMap: curve %s for the %s layout compiled (ps_3_0, %.1f ms)", g_tm_curve->name, layout == pfx::kToneMapVanilla ? "game's" : "graded",
                D5NowMs() - start);
        }
    }
    IDirect3DPixelShader9* variant = g_tm_variant[layout];
    ReleaseSRWLockExclusive(&g_tm_compile_lock);
    return variant;
}

// D5CreatePixelShader, with [ToneMap] Enable: every shader the game creates.
void PfxNotePixelShader(IDirect3DDevice9* device, const void* shader, const DWORD* function)
{
    const int layout = pfx::ToneMapLayout(function);
    const bool srgb = layout != pfx::kToneMapNone && pfx::EncodesSrgb(function);
    AcquireSRWLockExclusive(&g_tm_lock);
    for (PfxToneMapTarget& target : g_tm_targets) {
        if (target.shader == shader) {
            target = {};   // a released shader's address, reused
        }
    }
    if (layout != pfx::kToneMapNone) {
        int slot = -1;
        for (int i = 0; i < kPfxToneMapSlots && slot < 0; ++i) {
            slot = g_tm_targets[i].shader == nullptr ? i : -1;
        }
        if (slot < 0) {
            slot = g_tm_next_slot;
            g_tm_next_slot = (g_tm_next_slot + 1) % kPfxToneMapSlots;
        }
        g_tm_targets[slot] = {shader, layout, srgb};
        InterlockedIncrement(&g_tm_known);
    }
    ReleaseSRWLockExclusive(&g_tm_lock);
    if (layout == pfx::kToneMapNone) {
        return;
    }
    static int lines = 0;
    if (++lines <= 8) {
        Log("ToneMap: pixel shader %08lX is the game's tone map (%s layout, %s); curve %s from now on", static_cast<unsigned long>(D5HashBytecode(function)),
            layout == pfx::kToneMapVanilla ? "the game's" : "the graded", srgb ? "encodes sRGB" : "writes linear", g_tm_curve->name);
    }
    PfxToneMapVariant(device, layout);   // now, while the game loads, not at the first draw
}

// D5SetPixelShader, with [ToneMap] Enable and its key on: ours in place of the game's tone map
// (with its constants uploaded), else null.
IDirect3DPixelShader9* PfxToneMapFor(IDirect3DDevice9* device, const void* shader)
{
    if (shader == nullptr || g_tm_known == 0) {
        return nullptr;
    }
    PfxToneMapTarget found = {};
    AcquireSRWLockShared(&g_tm_lock);
    for (const PfxToneMapTarget& target : g_tm_targets) {
        if (target.shader == shader) {
            found = target;
            break;
        }
    }
    ReleaseSRWLockShared(&g_tm_lock);
    if (found.shader == nullptr) {
        return nullptr;
    }
    IDirect3DPixelShader9* variant = PfxToneMapVariant(device, found.layout);
    if (variant == nullptr) {
        return nullptr;
    }
    const float w = static_cast<float>(std::max<UINT>(D5RenderWidth(), 1));
    const float h = static_cast<float>(std::max<UINT>(D5RenderHeight(), 1));
    const pfx::Curve& curve = *g_tm_curve;
    const float k = curve.tonemap == 0 ? 1.0f : g_tm_white_normalize ? curve.k_white : curve.k_plain;
    const float seed = static_cast<float>(std::fmod(static_cast<double>(g_d5_frame_index) * 0.6180339887498949, 1.0));
    const bool encode = g_tm_output_encode < 0 ? found.srgb : g_tm_output_encode == 1;
    float c[9 * 4] = {
        k, static_cast<float>(std::exp2(static_cast<double>(g_tm_exposure_bias))), g_tm_saturation, g_tm_white_normalize ? 1.0f : 0.0f,   // c200
        g_tm_game_lut_mix, 0.0f, 0.0f, 0.0f,                                                                                               // c201
        g_tm_grain, 0.7f, 1.0f / std::max(1.0f, h / 1080.0f), seed,          // c202: grain about 1/1080 of the height
        g_tm_vignette, 0.45f, 1.0f / (1.15f - 0.45f), w / h,                // c203
        encode ? 1.0f : 0.0f, g_tm_dither ? 1.0f : 0.0f, 1.0f, 1.0f,       // c204: the graded layout keeps the game's grain and vignette
        curve.agx_power, curve.agx_saturation, 0.0f, 0.0f,                  // c205
        1.0f, 1.0f, 1.0f, 0.0f,                                             // c206
        0.0f, 0.0f, 0.0f, 0.0f,                                             // c207: Lottes, below
        1.0f / 16.0f, 4.0f, 16.0f, 0.0f,                                    // c208
    };
    pfx::LottesConstants(c + 7 * 4);
    PfxSetPsConstants(device, 200, c, 9);
    if (g_tm_bound_frame != g_d5_frame_index) {
        g_tm_bound_frame = g_d5_frame_index;
        ++g_pfx_window_tm_frames;
        static bool said = false;
        if (!said) {
            said = true;
            Log("ToneMap: first frame drawn with curve %s (frame %ld, %s layout, output %s)", curve.name, static_cast<long>(g_d5_frame_index),
                found.layout == pfx::kToneMapVanilla ? "the game's" : "the graded", encode ? "sRGB-encoded" : "linear");
        }
    }
    return variant;
}

bool PfxToneMapGone()
{
    return g_tm_variant_failed[0] || g_tm_variant_failed[1];
}

bool PfxToneMapShowing()
{
    return g_tm_bound_frame == g_d5_frame_index;
}

// ---------------------------------------------------------------------------------------
// Sharpening: RCAS at the pre-HUD point. Default pool, released before Reset (PfxOnReset).

IDirect3DTexture9* g_sharpen_copy = nullptr;          // the frame as it was, read by the pass
IDirect3DSurface9* g_sharpen_copy_surface = nullptr;
UINT g_sharpen_width = 0;
UINT g_sharpen_height = 0;
D3DFORMAT g_sharpen_format = D3DFMT_UNKNOWN;
IDirect3DStateBlock9* g_pfx_state = nullptr;
IDirect3DPixelShader9* g_sharpen_ps = nullptr;        // not default pool: kept across Reset
bool g_sharpen_failed = false;
LONG g_sharpen_frame = -1;

void PfxReleaseSharpenTargets()
{
    D5SafeRelease(g_sharpen_copy_surface);
    D5SafeRelease(g_sharpen_copy);
    D5SafeRelease(g_pfx_state);
    g_sharpen_width = 0;
    g_sharpen_height = 0;
    g_sharpen_format = D3DFMT_UNKNOWN;
}

bool PfxEnsureSharpen(IDirect3DDevice9* device, const D3DSURFACE_DESC& desc)
{
    if (g_sharpen_ps == nullptr) {
        g_sharpen_ps = PfxCompile(device, pfx::kRcasShaderSource, sizeof(pfx::kRcasShaderSource) - 1, nullptr, "ps_2_b", "Sharpen");
        if (g_sharpen_ps == nullptr) {
            g_sharpen_failed = true;
            Log("Sharpen: off for this session");
            return false;
        }
    }
    if (g_sharpen_copy != nullptr && g_pfx_state != nullptr && g_sharpen_width == desc.Width && g_sharpen_height == desc.Height &&
        g_sharpen_format == desc.Format) {
        return true;
    }
    PfxReleaseSharpenTargets();
    const bool ok = SUCCEEDED(device->CreateTexture(desc.Width, desc.Height, 1, D3DUSAGE_RENDERTARGET, desc.Format, D3DPOOL_DEFAULT, &g_sharpen_copy,
                        nullptr)) &&
        SUCCEEDED(g_sharpen_copy->GetSurfaceLevel(0, &g_sharpen_copy_surface)) && SUCCEEDED(device->CreateStateBlock(D3DSBT_ALL, &g_pfx_state));
    if (!ok) {
        PfxReleaseSharpenTargets();
        g_sharpen_failed = true;
        Log("Sharpen: its %ux%u copy (format %d) could not be created; off for this session", desc.Width, desc.Height, static_cast<int>(desc.Format));
        return false;
    }
    g_sharpen_width = desc.Width;
    g_sharpen_height = desc.Height;
    g_sharpen_format = desc.Format;
    return true;
}

// D5BeforeDraw at the pre-HUD point, after DLSS 5's run there: g_d5.rt0 holds the finished frame
// (the post chain's composite), the HUD comes next. Everything changed is put back.
void PfxSharpen(IDirect3DDevice9* device)
{
    if (!g_sharpen_enable || !g_sharpen_on || g_sharpen_failed) {
        return;
    }
    auto* target = static_cast<IDirect3DSurface9*>(const_cast<void*>(g_d5.rt0));
    D3DSURFACE_DESC desc = {};
    if (target == nullptr || FAILED(target->GetDesc(&desc))) {
        return;
    }
    if ((desc.Format != D3DFMT_A8R8G8B8 && desc.Format != D3DFMT_X8R8G8B8) || desc.MultiSampleType != D3DMULTISAMPLE_NONE ||
        desc.Width != D5RenderWidth() || desc.Height != D5RenderHeight()) {
        PfxSkipped(kPfxSkipSharpenTarget, "Sharpen: the pre-HUD target is %ux%u format %d multisample %d, not the %ux%u 8-bit frame; not sharpened",
            desc.Width, desc.Height, static_cast<int>(desc.Format), static_cast<int>(desc.MultiSampleType), D5RenderWidth(), D5RenderHeight());
        return;
    }
    const double start = D5NowMs();
    g_d5_internal = true;
    if (!PfxEnsureSharpen(device, desc)) {
        g_d5_internal = false;
        return;
    }
    D5SavedTargets saved;
    D5SaveTargets(device, &saved);
    g_pfx_state->Capture();
    const bool copied = SUCCEEDED(g_d5_stretch_rect(device, target, nullptr, g_sharpen_copy_surface, nullptr, D3DTEXF_POINT));
    if (copied) {
        device->SetDepthStencilSurface(nullptr);
        const float constants[8] = {1.0f / static_cast<float>(desc.Width), 1.0f / static_cast<float>(desc.Height), static_cast<float>(desc.Width),
            static_cast<float>(desc.Height), static_cast<float>(std::exp2(-static_cast<double>(g_sharpen_stops))), 0.0f, 0.0f, 0.0f};
        PfxSetPsConstants(device, 0, constants, 2);
        D5DrawQuadSized(device, target, g_sharpen_ps, g_sharpen_copy, desc.Width, desc.Height);
    }
    D5RestoreTargets(device, &saved);
    g_pfx_state->Apply();
    g_d5_internal = false;
    const double ms = D5NowMs() - start;
    if (!copied) {
        PfxSkipped(kPfxSkipSharpenTarget, "Sharpen: the frame could not be copied (StretchRect from %ux%u format %d); not sharpened", desc.Width,
            desc.Height, static_cast<int>(desc.Format));
        return;
    }
    g_sharpen_frame = g_d5_frame_index;
    ++g_pfx_window_sharpen_frames;
    g_pfx_window_sharpen_ms += ms;
    static bool said = false;
    if (!said) {
        said = true;
        Log("Sharpen: first frame sharpened (frame %ld, %ux%u, %.3f ms)", static_cast<long>(g_d5_frame_index), desc.Width, desc.Height, ms);
    }
}

bool PfxSharpenGone()
{
    return g_sharpen_failed;
}

bool PfxSharpenShowing()
{
    return g_sharpen_frame == g_d5_frame_index;
}

// ---------------------------------------------------------------------------------------

// Dlss5OnReset: the default-pool resources. The shaders are not in it and stay.
void MenuOnReset();   // menu.inl

void PfxOnReset()
{
    PfxReleaseSharpenTargets();
    MenuOnReset();
}

// D5FrameTimeTick (FrameTimeLog=1), every 600 frames: what of this ran.
void PfxFrameTimeLine()
{
    if (g_postfx_enable || g_tm_enable || g_sharpen_enable) {
        Log("DLSS5 frametime: post-FX %s on %d of them (%d with %s off by its key, bridge %.2f ms), tone map %s on %d, sharpen %s on %d (%.3f ms)",
            !g_postfx_enable ? "off," : g_postfx_on ? "on," : "turned off,", g_pfx_window_postfx_frames, g_pfx_window_bypass_frames, g_aa_name,
            g_pfx_window_bypass_frames > 0 ? g_pfx_window_bypass_ms / g_pfx_window_bypass_frames : 0.0,
            !g_tm_enable ? "off," : g_tm_on ? "on," : "turned off,", g_pfx_window_tm_frames,
            !g_sharpen_enable ? "off," : g_sharpen_on ? "on," : "turned off,", g_pfx_window_sharpen_frames,
            g_pfx_window_sharpen_frames > 0 ? g_pfx_window_sharpen_ms / g_pfx_window_sharpen_frames : 0.0);
    }
    g_pfx_window_postfx_frames = 0;
    g_pfx_window_bypass_frames = 0;
    g_pfx_window_bypass_ms = 0.0;
    g_pfx_window_tm_frames = 0;
    g_pfx_window_sharpen_frames = 0;
    g_pfx_window_sharpen_ms = 0.0;
}
