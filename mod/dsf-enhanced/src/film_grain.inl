// [Grain] (docs/postfx.md): less of the film grain. The graded tone map (PostProcess_Enable's, or the
// console's in the game's files) multiplies the picture with a 128x128 noise texture repeated over the
// screen: g *= noise / dot(g, g_NoiseParams3) * g_NoiseParams2.x + g_NoiseParams2.z. It comes after FSR,
// and the sharpening makes more of it. Removal scales g_NoiseParams2.x for that draw alone, 1 takes all of
// it away; the colours, the bloom and the vignette stay as they are. What is left at 0.9 is under one level
// of 255 and keeps the sky from banding. The game's own tone map has no grain: nothing to do there.

bool g_grain_enable = false;
bool g_grain_on = true;
float g_grain_removal = 0.9f;

SRWLOCK g_grain_lock = SRWLOCK_INIT;
std::unordered_map<const void*, int> g_grain_shaders;   // the register of g_NoiseParams2
volatile LONG g_grain_known = 0;     // shaders ever added: SetPixelShader looks only once there is one
int g_grain_register = -1;           // of the shader now set, -1: it has no grain (render thread)
float g_grain_saved[4] = {};
LONG g_grain_frame = -1;             // the last frame with a draw changed

void LoadGrainConfig(const char* ini_path)
{
    g_grain_enable = GetPrivateProfileIntA("Grain", "Enable", 0, ini_path) != 0;
    g_grain_removal = PfxReadFloat("Grain", "Removal", 0.9f, 0.0f, 1.0f, ini_path);
    if (g_grain_enable) {
        Log("Grain: Enable=1 Removal=%.2f of the tone map's film grain", static_cast<double>(g_grain_removal));
    }
}

// D5CreatePixelShader, with [Grain] Enable: every shader the game creates.
void GrainNotePixelShader(const void* shader, const DWORD* function)
{
    const int index = pfx::FindFloatRegister(function, "g_NoiseParams2");
    AcquireSRWLockExclusive(&g_grain_lock);
    if (index >= 0) {
        g_grain_shaders[shader] = index;
        InterlockedIncrement(&g_grain_known);
    } else {
        g_grain_shaders.erase(shader);   // a released shader's address, reused
    }
    ReleaseSRWLockExclusive(&g_grain_lock);
}

// D5SetPixelShader: the game's shader (ours in its place reads the same register).
void GrainSetPixelShader(const void* shader)
{
    g_grain_register = -1;
    if (shader == nullptr || g_grain_known == 0) {
        return;
    }
    AcquireSRWLockShared(&g_grain_lock);
    const auto found = g_grain_shaders.find(shader);
    if (found != g_grain_shaders.end()) {
        g_grain_register = found->second;
    }
    ReleaseSRWLockShared(&g_grain_lock);
}

// Around the game's draw. True: GrainAfterDraw puts the game's value back.
bool GrainBeforeDraw(IDirect3DDevice9* device)
{
    if (g_grain_register < 0 || !g_grain_on || g_grain_removal <= 0.0f) {
        return false;
    }
    const UINT index = static_cast<UINT>(g_grain_register);
    if (FAILED(device->GetPixelShaderConstantF(index, g_grain_saved, 1))) {
        return false;
    }
    const float less[4] = {g_grain_saved[0] * (1.0f - g_grain_removal), g_grain_saved[1], g_grain_saved[2], g_grain_saved[3]};
    static bool said = false;
    if (!said) {
        said = true;
        Log("Grain: the tone map's amount in c%u is %.3f, drawn with %.3f (frame %ld)", index, static_cast<double>(g_grain_saved[0]),
            static_cast<double>(less[0]), static_cast<long>(g_d5_frame_index));
    }
    PfxSetPsConstants(device, index, less, 1);
    g_grain_frame = g_d5_frame_index;
    return true;
}

void GrainAfterDraw(IDirect3DDevice9* device)
{
    PfxSetPsConstants(device, static_cast<UINT>(g_grain_register), g_grain_saved, 1);
}

bool GrainShowing()
{
    return g_grain_frame == g_d5_frame_index;
}
