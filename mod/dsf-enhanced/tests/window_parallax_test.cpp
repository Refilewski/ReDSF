// [Windows] (src/window_parallax.h). With no arguments: both prologues compile and splice into a
// shader laid out like the game's. With .bin files (pixel shaders from the game's packages): patches
// each, and creates it on a Direct3D 9 device. --gpu <shader.bin> <atlas.dds> <folder> [depth] [shadow] [heights.dds] [relief]:
// draws a wall with the shader before and after, from the front and along the street, into .bmp files.

#include <windows.h>
#include <d3d9.h>
#include <d3dcommon.h>

#include <cmath>
#include <cstdio>
#include <fstream>
#include <iterator>
#include <string>

#undef min
#undef max
#include "../src/window_parallax.h"

namespace {

using D3DCompileFn = HRESULT (WINAPI*)(const void*, SIZE_T, const char*, const D3D_SHADER_MACRO*, void*, const char*, const char*, UINT, UINT,
    ID3DBlob**, ID3DBlob**);
using D3DDisassembleFn = HRESULT (WINAPI*)(const void*, SIZE_T, UINT, const char*, ID3DBlob**);
using Code = std::vector<std::uint32_t>;

D3DCompileFn g_compile = nullptr;
D3DDisassembleFn g_disassemble = nullptr;
int g_failed = 0;

void Check(bool ok, const char* what)
{
    if (!ok) {
        ++g_failed;
        std::printf("FAILED: %s\n", what);
    }
}

Code Compile(const char* source, const char* profile, const D3D_SHADER_MACRO* defines)
{
    ID3DBlob* code = nullptr;
    ID3DBlob* errors = nullptr;
    const HRESULT hr = g_compile(source, std::strlen(source), "test", defines, nullptr, "main", profile, 0, 0, &code, &errors);
    if (FAILED(hr)) {
        std::printf("%s\n", errors != nullptr ? static_cast<const char*>(errors->GetBufferPointer()) : "compile failed");
        ++g_failed;
        return {};
    }
    const auto* p = static_cast<const std::uint32_t*>(code->GetBufferPointer());
    return Code(p, p + code->GetBufferSize() / 4);
}

std::string Disassemble(const Code& code)
{
    ID3DBlob* text = nullptr;
    if (FAILED(g_disassemble(code.data(), code.size() * 4, 0, nullptr, &text))) {
        return {};
    }
    return std::string(static_cast<const char*>(text->GetBufferPointer()));
}

using Prologues = Code[winpar::kVariants];

Code Prologue(int variant, const char* depth, const char* shadow, const char* relief)
{
    const D3D_SHADER_MACRO defines[] = {{"DSF_ATLAS", variant != winpar::kPlain ? "1" : "0"}, {"DSF_HEIGHT", variant == winpar::kHeight ? "1" : "0"},
        {"DEPTH", depth}, {"SHADOW", shadow}, {"RELIEF", relief}, {"HEIGHT_STEPS", "24"}, {"FADE_START", "60.0"}, {"FADE_END", "140.0"}, {nullptr, nullptr}};
    return Compile(winpar::kPrologueSource, "ps_3_0", defines);
}

// The two ways the game's building shaders read the facade, cut down.
constexpr char kBody[] = R"hlsl(
sampler2D g_samDiffuseMap : register(s1);
samplerCUBE g_samCubeMap : register(s0);
sampler2D g_samNormalPerturbation : register(s3);
float4 k : register(c0);
float4 main(float4 uv : TEXCOORD0, float3 n : TEXCOORD1, float4 view : TEXCOORD2, float2 z : TEXCOORD15) : COLOR
{
    float2 f = frac(uv.xy);
#if DSF_ATLAS
    float2 q = uv.xy * k.x;
    float2 x = ddx(q), y = ddy(q);
    float4 a = tex2Dlod(g_samDiffuseMap, float4(f * 0.02734375 + uv.zw, 0, log2(dot(abs(x), 1) * dot(abs(y), 1))));
#else
    float4 a = tex2D(g_samDiffuseMap, uv.xy);
#endif
    float r = tex2D(g_samNormalPerturbation, (uv.xy - f) * k.y).x;
    return float4(lerp(a.rgb + texCUBE(g_samCubeMap, reflect(view.xyz, n + r)).rgb * a.a, k.z, view.w), 1 - z.x / z.y);
}
)hlsl";

// A car's paint and its glass, cut down.
constexpr char kCar[] = R"hlsl(
samplerCUBE g_samCubeMap : register(s1);
float g_hCubemapLuminanceBoost : register(c0);
float4 main(float4 view : TEXCOORD2, float opacity : TEXCOORD3, float2 z : TEXCOORD15) : COLOR
{
    float3 c = texCUBE(g_samCubeMap, view.xyz).rgb * g_hCubemapLuminanceBoost;
    return float4(c, GLASS ? opacity : 1 - z.x / z.y);
}
)hlsl";

void SelfTest(const Prologues& prologue)
{
    for (int glass = 0; glass < 2; ++glass) {
        const D3D_SHADER_MACRO defines[] = {{"GLASS", glass != 0 ? "1" : "0"}, {nullptr, nullptr}};
        const Code body = Compile(kCar, "ps_3_0", defines);
        Code out;
        Check(winpar::CarPaint(body.data(), body.size(), &out) == (glass != 0 ? winpar::kCarGlass : winpar::kCarPaint), "car material");
        const std::string before = Disassemble(body), after = Disassemble(out);
        Check(glass != 0 ? out.empty() : before != after && after.find("???") == std::string::npos, "car paint gets its own shader, glass does not");
        Check(winpar::VariantOf(body.data(), body.size(), true) < 0, "a car is not a wall");
    }
    for (int atlas = 0; atlas < winpar::kVariants; ++atlas) {
        const D3D_SHADER_MACRO defines[] = {{"DSF_ATLAS", atlas != 0 ? "1" : "0"}, {nullptr, nullptr}};
        const Code body = Compile(kBody, "ps_3_0", defines);
        if (body.empty()) {
            return;
        }
        Check(winpar::VariantOf(body.data(), body.size(), atlas == winpar::kHeight) == atlas, "variant");
        Code out;
        const winpar::Result result = winpar::Patch(body.data(), body.size(), prologue[atlas].data(), prologue[atlas].size(), &out);
        Check(result == winpar::kPatched, winpar::ResultName(result));
        if (result != winpar::kPatched) {
            std::printf("%s\n", Disassemble(body).c_str());
            continue;
        }
        const std::string text = Disassemble(out);
        Check(!text.empty() && text.find("???") == std::string::npos, "the patched shader disassembles");
        Check(text.find("oC0.w") != std::string::npos, "alpha is written");
        Code again;
        Check(winpar::Patch(prologue[atlas].data(), prologue[atlas].size(), prologue[atlas].data(), prologue[atlas].size(), &again) ==
            winpar::kNotGlass && again.empty(), "another shader is left alone");
    }
}

std::string ReadBytes(const char* path)
{
    std::ifstream file(path, std::ios::binary);
    return std::string((std::istreambuf_iterator<char>(file)), std::istreambuf_iterator<char>());
}

Code ReadShader(const char* path)
{
    const std::string bytes = ReadBytes(path);
    Code code(bytes.size() / 4);
    if (!code.empty()) {
        std::memcpy(code.data(), bytes.data(), code.size() * 4);
    }
    return code;
}

IDirect3DDevice9* CreateDevice(UINT width, UINT height)
{
    IDirect3D9* d3d = Direct3DCreate9(D3D_SDK_VERSION);
    HWND window = CreateWindowA("STATIC", "", WS_POPUP, 0, 0, 64, 64, nullptr, nullptr, nullptr, nullptr);
    D3DPRESENT_PARAMETERS pp = {};
    pp.Windowed = TRUE;
    pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
    pp.BackBufferFormat = D3DFMT_A8R8G8B8;
    pp.BackBufferWidth = width;
    pp.BackBufferHeight = height;
    pp.hDeviceWindow = window;
    IDirect3DDevice9* device = nullptr;
    if (d3d == nullptr || FAILED(d3d->CreateDevice(0, D3DDEVTYPE_HAL, window, D3DCREATE_HARDWARE_VERTEXPROCESSING, &pp, &device))) {
        return nullptr;
    }
    return device;
}

constexpr char kWallVs[] = R"hlsl(
float4 vp[4] : register(c0); float4 camera : register(c4); float4 normal : register(c5); float4 tile : register(c6);
struct O { float4 p : POSITION; float4 c : COLOR0; float4 uv : TEXCOORD0; float3 n : TEXCOORD1; float4 v : TEXCOORD2;
    float2 l : TEXCOORD5; float4 d : TEXCOORD6; float3 s : TEXCOORD9; float2 z : TEXCOORD15; };
O main(float3 p : POSITION, float2 uv : TEXCOORD0)
{
    O o; float4 q = float4(p, 1);
    o.p = float4(dot(q, vp[0]), dot(q, vp[1]), dot(q, vp[2]), dot(q, vp[3]));
    o.c = 1; o.uv = float4(uv, tile.xy); o.n = normal.xyz; o.v = float4(camera.xyz - p, 0);
    o.l = 0.5; o.d = 0; o.s = 0; o.z = o.p.zw; return o;
}
)hlsl";

constexpr UINT kWidth = 1280;
constexpr UINT kHeight = 720;

IDirect3DTexture9* LoadDds(IDirect3DDevice9* device, const char* path, D3DFORMAT format, UINT block, UINT block_bytes)
{
    const std::string dds = ReadBytes(path);
    UINT header[8] = {};
    if (dds.size() > 128) {
        std::memcpy(header, dds.data(), sizeof(header));
    }
    const UINT height = header[3], width = header[4];
    const UINT mips = std::max<UINT>(header[7], 1);
    IDirect3DTexture9* texture = nullptr;
    if (FAILED(device->CreateTexture(width, height, mips, 0, format, D3DPOOL_MANAGED, &texture, nullptr))) {
        std::printf("no texture for %s\n", path);
        return nullptr;
    }
    std::size_t at = 128;
    for (UINT m = 0; m < mips; ++m) {
        const UINT bw = std::max<UINT>((width >> m) / block, 1), bh = std::max<UINT>((height >> m) / block, 1);
        if (at + static_cast<std::size_t>(bw) * bh * block_bytes > dds.size()) {
            std::printf("%s ends at mip level %u\n", path, m);
            return nullptr;
        }
        D3DLOCKED_RECT r = {};
        texture->LockRect(m, &r, nullptr, 0);
        for (UINT y = 0; y < bh; ++y) {
            std::memcpy(static_cast<char*>(r.pBits) + y * r.Pitch, dds.data() + at + static_cast<std::size_t>(y) * bw * block_bytes, bw * block_bytes);
        }
        texture->UnlockRect(m);
        at += static_cast<std::size_t>(bw) * bh * block_bytes;
    }
    return texture;
}

// For shaders with the constants of the city's most common glass shader (c0-c12, s0 facade, s1 cube).
int GpuTest(const char* shader_path, const char* dds_path, const std::string& folder, const Prologues& prologue, const char* heights_path)
{
    IDirect3DDevice9* device = CreateDevice(kWidth, kHeight);
    if (device == nullptr) {
        std::printf("no Direct3D 9 device\n");
        return 1;
    }
    const Code original = ReadShader(shader_path);
    const int variant = winpar::VariantOf(original.data(), original.size(), heights_path != nullptr);
    Code patched;
    if (variant < winpar::kAtlas ||
        winpar::Patch(original.data(), original.size(), prologue[variant].data(), prologue[variant].size(), &patched) != winpar::kPatched) {
        std::printf("not an atlas shader\n");
        return 1;
    }
    winpar::Shader parsed;
    const bool marks = winpar::Parse(original.data(), original.size(), &parsed) && winpar::DepthInAlpha(original.data(), parsed);
    IDirect3DPixelShader9* ps[2] = {};
    const HRESULT h0 = device->CreatePixelShader(reinterpret_cast<const DWORD*>(original.data()), &ps[0]);
    const HRESULT h1 = device->CreatePixelShader(reinterpret_cast<const DWORD*>(patched.data()), &ps[1]);
    const Code vs_code = Compile(kWallVs, "vs_3_0", nullptr);
    IDirect3DVertexShader9* vs = nullptr;
    if (!vs_code.empty()) {
        device->CreateVertexShader(reinterpret_cast<const DWORD*>(vs_code.data()), &vs);
    }
    if (FAILED(h0) || FAILED(h1) || vs == nullptr) {
        std::printf("shader creation: %08lX %08lX\n", h0, h1);
        return 1;
    }

    IDirect3DTexture9* facade = LoadDds(device, dds_path, D3DFMT_DXT5, 4, 16);
    IDirect3DTexture9* heights = heights_path != nullptr ? LoadDds(device, heights_path, D3DFMT_A8L8, 1, 2) : nullptr;
    if (facade == nullptr || (heights_path != nullptr && heights == nullptr)) {
        return 1;
    }
    IDirect3DTexture9* grey = nullptr;
    IDirect3DCubeTexture9* cube = nullptr;
    D3DLOCKED_RECT one = {};
    device->CreateTexture(1, 1, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &grey, nullptr);
    grey->LockRect(0, &one, nullptr, 0);
    *static_cast<DWORD*>(one.pBits) = 0xFF808080;
    grey->UnlockRect(0);
    device->CreateCubeTexture(1, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &cube, nullptr);
    for (int f = 0; f < 6; ++f) {
        cube->LockRect(static_cast<D3DCUBEMAP_FACES>(f), 0, &one, nullptr, 0);
        *static_cast<DWORD*>(one.pBits) = 0xFF90A8C0;
        cube->UnlockRect(static_cast<D3DCUBEMAP_FACES>(f), 0);
    }
    for (DWORD s = 0; s < 8; ++s) {
        device->SetTexture(s, grey);
        device->SetSamplerState(s, D3DSAMP_MINFILTER, D3DTEXF_LINEAR);
        device->SetSamplerState(s, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR);
        device->SetSamplerState(s, D3DSAMP_MIPFILTER, D3DTEXF_LINEAR);
    }
    device->SetTexture(0, facade);
    device->SetTexture(1, cube);
    device->SetTexture(2, cube);   // m032: s1 the detail map, s2 the cube
    if (heights != nullptr) {
        device->SetTexture(winpar::kHeightSampler, heights);
        for (const D3DSAMPLERSTATETYPE state : {D3DSAMP_MINFILTER, D3DSAMP_MAGFILTER, D3DSAMP_MIPFILTER}) {
            device->SetSamplerState(winpar::kHeightSampler, state, D3DTEXF_LINEAR);
        }
    }
    // The second time around the scene goes to a target like the game's, for the sign of its alpha.
    IDirect3DTexture9* float_texture = nullptr;
    IDirect3DSurface9* float_target = nullptr;
    IDirect3DSurface9* float_copy = nullptr;
    device->CreateTexture(kWidth, kHeight, 1, D3DUSAGE_RENDERTARGET, D3DFMT_A16B16G16R16F, D3DPOOL_DEFAULT, &float_texture, nullptr);
    float_texture->GetSurfaceLevel(0, &float_target);
    device->CreateOffscreenPlainSurface(kWidth, kHeight, D3DFMT_A16B16G16R16F, D3DPOOL_SYSTEMMEM, &float_copy, nullptr);
    device->SetVertexShader(vs);
    device->SetFVF(D3DFVF_XYZ | D3DFVF_TEX1);
    device->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    device->SetRenderState(D3DRS_ZENABLE, FALSE);

    // A wall in the plane z = 0, 4 m tiles, seen from +z; the light comes from above and the front.
    const float constants[13][4] = {{1.6f, 1.5f, 1.2f, 0}, {0, 0, 0, 0}, {-0.4f, -0.6f, -0.6f, 0}, {-0.4f, -0.6f, -0.6f, 0}, {0, -1, 0, 0},
        {0.1f, 0.1f, 0.1f, 0}, {1.0f, 1.05f, 1.15f, 0}, {20, 0, 0, 0}, {0.2f, 0, 0, 0}, {0.5f, 0, 0, 0}, {1, 1, 1, 1}, {0.01f, 0, 0, 0}, {0, 0, 0, 0}};
    device->SetPixelShaderConstantF(0, constants[0], 13);
    const float normal[4] = {0, 0, 1, 0};
    device->SetVertexShaderConstantF(5, normal, 1);
    // The last view: every tile smeared across from one of its columns, as on the sides of bay windows.
    const struct { const char* name; float x, y, z, yaw; bool smeared; } views[] = {
        {"front", 2, 4, 9, 0, false}, {"street", -14, 2, 5, 0.95f, false}, {"smeared", 2, 4, 9, 0, true}, {"moved", 2.5f, 4, 9, 0, true}};
    std::vector<DWORD> still;   // the smeared view, for the one half a metre (24 pixels) further along the wall
    IDirect3DSurface9* back = nullptr;
    IDirect3DSurface9* copy = nullptr;
    device->GetRenderTarget(0, &back);
    device->CreateOffscreenPlainSurface(kWidth, kHeight, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM, &copy, nullptr);
    const int tiles[][2] = {{1, 1}, {3, 22}, {15, 4}, {9, 21}, {27, 7}, {19, 22}};
    for (const auto& view : views) {
        std::vector<DWORD> pixels[2];
        std::size_t negative[2] = {};
        for (int pass = 0; pass < 4; ++pass) {
            const int which = pass & 1;
            device->SetRenderTarget(0, pass < 2 ? back : float_target);
            const float c = std::cos(view.yaw), s = std::sin(view.yaw);
            const float f = 1.2f, aspect = static_cast<float>(kWidth) / kHeight, zn = 0.1f;
            // Right (c, 0, s), forward (s, 0, -c).
            const float rd = -(c * view.x + s * view.z), fd = -(s * view.x - c * view.z);
            const float vp[4][4] = {{c * f / aspect, 0, s * f / aspect, rd * f / aspect}, {0, f, 0, -view.y * f}, {s, 0, -c, fd - zn}, {s, 0, -c, fd}};
            device->SetVertexShaderConstantF(0, vp[0], 4);
            const float camera[4] = {view.x, view.y, view.z, 0};
            device->SetVertexShaderConstantF(4, camera, 1);
            const float eye[4] = {view.x, view.y, view.z, 1};
            device->SetPixelShaderConstantF(winpar::kEyeConstant, eye, 1);
            device->SetPixelShader(ps[which]);
            device->Clear(0, nullptr, D3DCLEAR_TARGET, 0xFF8090A0, 1, 0);
            device->BeginScene();
            for (int i = 0; i < 12; ++i) {
                const int* t = tiles[i % 6];
                const float tile[4] = {(t[0] * 128 + 8) / 4096.0f, (t[1] * 128 + 8) / 4096.0f, 0, 0};
                device->SetVertexShaderConstantF(6, tile, 1);
                const float x0 = -12.0f + i * 4.0f, x1 = x0 + 4.0f, h = 12.0f;
                const float u0 = view.smeared ? 0.1f + 0.07f * i : 0.0f, u1 = view.smeared ? u0 : 1.0f;
                const float quad[4][5] = {{x0, 0, 0, u0, 3}, {x1, 0, 0, u1, 3}, {x0, h, 0, u0, 0}, {x1, h, 0, u1, 0}};
                device->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, quad, sizeof(quad[0]));
            }
            device->EndScene();
            if (pass >= 2) {
                D3DLOCKED_RECT r = {};
                device->GetRenderTargetData(float_target, float_copy);
                float_copy->LockRect(&r, nullptr, D3DLOCK_READONLY);
                for (UINT y = 0; y < kHeight; ++y) {
                    const auto* row = reinterpret_cast<const std::uint16_t*>(static_cast<const char*>(r.pBits) + y * r.Pitch);
                    for (UINT x = 0; x < kWidth; ++x) {
                        negative[which] += row[x * 4 + 3] >> 15;
                    }
                }
                float_copy->UnlockRect();
                continue;
            }
            device->GetRenderTargetData(back, copy);
            D3DLOCKED_RECT r = {};
            copy->LockRect(&r, nullptr, D3DLOCK_READONLY);
            for (UINT y = 0; y < kHeight; ++y) {
                const auto* row = reinterpret_cast<const DWORD*>(static_cast<const char*>(r.pBits) + y * r.Pitch);
                pixels[which].insert(pixels[which].end(), row, row + kWidth);
            }
            copy->UnlockRect();
            const BITMAPFILEHEADER bf = {0x4D42, static_cast<DWORD>(54 + kWidth * kHeight * 4), 0, 0, 54};
            const BITMAPINFOHEADER bi = {40, static_cast<LONG>(kWidth), -static_cast<LONG>(kHeight), 1, 32, BI_RGB, 0, 0, 0, 0, 0};
            std::ofstream out(folder + "\\" + view.name + (which == 0 ? "_before.bmp" : "_after.bmp"), std::ios::binary);
            out.write(reinterpret_cast<const char*>(&bf), sizeof(bf));
            out.write(reinterpret_cast<const char*>(&bi), sizeof(bi));
            out.write(reinterpret_cast<const char*>(pixels[which].data()), static_cast<std::streamsize>(pixels[which].size() * 4));
        }
        std::size_t changed = 0;
        for (std::size_t i = 0; i < pixels[0].size(); ++i) {
            changed += pixels[0][i] != pixels[1][i] ? 1 : 0;
        }
        std::printf("%s: %.1f%% of the pixels changed, alpha below 0 in %.1f%% (the game's shader %.1f%%)\n", view.name,
            100.0 * changed / pixels[0].size(), 100.0 * negative[1] / pixels[0].size(), 100.0 * negative[0] / pixels[0].size());
        Check(negative[0] == 0 && (negative[1] != 0) == marks, "only the patched shader marks the glass, and only where alpha is no opacity");
        // Neighbours along the wall: the same colour in the game's smear, not in the rebuilt texture.
        double along[2] = {};
        for (int which = 0; which < 2; ++which) {
            for (std::size_t i = 1; i < pixels[which].size(); ++i) {
                along[which] += std::abs(static_cast<int>(pixels[which][i] >> 8 & 0xFF) - static_cast<int>(pixels[which][i - 1] >> 8 & 0xFF));
            }
            along[which] /= static_cast<double>(pixels[which].size());
        }
        std::printf("%s: change from pixel to pixel along the wall %.3f, patched %.3f\n", view.name, along[0], along[1]);
        Check(!view.smeared || heights == nullptr || along[1] > 2.0 * along[0], "smeared walls get their texture back");
        if (!still.empty() && heights != nullptr) {
            double differs[2] = {};   // the wall against itself, and against the same pixels of the screen
            for (UINT y = 0; y < 540; ++y) {
                for (UINT x = 40; x < kWidth - 40; ++x) {
                    const int now = pixels[1][y * kWidth + x] >> 8 & 0xFF;
                    differs[0] += std::abs(now - static_cast<int>(still[y * kWidth + x + 24] >> 8 & 0xFF));
                    differs[1] += std::abs(now - static_cast<int>(still[y * kWidth + x] >> 8 & 0xFF));
                }
            }
            std::printf("moved: the wall differs by %.2f, the screen by %.2f\n", differs[0] / (540 * 1200), differs[1] / (540 * 1200));
            Check(differs[0] < 0.4 * differs[1], "the rebuilt texture stays on the wall when the camera moves");
        }
        if (view.smeared) {
            still = pixels[1];
        }
    }
    return 0;
}

}   // namespace

int main(int argc, char** argv)
{
    HMODULE compiler = LoadLibraryA("d3dcompiler_47.dll");
    if (compiler == nullptr) {
        std::printf("no d3dcompiler_47.dll\n");
        return 1;
    }
    g_compile = reinterpret_cast<D3DCompileFn>(GetProcAddress(compiler, "D3DCompile"));
    g_disassemble = reinterpret_cast<D3DDisassembleFn>(GetProcAddress(compiler, "D3DDisassemble"));
    const bool gpu = argc > 4 && std::strcmp(argv[1], "--gpu") == 0;
    const char* depth = gpu && argc > 5 ? argv[5] : "0.15";
    const char* shadow = gpu && argc > 6 ? argv[6] : "1.0";
    const char* relief = gpu && argc > 8 ? argv[8] : "1.0";
    const Prologues prologue = {Prologue(0, depth, shadow, relief), Prologue(1, depth, shadow, relief), Prologue(2, depth, shadow, relief)};
    if (g_failed != 0) {
        return 1;
    }
    if (gpu) {
        return GpuTest(argv[2], argv[3], argv[4], prologue, argc > 7 ? argv[7] : nullptr);
    }
    SelfTest(prologue);
    int counts[winpar::kResultCount] = {};
    IDirect3DDevice9* device = argc > 1 ? CreateDevice(64, 64) : nullptr;
    for (int i = 1; i < argc; ++i) {
        const Code code = ReadShader(argv[i]);
        const int variant = winpar::VariantOf(code.data(), code.size(), true);
        Code out;
        const winpar::CarMaterial car = winpar::CarPaint(code.data(), code.size(), &out);
        winpar::Result result = winpar::kPatched;
        if (car == winpar::kNotCar) {
            const Code& head = prologue[variant < 0 ? 0 : variant];
            result = winpar::Patch(code.data(), code.size(), head.data(), head.size(), &out);
        } else if (car == winpar::kCarGlass) {
            std::printf("%s: car glass\n", argv[i]);
            continue;
        }
        ++counts[result];
        if (result == winpar::kNotGlass) {
            continue;
        }
        HRESULT hr = S_OK;
        if (result == winpar::kPatched && device != nullptr) {
            IDirect3DPixelShader9* shader = nullptr;
            hr = device->CreatePixelShader(reinterpret_cast<const DWORD*>(out.data()), &shader);
            Check(SUCCEEDED(hr) && shader != nullptr, argv[i]);
        }
        const std::string text = result == winpar::kPatched ? Disassemble(out) : "";
        const std::size_t slots = text.rfind("approximately");
        std::printf("%s: %s, %s, %08lX %s\n", argv[i], winpar::ResultName(result), car == winpar::kCarPaint ? "car paint" : winpar::VariantName(variant), static_cast<unsigned long>(hr),
            slots != std::string::npos ? text.substr(slots, text.find('\n', slots) - slots).c_str() : "");
    }
    for (int r = 0; r < winpar::kResultCount && argc > 1; ++r) {
        std::printf("%s: %d\n", winpar::ResultName(static_cast<winpar::Result>(r)), counts[r]);
    }
    std::printf("window_parallax_test: %s\n", g_failed == 0 ? "ok" : "FAILED");
    return g_failed == 0 ? 0 : 1;
}
