// [Windows]: building windows set back into the wall, and with a height map of the facade atlas everything
// else on it in relief (window_parallax.h has the shader side). Each such shader the game creates gets a
// patched twin, bound in its place by D5SetPixelShader. The settings are literals in the twin; of the device's
// constants only c63 changes (the camera seen from the object, before each draw of a wall in relief), and of
// the textures only stage 13. The game uses neither.
//
// With [PostFX] also the marks the helper's reflections go by, in the scene's alpha: glass and car paint
// below 0 (their twins), car windows exactly 0 (the blend states of their draws).

#include "window_parallax.h"

bool g_wp_enable = false;
bool g_wp_on = true;             // the hotkey (toggles.inl)
float g_wp_depth = 0.12f;        // metres
float g_wp_shadow = 1.0f;
float g_wp_relief = 1.0f;
bool g_wp_heights = false;       // the height map is there and wanted

constexpr unsigned kWpSlots = 4096;   // a power of two, well above the shaders there are
enum WpKind : int { WP_NONE, WP_WALL, WP_WALL_HEIGHTS, WP_PAINT, WP_CAR_GLASS };
struct WpEntry
{
    const void* shader;               // the game's; stays as a tombstone with kind WP_NONE
    IDirect3DPixelShader9* twin;
    WpKind kind;
};
SRWLOCK g_wp_lock = SRWLOCK_INIT;
WpEntry g_wp_table[kWpSlots] = {};
int g_wp_used = 0;                    // slots taken, tombstones too
volatile LONG g_wp_known = 0;
SRWLOCK g_wp_compile_lock = SRWLOCK_INIT;
std::unordered_map<DWORD, WpEntry> g_wp_twins;   // by the game's bytecode, which comes again with every part of the city
std::vector<std::uint32_t> g_wp_prologue[winpar::kVariants];
bool g_wp_failed = false;
LONG g_wp_bound_frame = -1;
IDirect3DTexture9* g_wp_height_map = nullptr;    // managed pool; render thread
bool g_wp_height_failed = false;
LONG g_wp_height_bound_frame = -1;

bool WpWanted()
{
    return g_wp_enable || g_postfx_enable;
}

void LoadWindowsConfig(const char* ini_path)
{
    g_wp_enable = GetPrivateProfileIntA("Windows", "Enable", 0, ini_path) != 0;
    g_wp_depth = PfxReadFloat("Windows", "Depth", 0.12f, 0.02f, 0.5f, ini_path);
    g_wp_shadow = PfxReadFloat("Windows", "Shadow", 1.0f, 0.0f, 1.3f, ini_path);
    g_wp_relief = PfxReadFloat("Windows", "Relief", 1.0f, 0.0f, 2.0f, ini_path);
    if (g_wp_enable) {
        char path[MAX_PATH] = {};
        BuildGamePath(path, MAX_PATH, "dsf_enhanced\\facade_height.dds");
        const bool there = GetFileAttributesA(path) != INVALID_FILE_ATTRIBUTES;
        g_wp_heights = there && g_wp_relief > 0.0f;
        Log("Windows: Enable=1 Depth=%.2f m Shadow=%.2f Relief=%.2f%s", static_cast<double>(g_wp_depth), static_cast<double>(g_wp_shadow),
            static_cast<double>(g_wp_relief), there ? "" : " (no dsf_enhanced\\facade_height.dds: only the glass)");
    }
}

// The height map, read when its first shader is bound. Null if it can't be used: those walls stay flat.
IDirect3DTexture9* WpHeightMap(IDirect3DDevice9* device)
{
    if (g_wp_height_map != nullptr || g_wp_height_failed) {
        return g_wp_height_map;
    }
    const double start = D5NowMs();
    char path[MAX_PATH] = {};
    BuildGamePath(path, MAX_PATH, "dsf_enhanced\\facade_height.dds");
    FILE* file = nullptr;
    DWORD header[32] = {};
    HRESULT hr = E_FAIL;
    const char* error = "can't be read";
    IDirect3DTexture9* texture = nullptr;
    if (fopen_s(&file, path, "rb") == 0 && file != nullptr && std::fread(header, sizeof(header), 1, file) == 1) {
        const UINT size = header[4], mips = header[7];
        if (header[0] != MAKEFOURCC('D', 'D', 'S', ' ') || size != 4096 || header[3] != size || header[22] != 16 || mips == 0 || mips > 13) {
            error = "is not a 4096x4096 A8L8 file of wypuklosci.py";
        } else if (SUCCEEDED(hr = device->CreateTexture(size, size, mips, 0, D3DFMT_A8L8, D3DPOOL_MANAGED, &texture, nullptr))) {
            for (UINT m = 0; SUCCEEDED(hr) && m < mips; ++m) {
                D3DLOCKED_RECT r = {};
                hr = texture->LockRect(m, &r, nullptr, 0);
                for (UINT y = 0; SUCCEEDED(hr) && y < size >> m; ++y) {
                    if (std::fread(static_cast<char*>(r.pBits) + static_cast<size_t>(y) * r.Pitch, (size >> m) * 2, 1, file) != 1) {
                        hr = E_FAIL;
                    }
                }
                texture->UnlockRect(m);
            }
        } else {
            error = "has no texture";
        }
    }
    if (file != nullptr) {
        std::fclose(file);
    }
    if (FAILED(hr)) {
        D5SafeRelease(texture);
        g_wp_height_failed = true;
        Log("Windows: %s %s (0x%08lX); walls stay flat", path, error, static_cast<unsigned long>(hr));
        return nullptr;
    }
    g_wp_height_map = texture;
    Log("Windows: height map loaded (%.0f ms)", D5NowMs() - start);
    return texture;
}

// The prologue for a winpar variant, compiled at the first shader that needs it.
bool WpPrologue(int variant, std::vector<std::uint32_t>* out)
{
    if (g_wp_prologue[variant].empty() && !g_wp_failed) {
        char depth[32] = {};
        char shadow[32] = {};
        char relief[32] = {};
        std::snprintf(depth, sizeof(depth), "%.4f", static_cast<double>(g_wp_depth));
        std::snprintf(shadow, sizeof(shadow), "%.4f", static_cast<double>(g_wp_shadow));
        std::snprintf(relief, sizeof(relief), "%.4f", static_cast<double>(g_wp_relief));
        const D3D_SHADER_MACRO defines[] = {{"DSF_ATLAS", variant != winpar::kPlain ? "1" : "0"}, {"DSF_HEIGHT", variant == winpar::kHeight ? "1" : "0"},
            {"DEPTH", depth}, {"SHADOW", shadow}, {"RELIEF", relief}, {"HEIGHT_STEPS", "24"}, {"FADE_START", "60.0"}, {"FADE_END", "140.0"},
            {nullptr, nullptr}};
        HMODULE compiler = LoadLibraryA("d3dcompiler_47.dll");
        const auto compile = compiler != nullptr ? reinterpret_cast<D3DCompileFn>(GetProcAddress(compiler, "D3DCompile")) : nullptr;
        ID3DBlob* code = nullptr;
        ID3DBlob* errors = nullptr;
        const double start = D5NowMs();
        const HRESULT hr = compile != nullptr ? compile(winpar::kPrologueSource, sizeof(winpar::kPrologueSource) - 1, "dsf_windows", defines, nullptr,
            "main", "ps_3_0", 0, 0, &code, &errors) : E_FAIL;
        if (FAILED(hr) || code == nullptr) {
            g_wp_failed = true;
            Log("Windows: the shader did not compile (0x%08lX): %s; the windows stay flat", static_cast<unsigned long>(hr),
                errors != nullptr ? static_cast<const char*>(errors->GetBufferPointer()) : compile == nullptr ? "no d3dcompiler_47.dll" : "?");
        } else {
            const auto* tokens = static_cast<const std::uint32_t*>(code->GetBufferPointer());
            g_wp_prologue[variant].assign(tokens, tokens + code->GetBufferSize() / 4);
            Log("Windows: %s shader part compiled (%.1f ms)", winpar::VariantName(variant), D5NowMs() - start);
        }
        D5SafeRelease(errors);
        D5SafeRelease(code);
    }
    *out = g_wp_prologue[variant];
    return !out->empty();
}

unsigned WpSlot(const void* shader)
{
    return static_cast<unsigned>((reinterpret_cast<std::uintptr_t>(shader) >> 4) * 2654435761u >> 20) & (kWpSlots - 1);
}

// With the lock held: the shader's slot, or the empty one where it would go.
WpEntry* WpFind(const void* shader)
{
    unsigned i = WpSlot(shader);
    while (g_wp_table[i].shader != nullptr && g_wp_table[i].shader != shader) {
        i = (i + 1) & (kWpSlots - 1);
    }
    return &g_wp_table[i];
}

// What a shader is and its twin, made once per bytecode.
WpEntry WpMakeTwin(IDirect3DDevice9* device, const std::uint32_t* code, std::size_t count, DWORD hash)
{
    WpEntry entry = {nullptr, nullptr, WP_NONE};
    std::vector<std::uint32_t> patched;
    const winpar::CarMaterial car = g_postfx_enable ? winpar::CarPaint(code, count, &patched) : winpar::kNotCar;
    if (car == winpar::kCarGlass) {
        entry.kind = WP_CAR_GLASS;
        return entry;
    }
    const int variant = car == winpar::kNotCar && g_wp_enable ? winpar::VariantOf(code, count, g_wp_heights) : -1;
    if (car == winpar::kNotCar && variant < 0) {
        return entry;
    }
    winpar::Result result = winpar::kPatched;
    if (car == winpar::kNotCar) {
        std::vector<std::uint32_t> prologue;
        if (!WpPrologue(variant, &prologue)) {
            return entry;
        }
        result = winpar::Patch(code, count, prologue.data(), prologue.size(), &patched);
    }
    HRESULT hr = S_OK;
    if (result == winpar::kPatched) {
        hr = g_d5_create_pixel_shader(device, reinterpret_cast<const DWORD*>(patched.data()), reinterpret_cast<void**>(&entry.twin));
        if (FAILED(hr)) {
            entry.twin = nullptr;
        } else {
            entry.kind = car != winpar::kNotCar ? WP_PAINT : variant == winpar::kHeight ? WP_WALL_HEIGHTS : WP_WALL;
        }
    }
    Log("Windows: pixel shader %08lX (%s): %s, 0x%08lX", static_cast<unsigned long>(hash),
        car != winpar::kNotCar ? "car paint" : winpar::VariantName(variant), winpar::ResultName(result), static_cast<unsigned long>(hr));
    return entry;
}

// D5CreatePixelShader, if WpWanted: every shader the game creates.
void WpNotePixelShader(IDirect3DDevice9* device, const void* shader, const DWORD* function)
{
    constexpr std::size_t kMaxTokens = 1 << 16;
    const auto* code = reinterpret_cast<const std::uint32_t*>(function);
    const std::size_t count = code[0] == winpar::kPs30 ? vsjitter::TokenCount(code, kMaxTokens) : 0;
    WpEntry made = {nullptr, nullptr, WP_NONE};
    if (count != 0) {
        const DWORD hash = D5HashBytecode(function);
        AcquireSRWLockExclusive(&g_wp_compile_lock);
        const auto known = g_wp_twins.find(hash);
        if (known != g_wp_twins.end()) {
            made = known->second;
        } else {
            made = WpMakeTwin(device, code, count, hash);
            g_wp_twins.emplace(hash, made);
        }
        ReleaseSRWLockExclusive(&g_wp_compile_lock);
    }
    made.shader = shader;
    AcquireSRWLockExclusive(&g_wp_lock);
    WpEntry* entry = WpFind(shader);
    if (entry->shader == shader) {
        *entry = made;                // a released shader's address, reused
    } else if (made.kind != WP_NONE && g_wp_used < static_cast<int>(kWpSlots) / 2) {
        *entry = made;
        ++g_wp_used;
        InterlockedIncrement(&g_wp_known);
    }
    ReleaseSRWLockExclusive(&g_wp_lock);
}

// Car windows. They are blended over the car and leave no depth, so the pixel's depth is the interior's. In
// their draws alpha blends to exactly 0, which no opaque draw writes: no shading from depth there.
constexpr D3DRENDERSTATETYPE kWpBlendStates[4] = {D3DRS_SEPARATEALPHABLENDENABLE, D3DRS_SRCBLENDALPHA, D3DRS_DESTBLENDALPHA, D3DRS_BLENDOPALPHA};
constexpr DWORD kWpBlendDefault[4] = {FALSE, D3DBLEND_ONE, D3DBLEND_ZERO, D3DBLENDOP_ADD};
constexpr DWORD kWpBlendZero[4] = {TRUE, D3DBLEND_ZERO, D3DBLEND_ZERO, D3DBLENDOP_ADD};
DWORD g_wp_game_blend[4] = {FALSE, D3DBLEND_ONE, D3DBLEND_ZERO, D3DBLENDOP_ADD};
bool g_wp_blend_ours = false;    // kWpBlendZero is on the device
bool g_wp_glass_bound = false;   // the game's shader is a car's glass
bool g_wp_relief_bound = false;  // the twin of a wall in relief is bound

// winpar::kEyeConstant for the next draw: the camera's position from the object's origin, from the draw's own
// WorldViewProj and World. Relative to the object, or 4 km from the city's origin a float's steps would show.
void WpSetEye(IDirect3DDevice9* device)
{
    float eye[4] = {};
    float vp[16] = {};
    double camera[3] = {}, direction[3] = {}, scale = 0.0;
    if (D5SolveViewProj(g_d5.vs_c, vp) && D5LooksLikeViewProj(vp) &&
        D5CameraOf(g_d5.vs_c[g_d5_wvp_register].v, camera, direction, &scale)) {
        for (int i = 0; i < 3; ++i) {
            const float* row = g_d5.vs_c[g_d5_world_register + i].v;
            eye[i] = static_cast<float>(row[0] * camera[0] + row[1] * camera[1] + row[2] * camera[2]);
        }
        eye[3] = 1.0f;
    }
    PfxSetPsConstants(device, winpar::kEyeConstant, eye, 1);
}

// Before a draw; scene: one of the scene's. Also at its end.
void WpBeforeDraw(IDirect3DDevice9* device, bool scene)
{
    if (g_wp_relief_bound) {
        WpSetEye(device);
    }
    const bool want = scene && g_wp_glass_bound && g_d5.blend != 0 && g_postfx_enable;
    if (want == g_wp_blend_ours) {
        return;
    }
    for (int i = 0; i < 4; ++i) {
        g_d5_set_render_state(device, kWpBlendStates[i], want ? kWpBlendZero[i] : g_wp_game_blend[i]);
    }
    g_wp_blend_ours = want;
}

// D5SetRenderState: true when the state is ours for now, and the game's value waits.
bool WpNoteBlendState(D3DRENDERSTATETYPE state, DWORD value)
{
    for (int i = 0; i < 4; ++i) {
        if (kWpBlendStates[i] == state) {
            g_wp_game_blend[i] = value;
            return g_wp_blend_ours;
        }
    }
    return false;
}

// Dlss5OnReset: render states go back to their defaults, textures off their stages.
void WpOnReset()
{
    std::memcpy(g_wp_game_blend, kWpBlendDefault, sizeof(g_wp_game_blend));
    g_wp_blend_ours = false;
    g_wp_height_bound_frame = -1;
}

// D5SetPixelShader, if WpWanted: the twin, or null.
IDirect3DPixelShader9* WpTwinFor(IDirect3DDevice9* device, const void* shader)
{
    g_wp_glass_bound = false;
    g_wp_relief_bound = false;
    if (shader == nullptr || g_wp_known == 0) {
        return nullptr;
    }
    AcquireSRWLockShared(&g_wp_lock);
    const WpEntry entry = *WpFind(shader);
    ReleaseSRWLockShared(&g_wp_lock);
    if (entry.shader != shader) {
        return nullptr;
    }
    g_wp_glass_bound = entry.kind == WP_CAR_GLASS;
    if (entry.kind != WP_WALL && entry.kind != WP_WALL_HEIGHTS) {
        return entry.twin;
    }
    if (!g_wp_on) {
        return nullptr;
    }
    if (entry.kind == WP_WALL_HEIGHTS && g_wp_height_bound_frame != g_d5_frame_index) {
        IDirect3DTexture9* map = WpHeightMap(device);
        if (map == nullptr) {
            return nullptr;
        }
        g_d5_set_texture(device, winpar::kHeightSampler, map);
        for (const D3DSAMPLERSTATETYPE filter : {D3DSAMP_MINFILTER, D3DSAMP_MAGFILTER, D3DSAMP_MIPFILTER}) {
            g_real_set_sampler_state != nullptr ? g_real_set_sampler_state(device, winpar::kHeightSampler, filter, D3DTEXF_LINEAR)
                                                : device->SetSamplerState(winpar::kHeightSampler, filter, D3DTEXF_LINEAR);
        }
        g_wp_height_bound_frame = g_d5_frame_index;
    }
    if (g_wp_bound_frame != g_d5_frame_index) {
        static bool said = false;
        if (!said) {
            said = true;
            Log("Windows: first frame with recessed windows (frame %ld)", static_cast<long>(g_d5_frame_index));
        }
        g_wp_bound_frame = g_d5_frame_index;
    }
    g_wp_relief_bound = entry.kind == WP_WALL_HEIGHTS && entry.twin != nullptr;
    return entry.twin;
}

bool WpGone()
{
    return g_wp_failed;
}

bool WpShowing()
{
    return g_wp_bound_frame == g_d5_frame_index;
}
