// [Textures] (src/texture_survey.inl), outside the game: this exe stands in for Driver.exe. It loads
// dsf_enhanced.asi with DumpAll=1, makes a D3D9 device and fills textures the ways a game does, then
// checks the DDS files byte for byte and the counts in the log.
// Usage: texture_survey_test.exe <dsf_enhanced.asi>. It uses the d3d9.dll beside it, if any (DXVK).
#include <windows.h>
#include <d3d9.h>

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

namespace {

std::string g_dir;
int g_failures = 0;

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

bool WaitForLog(const char* text, DWORD ms)
{
    for (const DWORD start = GetTickCount(); GetTickCount() - start < ms; Sleep(20)) {
        if (ReadAll(g_dir + "dsf_enhanced.log").find(text) != std::string::npos) {
            return true;
        }
    }
    return false;
}

std::vector<std::uint8_t> Pattern(size_t bytes, std::uint32_t seed)
{
    std::vector<std::uint8_t> data(bytes);
    for (auto& b : data) {
        seed = seed * 1664525u + 1013904223u;
        b = static_cast<std::uint8_t>(seed >> 24);
    }
    return data;
}

void Fill(const D3DLOCKED_RECT& rect, const std::vector<std::uint8_t>& data, size_t row)
{
    for (size_t y = 0; y * row < data.size(); ++y) {
        std::memcpy(static_cast<std::uint8_t*>(rect.pBits) + y * rect.Pitch, &data[y * row], row);
    }
}

std::string DumpName(const std::vector<std::uint8_t>& data, UINT w, UINT h, D3DFORMAT format, const char* format_name)
{
    std::uint32_t hash = 2166136261u;
    const DWORD header[3] = {w, h, static_cast<DWORD>(format)};
    for (size_t i = 0; i < sizeof(header); ++i) {
        hash = (hash ^ reinterpret_cast<const std::uint8_t*>(header)[i]) * 16777619u;
    }
    for (const auto b : data) {
        hash = (hash ^ b) * 16777619u;
    }
    char name[MAX_PATH] = {};
    sprintf_s(name, "dsf_enhanced\\texture_dump\\%08X_%ux%u_%s.dds", hash, w, h, format_name);
    return g_dir + name;
}

void CheckDump(const char* what, const std::vector<std::uint8_t>& data, UINT w, UINT h, D3DFORMAT format, const char* format_name)
{
    const std::string file = ReadAll(DumpName(data, w, h, format, format_name));
    DWORD size[2] = {};
    if (file.size() > 128) {
        std::memcpy(size, &file[12], sizeof(size));
    }
    Check(file.size() == 128 + data.size() && file.compare(0, 4, "DDS ") == 0 && size[0] == h && size[1] == w &&
        std::memcmp(&file[128], data.data(), data.size()) == 0, what);
}

} // namespace

int main(int argc, char** argv)
{
    if (argc != 2) {
        std::printf("usage: texture_survey_test <dsf_enhanced.asi>\n");
        return 2;
    }
    char exe[MAX_PATH] = {};
    GetModuleFileNameA(nullptr, exe, MAX_PATH);
    g_dir = exe;
    g_dir.resize(g_dir.rfind('\\') + 1);
    SetCurrentDirectoryA(g_dir.c_str());
    const std::string dump = g_dir + "dsf_enhanced\\texture_dump\\";
    WIN32_FIND_DATAA found = {};
    const HANDLE find = FindFirstFileA((dump + "*.*").c_str(), &found);
    if (find != INVALID_HANDLE_VALUE) {
        do {
            DeleteFileA((dump + found.cFileName).c_str());   // this test's own files of an earlier run
        } while (FindNextFileA(find, &found));
        FindClose(find);
    }
    DeleteFileA((g_dir + "dsf_enhanced.log").c_str());
    FILE* ini = nullptr;
    fopen_s(&ini, (g_dir + "dsf_enhanced.ini").c_str(), "wb");
    std::fputs("[General]\r\nLog=1\r\n[Textures]\r\nDumpAll=1\r\nReportSeconds=1\r\n", ini);
    std::fclose(ini);

    if (LoadLibraryA(argv[1]) == nullptr) {
        std::printf("FAIL: could not load %s (error %lu)\n", argv[1], GetLastError());
        return 1;
    }
    Check(WaitForLog("patched Direct3DCreate9 import", 10000), "the plugin did not reach the Direct3DCreate9 import");

    const HWND window = CreateWindowA("STATIC", "texture_survey_test", WS_OVERLAPPEDWINDOW, 0, 0, 320, 240, nullptr, nullptr, nullptr, nullptr);
    IDirect3D9* d3d = Direct3DCreate9(D3D_SDK_VERSION);
    D3DPRESENT_PARAMETERS pp = {};
    pp.Windowed = TRUE;
    pp.SwapEffect = D3DSWAPEFFECT_DISCARD;
    pp.BackBufferWidth = 320;
    pp.BackBufferHeight = 240;
    pp.BackBufferFormat = D3DFMT_X8R8G8B8;
    pp.PresentationInterval = D3DPRESENT_INTERVAL_IMMEDIATE;
    IDirect3DDevice9* device = nullptr;
    if (d3d == nullptr || FAILED(d3d->CreateDevice(0, D3DDEVTYPE_HAL, window, D3DCREATE_HARDWARE_VERTEXPROCESSING | D3DCREATE_MULTITHREADED, &pp, &device))) {
        std::printf("FAIL: no D3D9 device\n");
        return 1;
    }
    const auto frame = [&](IDirect3DBaseTexture9* texture) {
        device->SetTexture(0, texture);
        device->Present(nullptr, nullptr, nullptr, nullptr);
    };
    D3DLOCKED_RECT rect = {};

    // A managed texture written through LockRect, then written again with other content.
    IDirect3DTexture9* managed = nullptr;
    device->CreateTexture(256, 128, 0, 0, D3DFMT_DXT1, D3DPOOL_MANAGED, &managed, nullptr);
    const auto first = Pattern(64 * 32 * 8, 1), second = Pattern(64 * 32 * 8, 2);
    managed->LockRect(0, &rect, nullptr, 0);
    Fill(rect, first, 64 * 8);
    managed->UnlockRect(0);
    frame(managed);
    frame(managed);
    managed->LockRect(0, &rect, nullptr, 0);
    Fill(rect, second, 64 * 8);
    managed->UnlockRect(0);
    frame(managed);

    // Written through its surface, as D3DX does.
    IDirect3DTexture9* colour = nullptr;
    IDirect3DSurface9* surface = nullptr;
    device->CreateTexture(100, 70, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &colour, nullptr);
    const auto pixels = Pattern(100 * 70 * 4, 3);
    colour->GetSurfaceLevel(0, &surface);
    surface->LockRect(&rect, nullptr, 0);
    Fill(rect, pixels, 100 * 4);
    surface->UnlockRect();
    surface->Release();
    frame(colour);

    // A system memory copy sent to a default pool texture, which can't be read back.
    IDirect3DTexture9 *system = nullptr, *video = nullptr;
    device->CreateTexture(64, 64, 1, 0, D3DFMT_DXT5, D3DPOOL_SYSTEMMEM, &system, nullptr);
    device->CreateTexture(64, 64, 1, 0, D3DFMT_DXT5, D3DPOOL_DEFAULT, &video, nullptr);
    const auto blocks = Pattern(16 * 16 * 16, 4);
    system->LockRect(0, &rect, nullptr, 0);
    Fill(rect, blocks, 16 * 16);
    system->UnlockRect(0);
    Check(SUCCEEDED(device->UpdateTexture(system, video)), "UpdateTexture");
    for (int i = 0; i < 4; ++i) {
        frame(video);
    }

    // Too small to be read.
    IDirect3DTexture9* tiny = nullptr;
    device->CreateTexture(32, 32, 1, 0, D3DFMT_DXT1, D3DPOOL_MANAGED, &tiny, nullptr);
    frame(tiny);

    for (const DWORD start = GetTickCount(); GetTickCount() - start < 1300;) {
        frame(nullptr);
        Sleep(15);
    }
    CheckDump("dump of a locked DXT1 texture", first, 256, 128, D3DFMT_DXT1, "DXT1");
    CheckDump("dump of the same texture filled again", second, 256, 128, D3DFMT_DXT1, "DXT1");
    CheckDump("dump of an A8R8G8B8 texture written through its surface", pixels, 100, 70, D3DFMT_A8R8G8B8, "A8R8G8B8");
    const std::string log = ReadAll(g_dir + "dsf_enhanced.log"), index = ReadAll(dump + "index.csv");
    Check(log.find("Textures: 5 made") != std::string::npos, "5 textures made");
    Check(log.find("top mip filled by texture lock 3, surface lock 1, update 1 | filled again after use 1,") != std::string::npos, "fill counts");
    Check(log.find("unreadable 1 | dumped 3 files") != std::string::npos, "dump counts");
    Check(log.find("default DXT5 game: 1") != std::string::npos, "the default pool DXT5 group");
    Check(std::count(index.begin(), index.end(), '\n') == 4, "index.csv: a header and 3 lines");
    managed->LockRect(0, &rect, nullptr, D3DLOCK_READONLY);
    Check(std::memcmp(rect.pBits, second.data(), 64 * 8) == 0, "the texture still holds its content");
    managed->UnlockRect(0);

    device->SetTexture(0, nullptr);
    for (IDirect3DTexture9* t : {managed, colour, system, video, tiny}) {
        t->Release();
    }
    if (g_failures != 0) {
        for (size_t at = log.find("Textures:"); at != std::string::npos; at = log.find("Textures:", at + 1)) {
            std::printf("  %s\n", log.substr(at, log.find('\n', at) - at).c_str());
        }
        std::printf("%d checks failed\n", g_failures);
    } else {
        std::printf("texture_survey_test: ok\n");
    }
    std::fflush(stdout);
    ExitProcess(g_failures != 0);   // the plugin's hooks stay on the device: no teardown through them
}
