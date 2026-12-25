// [Grain] (src/film_grain.inl), outside the game: this exe stands in for Driver.exe. A shader with the
// graded tone map's noise line draws a checkerboard of noise; with the mod its contrast must be a tenth,
// a shader without g_NoiseParams2 must keep all of it, and the game's constant must be as it was.
// Usage: film_grain_test.exe <dsf_enhanced.asi>. It uses the d3d9.dll beside it, if any (DXVK).
#define NOMINMAX
#include <windows.h>
#include <d3d9.h>
#include <d3dcompiler.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>

namespace {

IDirect3DDevice9* g_device = nullptr;
IDirect3DSurface9* g_read = nullptr;
int g_failures = 0;

constexpr float kNoise[4] = {0.25f, 0.3f, 1.0f, 0.0f};   // as the game sets them

const char kShader[] = R"(
sampler2D g_samNoise : register(s5);
float4 g_NoiseParams2 : register(c2);
float4 main(float2 uv : TEXCOORD0) : COLOR0
{
    float n = tex2D(g_samNoise, uv).x * 2 - 1;
    return float4((0.5 * (n * g_NoiseParams2.x + g_NoiseParams2.z)).xxx, 1);
}
)";

void Check(bool ok, const char* what, int got)
{
    if (!ok) {
        std::printf("FAIL: %s (%d)\n", what, got);
        ++g_failures;
    }
}

IDirect3DPixelShader9* Compile(const char* constant)
{
    using CompileFn = HRESULT(WINAPI*)(LPCVOID, SIZE_T, LPCSTR, const D3D_SHADER_MACRO*, ID3DInclude*, LPCSTR, LPCSTR, UINT, UINT, ID3DBlob**, ID3DBlob**);
    const auto compile = reinterpret_cast<CompileFn>(GetProcAddress(LoadLibraryA("d3dcompiler_47.dll"), "D3DCompile"));
    const D3D_SHADER_MACRO defines[] = {{"g_NoiseParams2", constant}, {nullptr, nullptr}};
    ID3DBlob* code = nullptr;
    ID3DBlob* errors = nullptr;
    IDirect3DPixelShader9* shader = nullptr;
    if (SUCCEEDED(compile(kShader, sizeof(kShader) - 1, "test", defines, nullptr, "main", "ps_3_0", 0, 0, &code, &errors))) {
        g_device->CreatePixelShader(static_cast<const DWORD*>(code->GetBufferPointer()), &shader);
    }
    return shader;
}

// The difference between a light and a dark texel of the noise, 0-255.
int Contrast(IDirect3DPixelShader9* shader, int draw)
{
    struct { float x, y, z, w, u, v; } quad[4] = {{0, 0, 0, 1, 0, 0}, {64, 0, 0, 1, 1, 0}, {0, 64, 0, 1, 0, 1}, {64, 64, 0, 1, 1, 1}};
    const WORD order[4] = {0, 1, 2, 3};
    IDirect3DVertexBuffer9* vertices = nullptr;
    IDirect3DIndexBuffer9* indices = nullptr;
    void* data = nullptr;
    g_device->CreateVertexBuffer(sizeof(quad), 0, D3DFVF_XYZRHW | D3DFVF_TEX1, D3DPOOL_MANAGED, &vertices, nullptr);
    vertices->Lock(0, 0, &data, 0);
    std::memcpy(data, quad, sizeof(quad));
    vertices->Unlock();
    g_device->CreateIndexBuffer(sizeof(order), 0, D3DFMT_INDEX16, D3DPOOL_MANAGED, &indices, nullptr);
    indices->Lock(0, 0, &data, 0);
    std::memcpy(data, order, sizeof(order));
    indices->Unlock();
    g_device->BeginScene();
    g_device->SetFVF(D3DFVF_XYZRHW | D3DFVF_TEX1);
    g_device->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    g_device->SetRenderState(D3DRS_ZENABLE, FALSE);
    g_device->SetPixelShader(shader);
    g_device->SetPixelShaderConstantF(2, kNoise, 1);   // after the shader, as well as before it
    g_device->SetStreamSource(0, vertices, 0, sizeof(quad[0]));
    g_device->SetIndices(indices);
    switch (draw) {
    case 0: g_device->DrawPrimitive(D3DPT_TRIANGLESTRIP, 0, 2); break;
    case 1: g_device->DrawIndexedPrimitive(D3DPT_TRIANGLESTRIP, 0, 0, 4, 0, 2); break;
    case 2: g_device->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, quad, sizeof(quad[0])); break;
    default: g_device->DrawIndexedPrimitiveUP(D3DPT_TRIANGLESTRIP, 0, 4, 2, order, D3DFMT_INDEX16, quad, sizeof(quad[0])); break;
    }
    float after[4] = {};
    g_device->GetPixelShaderConstantF(2, after, 1);
    Check(std::memcmp(after, kNoise, sizeof(after)) == 0, "the game's constant is put back, draw", draw);
    g_device->EndScene();
    IDirect3DSurface9* back = nullptr;
    g_device->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &back);
    int contrast = -1;
    D3DLOCKED_RECT rect = {};
    if (SUCCEEDED(g_device->GetRenderTargetData(back, g_read)) && SUCCEEDED(g_read->LockRect(&rect, nullptr, D3DLOCK_READONLY))) {
        const auto* row = static_cast<const unsigned char*>(rect.pBits) + 16 * rect.Pitch;
        contrast = std::abs(static_cast<int>(row[16 * 4]) - static_cast<int>(row[48 * 4]));
        g_read->UnlockRect();
    }
    back->Release();
    g_device->Present(nullptr, nullptr, nullptr, nullptr);
    vertices->Release();
    indices->Release();
    return contrast;
}

}  // namespace

int main(int argc, char** argv)
{
    if (argc < 2) {
        std::printf("usage: film_grain_test.exe <dsf_enhanced.asi>\n");
        return 2;
    }
    char path[MAX_PATH] = {};
    GetModuleFileNameA(nullptr, path, MAX_PATH);
    std::string dir = path;
    dir.resize(dir.rfind('\\') + 1);
    SetCurrentDirectoryA(dir.c_str());
    DeleteFileA((dir + "dsf_enhanced.log").c_str());
    FILE* ini = nullptr;
    fopen_s(&ini, (dir + "dsf_enhanced.ini").c_str(), "wb");
    std::fputs("[General]\r\nLog=1\r\n[Grain]\r\nEnable=1\r\nRemoval=0.9\r\n", ini);
    std::fclose(ini);
    if (LoadLibraryA(argv[1]) == nullptr) {
        std::printf("FAIL: the asi did not load (%lu)\n", GetLastError());
        return 1;
    }
    // It hooks on a thread of its own: until its log says so.
    for (const DWORD start = GetTickCount(); GetTickCount() - start < 10000; Sleep(20)) {
        char text[16384] = {};
        FILE* log = nullptr;
        if (fopen_s(&log, (dir + "dsf_enhanced.log").c_str(), "rb") == 0 && log != nullptr) {
            std::fread(text, 1, sizeof(text) - 1, log);
            std::fclose(log);
        }
        if (std::strstr(text, "patched Direct3DCreate9 import") != nullptr) {
            break;
        }
    }
    const HWND window = CreateWindowA("STATIC", "film grain test", WS_OVERLAPPEDWINDOW, 0, 0, 64, 64, nullptr, nullptr, nullptr, nullptr);
    IDirect3D9* d3d = Direct3DCreate9(D3D_SDK_VERSION);
    D3DPRESENT_PARAMETERS pp = {};
    pp.Windowed = TRUE;
    pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
    pp.BackBufferWidth = 64;
    pp.BackBufferHeight = 64;
    pp.BackBufferFormat = D3DFMT_X8R8G8B8;
    pp.PresentationInterval = D3DPRESENT_INTERVAL_IMMEDIATE;
    if (d3d == nullptr || FAILED(d3d->CreateDevice(0, D3DDEVTYPE_HAL, window, D3DCREATE_HARDWARE_VERTEXPROCESSING, &pp, &g_device))) {
        std::printf("FAIL: no D3D9 device\n");
        return 1;
    }
    g_device->CreateOffscreenPlainSurface(64, 64, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &g_read, nullptr);

    // Two texels: noise -1 and 1.
    IDirect3DTexture9* noise = nullptr;
    g_device->CreateTexture(2, 1, 1, 0, D3DFMT_X8R8G8B8, D3DPOOL_MANAGED, &noise, nullptr);
    D3DLOCKED_RECT rect = {};
    noise->LockRect(0, &rect, nullptr, 0);
    static_cast<DWORD*>(rect.pBits)[0] = 0xFF000000;
    static_cast<DWORD*>(rect.pBits)[1] = 0xFFFFFFFF;
    noise->UnlockRect(0);
    g_device->SetTexture(5, noise);

    IDirect3DPixelShader9* grain = Compile("g_NoiseParams2");
    IDirect3DPixelShader9* other = Compile("g_OtherParams");
    if (grain == nullptr || other == nullptr) {
        std::printf("FAIL: the test's shaders did not compile\n");
        return 1;
    }
    int less = 0, all = 0;
    for (int draw = 0; draw < 4; ++draw) {
        less = Contrast(grain, draw);
        Check(std::abs(less - 6) <= 1, "a tenth of the grain is left (6 levels of 64)", less);
        all = Contrast(other, draw);
        Check(std::abs(all - 64) <= 1, "a shader without g_NoiseParams2 stays as it was", all);
    }
    g_device->SetPixelShader(nullptr);
    if (g_failures == 0) {
        std::printf("film_grain_test: ok (noise %d levels, without the mod's hand %d)\n", less, all);
    }
    std::fflush(stdout);
    ExitProcess(g_failures == 0 ? 0 : 1);   // past the asi's threads
}
