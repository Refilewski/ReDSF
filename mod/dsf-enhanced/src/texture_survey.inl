// [Textures] Survey and Dump: how the game makes, fills and reuses its textures, for texture
// replacement. Survey only counts and logs; Dump also writes the scene's textures as DDS files to
// dsf_enhanced\texture_dump, one per content. Nothing the game draws changes.
#include "texture_dump.h"

using TexLockFn = HRESULT (STDMETHODCALLTYPE*)(IDirect3DTexture9*, UINT, D3DLOCKED_RECT*, const RECT*, DWORD);
using TexSurfaceLockFn = HRESULT (STDMETHODCALLTYPE*)(IDirect3DSurface9*, D3DLOCKED_RECT*, const RECT*, DWORD);
using TexUpdateSurfaceFn = HRESULT (STDMETHODCALLTYPE*)(IDirect3DDevice9*, IDirect3DSurface9*, const RECT*, IDirect3DSurface9*, const POINT*);
using TexUpdateTextureFn = HRESULT (STDMETHODCALLTYPE*)(IDirect3DDevice9*, IDirect3DBaseTexture9*, IDirect3DBaseTexture9*);
TexLockFn g_tex_lock_rect = nullptr;
TexSurfaceLockFn g_tex_surface_lock_rect = nullptr;
TexUpdateSurfaceFn g_tex_update_surface = nullptr;
TexUpdateTextureFn g_tex_update_texture = nullptr;

bool g_tex_survey = false;
bool g_tex_dump = false;
bool g_tex_dump_all = false;   // menus, HUD and films too, not the scene alone
int g_tex_report_seconds = 30;
char g_tex_dump_dir[MAX_PATH] = {};

constexpr size_t kTexReadPerFrame = 8u << 20;            // hashed and written a frame; one larger texture may pass
constexpr std::uint64_t kTexDumpLimit = 3ull << 30;
constexpr UINT kTexDumpMinSize = 64;

struct TexRecord
{
    UINT w, h, levels;
    D3DFORMAT format;
    D3DPOOL pool;
    char maker;            // G the game, X D3DX, O another module
    LONG fills;            // writes to the top mip so far
    LONG read_fill;        // fills when its content was last read, -1 never
    int read_failures;
    bool scene;
    struct TexHd* hd;      // texture_replace.inl: the replacement of what fill hd_fill wrote
    LONG hd_fill;          // -1 not looked at
};
SRWLOCK g_tex_lock = SRWLOCK_INIT;   // everything below: textures are also made on loading threads
std::unordered_map<const void*, TexRecord> g_tex;
std::unordered_map<DWORD, size_t> g_tex_contents;   // by content hash: bytes of the top mip
struct TexCounts
{
    unsigned created, address_reused, locks, surface_locks, updates, refilled, scene, scene_refilled, unreadable, dumped, skipped, failed;
    std::uint64_t content_bytes, dumped_bytes;
} g_tex_n = {};
size_t g_tex_read_this_frame = 0;
ULONGLONG g_tex_next_report = 0;
// Inside the survey's own reads, and inside a call already counted: the runtimes' texture LockRect and
// updates go through their surfaces' LockRect.
thread_local int t_tex_inside = 0;
struct TexInside
{
    TexInside() { ++t_tex_inside; }
    ~TexInside() { --t_tex_inside; }
};

void TexAddressSpace(double* free_mb, double* largest_mb)
{
    std::uint64_t free_bytes = 0;
    SIZE_T largest = 0;
    MEMORY_BASIC_INFORMATION info = {};
    for (std::uint8_t* p = nullptr; VirtualQuery(p, &info, sizeof(info)) == sizeof(info);) {
        if (info.State == MEM_FREE) {
            free_bytes += info.RegionSize;
            largest = std::max(largest, info.RegionSize);
        }
        std::uint8_t* next = static_cast<std::uint8_t*>(info.BaseAddress) + info.RegionSize;
        if (next <= p) {
            break;
        }
        p = next;
    }
    *free_mb = free_bytes / 1048576.0;
    *largest_mb = largest / 1048576.0;
}

#include "texture_replace.inl"

void LoadTexturesConfig(const char* ini_path)
{
    g_tex_dump_all = GetPrivateProfileIntA("Textures", "DumpAll", 0, ini_path) != 0;
    g_tex_dump = g_tex_dump_all || GetPrivateProfileIntA("Textures", "Dump", 0, ini_path) != 0;
    g_tex_survey = g_tex_dump || GetPrivateProfileIntA("Textures", "Survey", 0, ini_path) != 0;
    g_tex_report_seconds = ClampInt(GetPrivateProfileIntA("Textures", "ReportSeconds", 30, ini_path), 1, 3600);
    if (g_tex_dump) {
        char parent[MAX_PATH] = {};
        BuildGamePath(parent, MAX_PATH, "dsf_enhanced");
        CreateDirectoryA(parent, nullptr);
        BuildGamePath(g_tex_dump_dir, MAX_PATH, "dsf_enhanced\\texture_dump");
        CreateDirectoryA(g_tex_dump_dir, nullptr);
    }
    LoadTextureReplaceConfig(ini_path);
}

bool TexturesWanted()
{
    return g_tex_survey || g_tex_hd_enable;
}

void TexNoteCreate(IDirect3DTexture9* texture, UINT w, UINT h, D3DFORMAT format, D3DPOOL pool, const void* caller)
{
    if (!TexturesWanted() || D5IsOwnCode(caller)) {
        return;
    }
    if (g_tex_hd_enable) {
        const bool candidate = TexHdCandidate(w, h, format);
        AcquireSRWLockExclusive(&g_tex_lock);
        const bool known = g_tex.find(texture) != g_tex.end();
        if (!g_tex_survey && !candidate) {
            g_tex.erase(texture);   // what was at this address is gone
        }
        ReleaseSRWLockExclusive(&g_tex_lock);
        if (known || candidate) {
            InterlockedIncrement(&g_tex_generation);
        }
        if (!g_tex_survey && !candidate) {
            return;
        }
    }
    HMODULE owner = nullptr;
    GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, static_cast<LPCSTR>(caller), &owner);
    char name[160] = {};
    const char maker = owner != nullptr && owner == GetModuleHandleA(nullptr) ? 'G'
        : _strnicmp(D5ModuleName(caller, name, sizeof(name)), "d3dx9", 5) == 0 ? 'X' : 'O';
    const UINT levels = texture->GetLevelCount();
    AcquireSRWLockExclusive(&g_tex_lock);
    ++g_tex_n.created;
    TexRecord& r = g_tex[texture];
    if (r.w != 0) {
        ++g_tex_n.address_reused;   // the texture that was here is gone: Release is not watched
    }
    r = {w, h, levels, format, pool, maker, 0, -1, 0, false, nullptr, -1};
    ReleaseSRWLockExclusive(&g_tex_lock);
}

// The game wrote (or is about to write) a texture's top mip.
void TexNoteFill(const void* texture, unsigned TexCounts::*counter)
{
    AcquireSRWLockExclusive(&g_tex_lock);
    const auto it = g_tex.find(texture);
    if (it != g_tex.end()) {
        ++(g_tex_n.*counter);
        TexRecord& r = it->second;
        ++r.fills;
        r.read_failures = 0;
        if (r.hd_fill >= 0) {
            r.hd = nullptr;
            r.hd_fill = -1;
            InterlockedIncrement(&g_tex_generation);
        }
        if (r.read_fill >= 0) {
            ++g_tex_n.refilled;
            g_tex_n.scene_refilled += r.scene ? 1 : 0;
        }
    }
    ReleaseSRWLockExclusive(&g_tex_lock);
}

void TexNoteSurfaceFill(IDirect3DSurface9* surface, unsigned TexCounts::*counter)
{
    IDirect3DTexture9* texture = nullptr;
    if (FAILED(surface->GetContainer(__uuidof(IDirect3DTexture9), reinterpret_cast<void**>(&texture))) || texture == nullptr) {
        return;
    }
    D3DSURFACE_DESC top = {}, desc = {};
    if (SUCCEEDED(texture->GetLevelDesc(0, &top)) && SUCCEEDED(surface->GetDesc(&desc)) && top.Width == desc.Width && top.Height == desc.Height) {
        TexNoteFill(texture, counter);
    }
    texture->Release();
}

HRESULT STDMETHODCALLTYPE TexLockRect(IDirect3DTexture9* texture, UINT level, D3DLOCKED_RECT* rect, const RECT* area, DWORD flags)
{
    HRESULT hr;
    {
        TexInside inside;
        hr = g_tex_lock_rect(texture, level, rect, area, flags);
    }
    if (SUCCEEDED(hr) && level == 0 && t_tex_inside == 0 && (flags & D3DLOCK_READONLY) == 0) {
        TexNoteFill(texture, &TexCounts::locks);
    }
    return hr;
}

HRESULT STDMETHODCALLTYPE TexSurfaceLockRect(IDirect3DSurface9* surface, D3DLOCKED_RECT* rect, const RECT* area, DWORD flags)
{
    const HRESULT hr = g_tex_surface_lock_rect(surface, rect, area, flags);
    if (SUCCEEDED(hr) && t_tex_inside == 0 && (flags & D3DLOCK_READONLY) == 0) {
        TexNoteSurfaceFill(surface, &TexCounts::surface_locks);
    }
    return hr;
}

HRESULT STDMETHODCALLTYPE TexUpdateSurface(IDirect3DDevice9* device, IDirect3DSurface9* src, const RECT* area, IDirect3DSurface9* dst, const POINT* at)
{
    HRESULT hr;
    {
        TexInside inside;
        hr = g_tex_update_surface(device, src, area, dst, at);
    }
    if (SUCCEEDED(hr) && dst != nullptr) {
        TexNoteSurfaceFill(dst, &TexCounts::updates);
    }
    return hr;
}

HRESULT STDMETHODCALLTYPE TexUpdateTexture(IDirect3DDevice9* device, IDirect3DBaseTexture9* src, IDirect3DBaseTexture9* dst)
{
    HRESULT hr;
    {
        TexInside inside;
        hr = g_tex_update_texture(device, src, dst);
    }
    if (SUCCEEDED(hr)) {
        TexNoteFill(dst, &TexCounts::updates);
    }
    return hr;
}

const char* TexFormatName(D3DFORMAT format, char* buffer, size_t size)
{
    const DWORD f = static_cast<DWORD>(format);
    if (f > 0xFFFF) {
        _snprintf_s(buffer, size, _TRUNCATE, "%c%c%c%c", f & 0xFF, (f >> 8) & 0xFF, (f >> 16) & 0xFF, f >> 24);
    } else {
        _snprintf_s(buffer, size, _TRUNCATE, "%s", f == D3DFMT_A8R8G8B8 ? "A8R8G8B8" : f == D3DFMT_X8R8G8B8 ? "X8R8G8B8" : f == D3DFMT_L8 ? "L8" : f == D3DFMT_A8 ? "A8" : "");
        if (buffer[0] == '\0') {
            _snprintf_s(buffer, size, _TRUNCATE, "fmt%lu", f);
        }
    }
    return buffer;
}

// Reads the content once per fill, when the texture is bound (the render thread): its hash, and the
// file with Dump.
void TexRead(IDirect3DTexture9* texture, DWORD stage, bool scene)
{
    AcquireSRWLockExclusive(&g_tex_lock);
    const auto it = g_tex.find(texture);
    if (it == g_tex.end()) {
        ReleaseSRWLockExclusive(&g_tex_lock);
        return;
    }
    if (scene && !it->second.scene) {
        it->second.scene = true;
        ++g_tex_n.scene;
    }
    const TexRecord r = it->second;
    const TexLayout l = TexLayoutOf(r.format, r.w, r.h);
    const bool wanted = (scene || g_tex_dump_all) && r.read_fill != r.fills && r.read_failures < 3 && r.w >= kTexDumpMinSize && r.h >= kTexDumpMinSize;
    if (!wanted || (g_tex_read_this_frame != 0 && g_tex_read_this_frame + l.Bytes() > kTexReadPerFrame)) {
        ReleaseSRWLockExclusive(&g_tex_lock);
        return;
    }
    g_tex_read_this_frame += l.Bytes();
    ReleaseSRWLockExclusive(&g_tex_lock);

    D3DLOCKED_RECT rect = {};
    ++t_tex_inside;
    const bool locked = l.rows != 0 && r.pool != D3DPOOL_DEFAULT && SUCCEEDED(texture->LockRect(0, &rect, nullptr, D3DLOCK_READONLY));
    DWORD hash = 0;
    int written = 0;   // 1 a new file, 0 none wanted, -1 not a format to write or over the limit, -2 failed
    bool fresh = false;
    if (locked) {
        hash = TexHash(rect, l, r.w, r.h, r.format);
        AcquireSRWLockExclusive(&g_tex_lock);
        fresh = g_tex_contents.emplace(hash, l.Bytes()).second;
        const std::uint64_t dumped = g_tex_n.dumped_bytes;
        ReleaseSRWLockExclusive(&g_tex_lock);
        if (fresh && g_tex_dump) {
            char format[16] = {}, path[MAX_PATH] = {};
            TexFormatName(r.format, format, sizeof(format));
            _snprintf_s(path, sizeof(path), _TRUNCATE, "%s\\%08lX_%ux%u_%s.dds", g_tex_dump_dir, hash, r.w, r.h, format);
            if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES) {   // else dumped in an earlier session
                const bool can = l.blocks || r.format == D3DFMT_A8R8G8B8 || r.format == D3DFMT_X8R8G8B8;
                written = !can || dumped + l.Bytes() > kTexDumpLimit ? -1 : TexWriteDds(path, rect, l, r.w, r.h, r.format) ? 1 : -2;
            }
            if (written == 1) {
                _snprintf_s(path, sizeof(path), _TRUNCATE, "%s\\index.csv", g_tex_dump_dir);
                const bool header = GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES;
                FILE* f = nullptr;
                if (fopen_s(&f, path, "a") == 0 && f != nullptr) {
                    std::fprintf(f, "%s%08lX,%u,%u,%u,%s,%lu,%d,%ld\n", header ? "hash,width,height,levels,format,stage,scene,frame\n" : "",
                        hash, r.w, r.h, r.levels, format, stage, scene ? 1 : 0, static_cast<long>(g_d5_frame_index));
                    std::fclose(f);
                }
            }
        }
        texture->UnlockRect(0);
    }
    --t_tex_inside;

    AcquireSRWLockExclusive(&g_tex_lock);
    const auto now = g_tex.find(texture);
    if (now != g_tex.end()) {
        if (locked) {
            now->second.read_fill = r.fills;
        } else if (++now->second.read_failures == 3) {
            ++g_tex_n.unreadable;
        }
    }
    g_tex_n.content_bytes += fresh ? l.Bytes() : 0;
    g_tex_n.dumped += written == 1 ? 1 : 0;
    g_tex_n.dumped_bytes += written == 1 ? l.Bytes() : 0;
    g_tex_n.skipped += written == -1 ? 1 : 0;
    g_tex_n.failed += written == -2 ? 1 : 0;
    ReleaseSRWLockExclusive(&g_tex_lock);
}

void TexNoteBind(IDirect3DBaseTexture9* texture, DWORD stage)
{
    if (g_tex_survey && texture != nullptr && texture->GetType() == D3DRTYPE_TEXTURE) {
        TexRead(static_cast<IDirect3DTexture9*>(texture), stage, D5IsScenePass());
    }
}

void TexReport()
{
    struct Group { unsigned count; std::uint64_t bytes; unsigned scene; };
    std::map<std::string, Group> groups;
    AcquireSRWLockShared(&g_tex_lock);
    const TexCounts n = g_tex_n;
    const size_t known = g_tex.size(), contents = g_tex_contents.size();
    for (const auto& entry : g_tex) {
        const TexRecord& r = entry.second;
        char format[16] = {}, key[64] = {};
        _snprintf_s(key, sizeof(key), _TRUNCATE, "%s %s %s", r.pool == D3DPOOL_DEFAULT ? "default" : r.pool == D3DPOOL_MANAGED ? "managed" : "system",
            TexFormatName(r.format, format, sizeof(format)), r.maker == 'G' ? "game" : r.maker == 'X' ? "d3dx" : "other");
        Group& g = groups[key];
        ++g.count;
        g.bytes += TexLayoutOf(r.format, r.w, r.h).Bytes();
        g.scene += r.scene ? 1 : 0;
    }
    ReleaseSRWLockShared(&g_tex_lock);

    double free_mb = 0, largest_mb = 0;
    TexAddressSpace(&free_mb, &largest_mb);
    Log("Textures: %u made, %zu addresses, %u at an address used before | top mip filled by texture lock %u, surface lock %u, update %u | filled again after use %u, of the scene's %u",
        n.created, known, n.address_reused, n.locks, n.surface_locks, n.updates, n.refilled, n.scene_refilled);
    Log("Textures: scene %u, %zu contents %.1f MB (top mips), unreadable %u | dumped %u files %.1f MB, left out %u, failed %u | free address space %.0f MB, largest block %.0f MB",
        n.scene, contents, n.content_bytes / 1048576.0, n.unreadable, n.dumped, n.dumped_bytes / 1048576.0, n.skipped, n.failed,
        free_mb, largest_mb);
    for (const auto& g : groups) {
        Log("Textures:   %s: %u, %.1f MB, scene %u", g.first.c_str(), g.second.count, g.second.bytes / 1048576.0, g.second.scene);
    }
}

void TexFrameEnd()
{
    if (g_tex_hd_enable) {
        TexHdFrameEnd();
    }
    if (!g_tex_survey) {
        return;
    }
    g_tex_read_this_frame = 0;
    const ULONGLONG now = GetTickCount64();
    if (g_tex_next_report == 0) {
        g_tex_next_report = now + g_tex_report_seconds * 1000ull;
    } else if (now >= g_tex_next_report) {
        g_tex_next_report = now + g_tex_report_seconds * 1000ull;
        TexReport();
    }
}

// With the device just created: no other thread uses these methods yet.
void InstallTextureHooks(IDirect3DDevice9* device)
{
    if (!TexturesWanted()) {
        return;
    }
    IDirect3DTexture9* texture = nullptr;
    IDirect3DSurface9* surface = nullptr;
    if (FAILED(device->CreateTexture(4, 4, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &texture, nullptr)) || FAILED(texture->GetSurfaceLevel(0, &surface))) {
        Log("Textures: no texture to take the methods from; survey and replacements off");
        g_tex_hd_enable = g_tex_survey = g_tex_dump = g_tex_dump_all = false;
    } else {
        void** vtable = *reinterpret_cast<void***>(device);
        D5Hook(vtable, 30, reinterpret_cast<void*>(&TexUpdateSurface), reinterpret_cast<void**>(&g_tex_update_surface), "UpdateSurface");
        D5Hook(vtable, 31, reinterpret_cast<void*>(&TexUpdateTexture), reinterpret_cast<void**>(&g_tex_update_texture), "UpdateTexture");
        D5Hook(*reinterpret_cast<void***>(texture), 19, reinterpret_cast<void*>(&TexLockRect), reinterpret_cast<void**>(&g_tex_lock_rect), "IDirect3DTexture9::LockRect");
        D5Hook(*reinterpret_cast<void***>(surface), 13, reinterpret_cast<void*>(&TexSurfaceLockRect), reinterpret_cast<void**>(&g_tex_surface_lock_rect), "IDirect3DSurface9::LockRect");
        Log("Textures: survey %s, dump %s, replacements %s", g_tex_survey ? "on" : "off", g_tex_dump_all ? "all" : g_tex_dump ? "scene" : "off",
            g_tex_hd_enable ? "on" : "off");
    }
    if (surface != nullptr) {
        surface->Release();
    }
    if (texture != nullptr) {
        texture->Release();
    }
}
