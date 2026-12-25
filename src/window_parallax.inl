// [Windows]: building windows set back into the wall (window_parallax.h has the shader side). Each
// glass shader the game creates gets a patched twin, bound in its place by D5SetPixelShader. The
// settings are literals in the twin; no device constant or texture changes.

#include "window_parallax.h"

bool g_wp_enable = false;
bool g_wp_on = true;             // the hotkey (toggles.inl)
float g_wp_depth = 0.12f;        // metres
float g_wp_shadow = 1.0f;

constexpr unsigned kWpSlots = 1024;   // a power of two, well above the shaders there are
struct WpEntry
{
    const void* shader;               // the game's; stays as a tombstone with a null twin
    IDirect3DPixelShader9* twin;
};
SRWLOCK g_wp_lock = SRWLOCK_INIT;
WpEntry g_wp_table[kWpSlots] = {};
int g_wp_used = 0;                    // slots taken, tombstones too
volatile LONG g_wp_known = 0;
SRWLOCK g_wp_compile_lock = SRWLOCK_INIT;
std::vector<std::uint32_t> g_wp_prologue[2];
bool g_wp_failed = false;
LONG g_wp_bound_frame = -1;

void LoadWindowsConfig(const char* ini_path)
{
    g_wp_enable = GetPrivateProfileIntA("Windows", "Enable", 0, ini_path) != 0;
    g_wp_depth = PfxReadFloat("Windows", "Depth", 0.12f, 0.02f, 0.5f, ini_path);
    g_wp_shadow = PfxReadFloat("Windows", "Shadow", 1.0f, 0.0f, 1.3f, ini_path);
    if (g_wp_enable) {
        Log("Windows: Enable=1 Depth=%.2f m Shadow=%.2f", static_cast<double>(g_wp_depth), static_cast<double>(g_wp_shadow));
    }
}

// The prologue for an atlas (1) or a plain texture (0), compiled at the first shader that needs it.
bool WpPrologue(int variant, std::vector<std::uint32_t>* out)
{
    AcquireSRWLockExclusive(&g_wp_compile_lock);
    if (g_wp_prologue[variant].empty() && !g_wp_failed) {
        char depth[32] = {};
        char shadow[32] = {};
        std::snprintf(depth, sizeof(depth), "%.4f", static_cast<double>(g_wp_depth));
        std::snprintf(shadow, sizeof(shadow), "%.4f", static_cast<double>(g_wp_shadow));
        const D3D_SHADER_MACRO defines[] = {{"DSF_ATLAS", variant != 0 ? "1" : "0"}, {"DEPTH", depth}, {"SHADOW", shadow}, {"FADE_START", "60.0"},
            {"FADE_END", "140.0"}, {nullptr, nullptr}};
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
            Log("Windows: %s shader part compiled (%.1f ms)", variant != 0 ? "atlas" : "plain texture", D5NowMs() - start);
        }
        D5SafeRelease(errors);
        D5SafeRelease(code);
    }
    *out = g_wp_prologue[variant];
    ReleaseSRWLockExclusive(&g_wp_compile_lock);
    return !out->empty();
}

unsigned WpSlot(const void* shader)
{
    return static_cast<unsigned>((reinterpret_cast<std::uintptr_t>(shader) >> 4) * 2654435761u >> 22) & (kWpSlots - 1);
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

// D5CreatePixelShader, with [Windows] Enable: every shader the game creates.
void WpNotePixelShader(IDirect3DDevice9* device, const void* shader, const DWORD* function)
{
    constexpr std::size_t kMaxTokens = 1 << 16;
    const auto* code = reinterpret_cast<const std::uint32_t*>(function);
    const std::size_t count = code[0] == winpar::kPs30 ? vsjitter::TokenCount(code, kMaxTokens) : 0;
    const int variant = count != 0 ? winpar::VariantOf(code, count) : -1;
    IDirect3DPixelShader9* twin = nullptr;
    std::vector<std::uint32_t> prologue;
    if (variant >= 0 && WpPrologue(variant, &prologue)) {
        std::vector<std::uint32_t> patched;
        const winpar::Result result = winpar::Patch(code, count, prologue.data(), prologue.size(), &patched);
        HRESULT hr = S_OK;
        if (result == winpar::kPatched) {
            hr = g_d5_create_pixel_shader(device, reinterpret_cast<const DWORD*>(patched.data()), reinterpret_cast<void**>(&twin));
            if (FAILED(hr)) {
                twin = nullptr;
            }
        }
        static volatile LONG lines = 0;
        if (InterlockedIncrement(&lines) <= 40) {
            Log("Windows: pixel shader %08lX (%s): %s, 0x%08lX", static_cast<unsigned long>(D5HashBytecode(function)), variant != 0 ? "atlas" : "plain",
                winpar::ResultName(result), static_cast<unsigned long>(hr));
        }
    }
    IDirect3DPixelShader9* old = nullptr;
    AcquireSRWLockExclusive(&g_wp_lock);
    WpEntry* entry = WpFind(shader);
    if (entry->shader == shader) {
        old = entry->twin;            // a released shader's address, reused
        entry->twin = twin;
        twin = nullptr;
    } else if (twin != nullptr && g_wp_used < static_cast<int>(kWpSlots) / 2) {
        *entry = {shader, twin};
        ++g_wp_used;
        twin = nullptr;
        InterlockedIncrement(&g_wp_known);
    }
    ReleaseSRWLockExclusive(&g_wp_lock);
    D5SafeRelease(old);
    D5SafeRelease(twin);              // no room
}

// D5SetPixelShader, with [Windows] Enable and its key on: the twin, or null.
IDirect3DPixelShader9* WpTwinFor(const void* shader)
{
    if (shader == nullptr || g_wp_known == 0) {
        return nullptr;
    }
    AcquireSRWLockShared(&g_wp_lock);
    IDirect3DPixelShader9* twin = WpFind(shader)->twin;
    ReleaseSRWLockShared(&g_wp_lock);
    if (twin != nullptr && g_wp_bound_frame != g_d5_frame_index) {
        static bool said = false;
        if (!said) {
            said = true;
            Log("Windows: first frame with recessed windows (frame %ld)", static_cast<long>(g_d5_frame_index));
        }
        g_wp_bound_frame = g_d5_frame_index;
    }
    return twin;
}

bool WpGone()
{
    return g_wp_failed;
}

bool WpShowing()
{
    return g_wp_bound_frame == g_d5_frame_index;
}
