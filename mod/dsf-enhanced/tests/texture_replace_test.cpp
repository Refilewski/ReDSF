// [Textures] Enable (src/texture_replace.inl), outside the game: this exe stands in for Driver.exe. The
// game's textures are green, a 2x file red, a 4x file blue with a red 2x mip: a quad at each size must
// show the mip of that size. A large file, sent in strips, has a colour of its own in every row of blocks.
// One file has its upper half cut out. MaxMB has room for one large file, not for two.
// Usage: texture_replace_test.exe <dsf_enhanced.asi>. It uses the d3d9.dll beside it, if any (DXVK).
#define NOMINMAX
#include "../src/texture_dump.h"

#include <string>
#include <vector>

namespace {

std::string g_dir;
int g_failures = 0;
IDirect3DDevice9* g_device = nullptr;
IDirect3DSurface9* g_read = nullptr;

constexpr UINT kSize = 64;
constexpr UINT kLarge = 1024;   // 4x: 8 MB and 2 MB of DXT1
constexpr std::uint8_t kCutOut = 7;
constexpr WORD kRed = 0xF800, kGreen = 0x07E0, kBlue = 0x001F;

void Check(bool ok, const char* what)
{
    if (!ok) {
        std::printf("FAIL: %s\n", what);
        ++g_failures;
    }
}

std::string ReadAll(const std::string& path)
{
    std::string text;
    FILE* f = nullptr;
    if (fopen_s(&f, path.c_str(), "rb") == 0 && f != nullptr) {
        char buffer[4096];
        for (size_t n; (n = std::fread(buffer, 1, sizeof(buffer), f)) != 0;) {
            text.append(buffer, n);
        }
        std::fclose(f);
    }
    return text;
}

// DXT1 blocks of one colour; mark makes the content its own.
std::vector<std::uint8_t> Solid(UINT w, UINT h, WORD colour, std::uint8_t mark)
{
    std::vector<std::uint8_t> data((w + 3) / 4 * ((h + 3) / 4) * 8);
    for (size_t i = 0; i < data.size(); i += 8) {
        std::memcpy(&data[i], &colour, 2);
        data[i + 2] = mark;   // the second end colour, which no pixel uses
    }
    return data;
}

IDirect3DTexture9* Make(std::uint8_t mark, UINT side = kSize)
{
    IDirect3DTexture9* t = nullptr;
    g_device->CreateTexture(side, side, 0, 0, D3DFMT_DXT1, D3DPOOL_MANAGED, &t, nullptr);
    for (UINT level = 0; level < t->GetLevelCount(); ++level) {
        const UINT size = std::max(1u, side >> level);
        const auto data = Solid(size, size, kGreen, mark);
        const size_t row = (size + 3) / 4 * 8;
        IDirect3DSurface9* s = nullptr;
        t->GetSurfaceLevel(level, &s);
        D3DLOCKED_RECT rect = {};
        s->LockRect(&rect, nullptr, 0);
        for (size_t y = 0; y * row < data.size(); ++y) {
            std::memcpy(static_cast<std::uint8_t*>(rect.pBits) + y * rect.Pitch, &data[y * row], row);
        }
        s->UnlockRect();
        s->Release();
    }
    return t;
}

// 2x: red. 4x: blue, then red. Large: the row of blocks in the colour's five blue and six green bits.
void WriteReplacement(std::uint8_t mark, UINT side, UINT scale, size_t cut)
{
    auto game = Solid(side, side, kGreen, mark);
    const TexLayout l = TexLayoutOf(D3DFMT_DXT1, side, side), big = TexLayoutOf(D3DFMT_DXT1, side * scale, side * scale);
    D3DLOCKED_RECT rect = {static_cast<INT>(l.row_bytes), game.data()};
    char name[MAX_PATH] = {};
    sprintf_s(name, "%sdsf_enhanced\\textures\\%08lX_%ux%u_DXT1.dds", g_dir.c_str(), TexHash(rect, l, side, side, D3DFMT_DXT1), side, side);
    auto data = Solid(side * scale, side * scale, scale == 4 ? kBlue : kRed, 0);
    for (UINT row = 0; side == kLarge && row < big.rows; ++row) {
        const WORD colour = static_cast<WORD>(kRed | row);
        for (size_t x = 0; x < big.row_bytes; x += 8) {
            std::memcpy(&data[row * big.row_bytes + x], &colour, 2);
        }
    }
    for (size_t i = 0; mark == kCutOut && i < data.size() / 2; i += 8) {
        const std::uint8_t clear[8] = {0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF};   // the three-colour mode's fourth: transparent
        std::memcpy(&data[i], clear, 8);
    }
    rect = {static_cast<INT>(big.row_bytes), data.data()};
    TexWriteDds(name, rect, big, side * scale, side * scale, D3DFMT_DXT1);
    std::string all = ReadAll(name);
    if (scale == 4) {
        const auto half = Solid(side * 2, side * 2, kRed, 0);
        all.append(reinterpret_cast<const char*>(half.data()), half.size());
    }
    FILE* f = nullptr;
    fopen_s(&f, name, "wb");
    std::fwrite(all.data(), all.size() - cut, 1, f);
    std::fclose(f);
}

// A frame with the texture on a quad of this size: the colour in its middle.
DWORD Draw(IDirect3DTexture9* texture, float size, float v0 = 0, float span = 1)
{
    struct { float x, y, z, w, u, v; } quad[4] = {{0, 0, 0, 1, 0, v0}, {size, 0, 0, 1, span, v0}, {0, size, 0, 1, 0, v0 + span}, {size, size, 0, 1, span, v0 + span}};
    IDirect3DSurface9* back = nullptr;
    g_device->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &back);
    g_device->Clear(0, nullptr, D3DCLEAR_TARGET, 0, 1, 0);
    g_device->BeginScene();
    g_device->SetRenderState(D3DRS_LIGHTING, FALSE);
    g_device->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
    g_device->SetRenderState(D3DRS_ZENABLE, FALSE);
    g_device->SetSamplerState(0, D3DSAMP_MIPFILTER, D3DTEXF_POINT);
    g_device->SetTextureStageState(0, D3DTSS_COLOROP, D3DTOP_SELECTARG1);
    g_device->SetTextureStageState(0, D3DTSS_COLORARG1, D3DTA_TEXTURE);
    g_device->SetTextureStageState(0, D3DTSS_ALPHAOP, D3DTOP_SELECTARG1);
    g_device->SetTextureStageState(0, D3DTSS_ALPHAARG1, D3DTA_TEXTURE);
    g_device->SetRenderState(D3DRS_ALPHATESTENABLE, TRUE);
    g_device->SetRenderState(D3DRS_ALPHAFUNC, D3DCMP_GREATEREQUAL);
    g_device->SetRenderState(D3DRS_ALPHAREF, 128);
    g_device->SetFVF(D3DFVF_XYZRHW | D3DFVF_TEX1);
    g_device->SetTexture(0, texture);
    g_device->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, quad, sizeof(quad[0]));
    g_device->EndScene();
    DWORD pixel = 0;
    D3DLOCKED_RECT rect = {};
    if (SUCCEEDED(g_device->GetRenderTargetData(back, g_read)) && SUCCEEDED(g_read->LockRect(&rect, nullptr, D3DLOCK_READONLY))) {
        const int at = static_cast<int>(size) / 2;
        pixel = *reinterpret_cast<const DWORD*>(static_cast<const std::uint8_t*>(rect.pBits) + at * rect.Pitch + at * 4) & 0xFFFFFF;
        g_read->UnlockRect();
    }
    back->Release();
    g_device->Present(nullptr, nullptr, nullptr, nullptr);
    return pixel;
}

// Draws until the quad at twice the size has the colour, or for half a second.
bool Becomes(IDirect3DTexture9* texture, DWORD colour)
{
    for (int i = 0; i < 50; ++i) {
        if (Draw(texture, kSize * 2.0f) == colour) {
            return true;
        }
        Sleep(10);
    }
    return false;
}

bool Stays(IDirect3DTexture9* texture, DWORD colour)
{
    for (int i = 0; i < 20; ++i) {
        if (Draw(texture, kSize * 2.0f) != colour) {
            return false;
        }
        Sleep(10);
    }
    return true;
}

} // namespace

int main(int argc, char** argv)
{
    if (argc != 2) {
        std::printf("usage: texture_replace_test <dsf_enhanced.asi>\n");
        return 2;
    }
    char exe[MAX_PATH] = {};
    GetModuleFileNameA(nullptr, exe, MAX_PATH);
    g_dir = exe;
    g_dir.resize(g_dir.rfind('\\') + 1);
    SetCurrentDirectoryA(g_dir.c_str());
    DeleteFileA((g_dir + "dsf_enhanced.log").c_str());
    CreateDirectoryA((g_dir + "dsf_enhanced").c_str(), nullptr);
    CreateDirectoryA((g_dir + "dsf_enhanced\\textures").c_str(), nullptr);
    WIN32_FIND_DATAA found = {};
    const HANDLE find = FindFirstFileA((g_dir + "dsf_enhanced\\textures\\*.dds").c_str(), &found);
    if (find != INVALID_HANDLE_VALUE) {
        do {
            DeleteFileA((g_dir + "dsf_enhanced\\textures\\" + found.cFileName).c_str());   // this test's own, of an earlier run
        } while (FindNextFileA(find, &found));
        FindClose(find);
    }
    WriteReplacement(1, kSize, 2, 0);
    WriteReplacement(2, kSize, 2, 100);   // cut short
    WriteReplacement(3, kSize, 2, 0);
    WriteReplacement(4, kSize, 4, 0);
    WriteReplacement(5, kSize, 4, kSize * kSize * 2);   // without its 2x mip
    WriteReplacement(6, kLarge, 4, 0);
    WriteReplacement(kCutOut, kSize, 2, 0);
    WriteReplacement(8, kLarge, 4, 0);
    FILE* ini = nullptr;
    fopen_s(&ini, (g_dir + "dsf_enhanced.ini").c_str(), "wb");
    std::fputs("[General]\r\nLog=1\r\n[Textures]\r\nEnable=1\r\nMaxMB=12\r\n", ini);
    std::fclose(ini);
    if (LoadLibraryA(argv[1]) == nullptr) {
        std::printf("FAIL: could not load %s (error %lu)\n", argv[1], GetLastError());
        return 1;
    }
    for (const DWORD start = GetTickCount(); GetTickCount() - start < 10000 &&
        ReadAll(g_dir + "dsf_enhanced.log").find("patched Direct3DCreate9 import") == std::string::npos;) {
        Sleep(20);
    }

    const HWND window = CreateWindowA("STATIC", "texture_replace_test", WS_OVERLAPPEDWINDOW, 0, 0, 320, 320, nullptr, nullptr, nullptr, nullptr);
    IDirect3D9* d3d = Direct3DCreate9(D3D_SDK_VERSION);
    D3DPRESENT_PARAMETERS pp = {};
    pp.Windowed = TRUE;
    pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
    pp.BackBufferWidth = 320;
    pp.BackBufferHeight = 320;
    pp.BackBufferFormat = D3DFMT_X8R8G8B8;
    pp.PresentationInterval = D3DPRESENT_INTERVAL_IMMEDIATE;
    if (d3d == nullptr || FAILED(d3d->CreateDevice(0, D3DDEVTYPE_HAL, window, D3DCREATE_HARDWARE_VERTEXPROCESSING | D3DCREATE_MULTITHREADED, &pp, &g_device))) {
        std::printf("FAIL: no D3D9 device\n");
        return 1;
    }
    g_device->CreateOffscreenPlainSurface(320, 320, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &g_read, nullptr);
    constexpr DWORD red = 0xFF0000, green = 0x00FF00;

    IDirect3DTexture9* one = Make(1);
    IDirect3DTexture9* cut = Make(2);
    IDirect3DTexture9* other = Make(9);
    Check(Becomes(one, red), "a replaced texture at twice the size shows the file");
    Check(Draw(one, kSize * 1.0f) == green, "at its own size it shows the game's mip");
    IDirect3DTexture9* four = Make(4);
    IDirect3DTexture9* bare = Make(5);
    Check(Becomes(four, red), "a 4x texture at twice the size shows the file's second mip");
    Check(Draw(four, kSize * 4.0f) == 0x0000FF, "at four times the size the first");
    Check(Draw(four, kSize * 1.0f) == green && Draw(four, kSize * 0.5f) == green, "at its own size and below the game's mips");
    Check(Stays(bare, green), "a 4x file without its 2x mip leaves the game's texture");

    // 128 pixels of the 4096: one row of blocks is four pixels.
    IDirect3DTexture9* large = Make(6, kLarge);
    const auto row_at = [&](UINT row) {
        const DWORD c = Draw(large, 128.0f, (row * 4 - 62) / 4096.0f, 128 / 4096.0f);
        return (c >> 16) != 0xFF ? 0xFFFFu : ((c >> 10 & 63) << 5) | (c >> 3 & 31);
    };
    for (int i = 0; i < 100 && row_at(500) == 0xFFFFu; ++i) {
        Sleep(10);
    }
    bool strips = true;
    for (const UINT row : {20u, 255u, 256u, 511u, 512u, 513u, 700u, 1000u}) {
        const UINT got = row_at(row);
        if (got != row) {
            std::printf("  row %u: %u\n", row, got);
            strips = false;
        }
    }
    Check(strips, "every strip of a large file is in its place");
    Check(Stays(cut, green), "a file cut short leaves the game's texture");
    Check(Stays(other, green), "a texture without a file stays");

    IDirect3DTexture9* holes = Make(kCutOut);
    bool cut_out = false;
    for (int i = 0; i < 50 && !cut_out; ++i) {
        cut_out = Draw(holes, kSize * 1.0f, 0.5f, 0.5f) == red;
        Sleep(cut_out ? 0 : 10);
    }
    Check(cut_out && Draw(holes, kSize * 1.0f, 0, 0.5f) == 0, "a file with cut-out alpha shows what is behind it");

    // A second large file: no room while the first is in sight, then in its place.
    IDirect3DTexture9* second = Make(8, kLarge);
    const auto shown = [&](IDirect3DTexture9* t) { return Draw(t, 128.0f, (500 * 4 - 62) / 4096.0f, 128 / 4096.0f) >> 16 == 0xFF; };
    bool waits = true;
    for (const DWORD start = GetTickCount(); GetTickCount() - start < 1500;) {
        waits = shown(large) && !shown(second) && waits;
    }
    Check(waits, "over MaxMB the game's texture stays, and what is in sight is not pushed out");
    bool swapped = false;
    for (const DWORD start = GetTickCount(); GetTickCount() - start < 15000 && !swapped;) {
        swapped = shown(second);
    }
    Check(swapped, "one not bound for a while makes room");
    Check(!shown(large) && Becomes(one, red), "it shows the game's again, and a small one still fits");
    g_device->SetTexture(0, nullptr);
    Check(holes->Release() == 0 && second->Release() == 0, "no reference to these is kept");

    // The same object with new content, then with the replaced content of another file.
    const auto fill = [&](IDirect3DTexture9* t, std::uint8_t mark) {
        const auto data = Solid(kSize, kSize, kGreen, mark);
        D3DLOCKED_RECT rect = {};
        t->LockRect(0, &rect, nullptr, 0);
        for (UINT y = 0; y < kSize / 4; ++y) {
            std::memcpy(static_cast<std::uint8_t*>(rect.pBits) + y * rect.Pitch, &data[y * kSize * 2], kSize * 2);
        }
        t->UnlockRect(0);
    };
    fill(one, 9);
    Check(Stays(one, green), "filled with other content it is no longer replaced");
    fill(one, 3);
    Check(Becomes(one, red), "filled with content that has a file it is replaced");

    // Streaming: textures come and go, often at the same address.
    bool right = true;
    int reused = 0;
    for (int i = 0; i < 40; ++i) {
        const void* before = other;
        g_device->SetTexture(0, nullptr);
        other->Release();
        other = Make(i % 2 == 0 ? 1 : 9);
        reused += other == before ? 1 : 0;
        right = (i % 2 == 0 ? Becomes(other, red) : Draw(other, kSize * 2.0f) == green) && right;
    }
    Check(right, "each new texture shows its own content");

    // Reset: nothing of ours may be left in the default pool, also with a file half sent.
    Check(SUCCEEDED(g_device->Reset(&pp)), "Reset");
    Draw(large, 128.0f);
    Draw(large, 128.0f);
    g_device->SetTexture(0, one);
    Check(SUCCEEDED(g_device->Reset(&pp)), "Reset with a replacement bound");
    Check(Becomes(one, red), "replaced again after Reset");

    g_device->SetTexture(0, nullptr);
    Check(one->Release() == 0 && cut->Release() == 0 && four->Release() == 0 && bare->Release() == 0 && large->Release() == 0 && other->Release() == 0, "no reference to the game's textures is kept");
    if (g_failures != 0) {
        const std::string log = ReadAll(g_dir + "dsf_enhanced.log");
        for (size_t at = log.find("Textures:"); at != std::string::npos; at = log.find("Textures:", at + 1)) {
            std::printf("  %s\n", log.substr(at, log.find('\n', at) - at).c_str());
        }
        std::printf("%d checks failed\n", g_failures);
    } else {
        std::printf("texture_replace_test: ok (%d of 40 at the same address)\n", reused);
    }
    std::fflush(stdout);
    ExitProcess(g_failures != 0);   // the plugin's hooks stay on the device: no teardown through them
}
