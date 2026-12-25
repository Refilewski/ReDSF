// [Textures] Enable: larger textures in place of the game's, from
// dsf_enhanced\textures\<hash>_<width>x<height>_<format>.dds: the name Dump gives the game's texture,
// the content at two or four times the size with the mips above the game's own (4x and 2x;
// mod/tools/tekstury-hd.py makes them). The smaller mips are copied from the game's texture, so distant
// surfaces look as they did. The game's texture is recognised by its content when it is first bound;
// the game keeps its own. Files go to the GPU a strip a frame, one file at a time: the facade atlas is
// 320 MB, too much for one frame and for this process's address space.
// MaxMB bounds what they take together: one more pushes out those not bound for a while, oldest first.

struct TexHd
{
    DWORD hash;
    UINT w, h;                    // the game's texture
    D3DFORMAT format;
    std::string path;
    enum State : LONG { IDLE, READING, STRIP, READY, FAILED };
    volatile LONG state;          // READING -> STRIP or FAILED on a pool thread, the rest on the render thread
    IDirect3DTexture9* texture;   // default pool: released before Reset
    IDirect3DTexture9* building;  // the same, while its strips arrive
    FILE* file;
    UINT scale;                   // 2 or 4, from the file
    UINT level, row, rows;        // the strip: rows of blocks
    std::vector<std::uint8_t> strip;
    std::uint64_t bytes;          // on the GPU, with all mips; from the file's size
    LONG bound_frame;             // last

    UINT FileLevels() const { return scale == 4 ? 2 : 1; }
    TexLayout Layout(UINT l) const { return TexLayoutOf(format, std::max(1u, w * scale >> l), std::max(1u, h * scale >> l)); }
};
TexHd* g_tex_hd_loading = nullptr;   // the file being read or sent (render thread)
bool g_tex_hd_enable = false;
bool g_tex_hd_on = true;        // the hotkey (toggles.inl)
std::vector<std::unique_ptr<TexHd>> g_tex_hd;   // filled at startup, then fixed
volatile LONG g_tex_generation = 1;             // what a texture resolves to may have changed
LONG g_tex_hd_bound_frame = -1;
size_t g_tex_hd_hashed_this_frame = 0;
ULONGLONG g_tex_hd_log_at = 0;
constexpr size_t kTexHdStripBytes = 4u << 20;
constexpr size_t kTexHdHashPerFrame = 2u << 20;   // one larger texture may pass
UINT g_tex_hd_max_mb = 1024;            // [Textures] MaxMB, 0 without a limit
unsigned g_tex_hd_pushed_out = 0;
ULONGLONG g_tex_hd_room_at = 0;         // there was no room: when to look again
constexpr LONG kTexHdIdleFrames = 600;  // not bound for so long, it may be pushed out
constexpr double kTexHdKeepFreeMb = 500;   // of this process's address space, for the game

struct TexHdSlot { const void* texture; LONG generation; TexHd* hd; };
TexHdSlot g_tex_hd_slots[2048] = {};   // render thread

void LoadTextureReplaceConfig(const char* ini_path)
{
    g_tex_hd_enable = GetPrivateProfileIntA("Textures", "Enable", 0, ini_path) != 0;
    if (!g_tex_hd_enable) {
        return;
    }
    g_tex_hd_max_mb = GetPrivateProfileIntA("Textures", "MaxMB", 1024, ini_path);
    char dir[MAX_PATH] = {};
    BuildGamePath(dir, MAX_PATH, "dsf_enhanced\\textures\\");
    WIN32_FIND_DATAA found = {};
    const HANDLE find = FindFirstFileA((std::string(dir) + "*.dds").c_str(), &found);
    if (find != INVALID_HANDLE_VALUE) {
        do {
            unsigned hash = 0, w = 0, h = 0;
            char format[8] = {};
            const bool parsed = sscanf_s(found.cFileName, "%8X_%ux%u_%7[A-Z0-9]", &hash, &w, &h, format, static_cast<unsigned>(sizeof(format))) == 4;
            const D3DFORMAT f = std::strcmp(format, "DXT1") == 0 ? D3DFMT_DXT1 : std::strcmp(format, "DXT5") == 0 ? D3DFMT_DXT5 : D3DFMT_UNKNOWN;
            if (!parsed || f == D3DFMT_UNKNOWN || w == 0 || h == 0 || w > 8192 || h > 8192 || w % 4 != 0 || h % 4 != 0) {
                Log("Textures: %s is not a name of a replacement; left out", found.cFileName);
                continue;
            }
            const std::uint64_t game = TexLayoutOf(f, w, h).Bytes();
            const std::uint64_t scale = found.nFileSizeHigh != 0 || found.nFileSizeLow > 8 * game ? 4 : 2;
            g_tex_hd.push_back(std::unique_ptr<TexHd>(new TexHd{hash, w, h, f, std::string(dir) + found.cFileName, TexHd::IDLE, nullptr, nullptr, nullptr,
                0, 0, 0, 0, {}, game * scale * scale * 4 / 3, 0}));
        } while (FindNextFileA(find, &found));
        FindClose(find);
    }
    g_tex_hd_enable = !g_tex_hd.empty();
    Log("Textures: %zu replacements in %s, at most %u MB at a time%s", g_tex_hd.size(), dir, g_tex_hd_max_mb,
        g_tex_hd.empty() ? "; nothing to do" : g_tex_hd_max_mb == 0 ? " (no limit)" : "");
}

bool TexHdCandidate(UINT w, UINT h, D3DFORMAT format)
{
    for (const auto& hd : g_tex_hd) {
        if (hd->w == w && hd->h == h && hd->format == format) {
            return true;
        }
    }
    return false;
}

// Pool thread: opens the file, or goes on with it, and reads the next strip.
DWORD WINAPI TexHdRead(void* context)
{
    TexHd* hd = static_cast<TexHd*>(context);
    const char* error = nullptr;
    if (hd->file == nullptr) {
        DWORD header[32] = {};
        if (fopen_s(&hd->file, hd->path.c_str(), "rb") != 0 || hd->file == nullptr) {
            error = "can't be opened";
        } else if (std::fread(header, sizeof(header), 1, hd->file) != 1 || header[0] != MAKEFOURCC('D', 'D', 'S', ' ') ||
            header[21] != static_cast<DWORD>(hd->format)) {
            error = "is not a DDS of the format in its name";
        } else {
            hd->scale = header[4] == hd->w * 4 ? 4 : 2;
            hd->level = hd->row = 0;
            std::uint64_t bytes = sizeof(header);
            for (UINT level = 0; level < hd->FileLevels(); ++level) {
                bytes += hd->Layout(level).Bytes();
            }
            if (header[4] != hd->w * hd->scale || header[3] != hd->h * hd->scale) {
                error = "is not two or four times the size in its name";
            } else if (_fseeki64(hd->file, 0, SEEK_END) != 0 || static_cast<std::uint64_t>(_ftelli64(hd->file)) != bytes ||
                _fseeki64(hd->file, sizeof(header), SEEK_SET) != 0) {
                error = "is cut short, or lacks the 2x mip";
            }
        }
    }
    if (error == nullptr) {
        const TexLayout l = hd->Layout(hd->level);
        hd->rows = std::min(l.rows - hd->row, std::max(1u, static_cast<UINT>(kTexHdStripBytes / l.row_bytes)));
        try {
            hd->strip.resize(l.row_bytes * hd->rows);
            error = std::fread(hd->strip.data(), hd->strip.size(), 1, hd->file) == 1 ? nullptr : "can't be read";
        } catch (const std::bad_alloc&) {
            error = "does not fit in memory";
        }
    }
    if (error != nullptr) {
        Log("Textures: %s %s; the game's own stays", hd->path.c_str(), error);
    }
    InterlockedExchange(&hd->state, error != nullptr ? TexHd::FAILED : TexHd::STRIP);
    return 0;
}

void TexHdQueueRead(TexHd* hd)
{
    hd->state = TexHd::READING;
    if (!QueueUserWorkItem(&TexHdRead, hd, WT_EXECUTELONGFUNCTION)) {
        hd->state = TexHd::FAILED;
    }
}

// Reading is over, one way or the other: the file and the buffer go.
void TexHdClose(TexHd* hd)
{
    if (hd->file != nullptr) {
        std::fclose(hd->file);
        hd->file = nullptr;
    }
    std::vector<std::uint8_t>().swap(hd->strip);
    if (g_tex_hd_loading == hd) {
        g_tex_hd_loading = nullptr;
    }
}

void TexHdFail(TexHd* hd, const char* what, HRESULT hr)
{
    Log("Textures: %08lX at %ux%u: %s failed (0x%08lX); the game's own stays", hd->hash, hd->w * hd->scale, hd->h * hd->scale, what,
        static_cast<unsigned long>(hr));
    D5SafeRelease(hd->building);
    TexHdClose(hd);
    hd->state = TexHd::FAILED;
}

void TexCopyRows(const D3DLOCKED_RECT& to, const D3DLOCKED_RECT& from, const TexLayout& l, UINT rows)
{
    for (UINT row = 0; row < rows; ++row) {
        std::memcpy(static_cast<std::uint8_t*>(to.pBits) + static_cast<size_t>(row) * to.Pitch,
            static_cast<const std::uint8_t*>(from.pBits) + static_cast<size_t>(row) * from.Pitch, l.row_bytes);
    }
}

HRESULT TexHdCopySurface(IDirect3DDevice9* device, IDirect3DTexture9* from, UINT from_level, const RECT* area, IDirect3DTexture9* to, UINT to_level,
    const POINT* at)
{
    IDirect3DSurface9* source = nullptr;
    IDirect3DSurface9* target = nullptr;
    HRESULT hr = from->GetSurfaceLevel(from_level, &source);
    if (SUCCEEDED(hr)) {
        hr = to->GetSurfaceLevel(to_level, &target);
    }
    if (SUCCEEDED(hr)) {
        hr = device->UpdateSurface(source, area, target, at);
    }
    D5SafeRelease(source);
    D5SafeRelease(target);
    return hr;
}

// The texture with the game's own mips in it; the file's come after, a strip at a time.
void TexHdBegin(IDirect3DDevice9* device, IDirect3DTexture9* game, TexHd* hd)
{
    const UINT levels = game->GetLevelCount();
    HRESULT hr = device->CreateTexture(hd->w * hd->scale, hd->h * hd->scale, levels + hd->FileLevels(), 0, hd->format, D3DPOOL_DEFAULT,
        &hd->building, nullptr);
    IDirect3DTexture9* staging = nullptr;
    if (SUCCEEDED(hr)) {
        hr = device->CreateTexture(hd->w, hd->h, levels, 0, hd->format, D3DPOOL_SYSTEMMEM, &staging, nullptr);
    }
    for (UINT level = 0; SUCCEEDED(hr) && level < levels; ++level) {
        const TexLayout l = hd->Layout(level + hd->FileLevels());
        D3DLOCKED_RECT to = {}, from = {};
        hr = staging->LockRect(level, &to, nullptr, 0);
        if (FAILED(hr)) {
            break;
        }
        hr = game->LockRect(level, &from, nullptr, D3DLOCK_READONLY);
        if (SUCCEEDED(hr)) {
            TexCopyRows(to, from, l, l.rows);
            game->UnlockRect(level);
        }
        staging->UnlockRect(level);
        if (SUCCEEDED(hr)) {
            hr = TexHdCopySurface(device, staging, level, nullptr, hd->building, level + hd->FileLevels(), nullptr);
        }
    }
    D5SafeRelease(staging);
    if (FAILED(hr)) {
        TexHdFail(hd, "making it", hr);
    }
}

// The strip that was read goes to the texture; then the next one, or it is ready.
void TexHdSendStrip(TexHd* hd)
{
    IDirect3DDevice9* device = nullptr;
    if (FAILED(hd->building->GetDevice(&device)) || device == nullptr) {
        return;
    }
    const TexLayout l = hd->Layout(hd->level);
    const UINT width = std::max(1u, hd->w * hd->scale >> hd->level);
    IDirect3DTexture9* staging = nullptr;
    HRESULT hr = device->CreateTexture(width, hd->rows * 4, 1, 0, hd->format, D3DPOOL_SYSTEMMEM, &staging, nullptr);
    if (SUCCEEDED(hr)) {
        D3DLOCKED_RECT to = {};
        hr = staging->LockRect(0, &to, nullptr, 0);
        if (SUCCEEDED(hr)) {
            TexCopyRows(to, {static_cast<INT>(l.row_bytes), hd->strip.data()}, l, hd->rows);
            staging->UnlockRect(0);
            const RECT area = {0, 0, static_cast<LONG>(width), static_cast<LONG>(hd->rows * 4)};
            const POINT at = {0, static_cast<LONG>(hd->row * 4)};
            hr = TexHdCopySurface(device, staging, 0, &area, hd->building, hd->level, &at);
        }
    }
    D5SafeRelease(staging);
    device->Release();
    if (FAILED(hr)) {
        TexHdFail(hd, "sending it", hr);
        return;
    }
    hd->row += hd->rows;
    if (hd->row == l.rows) {
        hd->row = 0;
        ++hd->level;
    }
    if (hd->level < hd->FileLevels()) {
        TexHdQueueRead(hd);
        return;
    }
    hd->texture = hd->building;
    hd->building = nullptr;
    hd->bound_frame = g_d5_frame_index;
    TexHdClose(hd);
    hd->state = TexHd::READY;
    g_tex_hd_log_at = GetTickCount64() + 5000;
}

std::uint64_t TexHdBytes(bool idle_only)
{
    std::uint64_t bytes = 0;
    for (const auto& hd : g_tex_hd) {
        const bool idle = hd->state == TexHd::READY && g_d5_frame_index - hd->bound_frame > kTexHdIdleFrames;
        bytes += idle || (!idle_only && (hd->state == TexHd::READY || hd.get() == g_tex_hd_loading)) ? hd->bytes : 0;
    }
    return bytes;
}

// Room for one more. Nothing is pushed out unless that is enough.
bool TexHdMakeRoom(const TexHd* wanted)
{
    static ULONGLONG measured_at = 0;
    static double free_mb = 0;
    const ULONGLONG now = GetTickCount64();
    const std::uint64_t limit = g_tex_hd_max_mb != 0 ? static_cast<std::uint64_t>(g_tex_hd_max_mb) << 20 : ~0ull;
    if (TexHdBytes(false) - TexHdBytes(true) + wanted->bytes > limit) {
        return false;
    }
    while (TexHdBytes(false) + wanted->bytes > limit) {
        TexHd* oldest = nullptr;
        for (const auto& hd : g_tex_hd) {
            if (hd->state == TexHd::READY && (oldest == nullptr || hd->bound_frame - oldest->bound_frame < 0)) {
                oldest = hd.get();
            }
        }
        D5SafeRelease(oldest->texture);   // where the game's still is on a stage, the device holds ours until the next one
        oldest->state = TexHd::IDLE;
        ++g_tex_hd_pushed_out;
        InterlockedIncrement(&g_tex_generation);
    }
    if (measured_at == 0 || now - measured_at > 1000) {
        double largest_mb = 0;
        TexAddressSpace(&free_mb, &largest_mb);
        measured_at = now;
    }
    return free_mb > kTexHdKeepFreeMb;
}

// What a game texture is replaced with. *settled: the answer holds until g_tex_generation changes.
TexHd* TexHdResolve(IDirect3DDevice9* device, IDirect3DTexture9* texture, bool* settled)
{
    *settled = true;
    AcquireSRWLockExclusive(&g_tex_lock);
    const auto it = g_tex.find(texture);
    if (it == g_tex.end() || it->second.pool == D3DPOOL_DEFAULT || !TexHdCandidate(it->second.w, it->second.h, it->second.format)) {
        ReleaseSRWLockExclusive(&g_tex_lock);
        return nullptr;
    }
    const TexRecord r = it->second;
    ReleaseSRWLockExclusive(&g_tex_lock);

    TexHd* hd = r.hd;
    if (r.hd_fill != r.fills) {
        const TexLayout l = TexLayoutOf(r.format, r.w, r.h);
        if (g_tex_hd_hashed_this_frame != 0 && g_tex_hd_hashed_this_frame + l.Bytes() > kTexHdHashPerFrame) {
            *settled = false;
            return nullptr;
        }
        g_tex_hd_hashed_this_frame += l.Bytes();
        hd = nullptr;
        D3DLOCKED_RECT rect = {};
        TexInside inside;
        if (SUCCEEDED(texture->LockRect(0, &rect, nullptr, D3DLOCK_READONLY))) {
            const DWORD hash = TexHash(rect, l, r.w, r.h, r.format);
            texture->UnlockRect(0);
            for (const auto& candidate : g_tex_hd) {
                if (candidate->hash == hash && candidate->w == r.w && candidate->h == r.h && candidate->format == r.format) {
                    hd = candidate.get();
                }
            }
        }
        AcquireSRWLockExclusive(&g_tex_lock);
        const auto now = g_tex.find(texture);
        if (now != g_tex.end()) {
            now->second.hd = hd;
            now->second.hd_fill = r.fills;
        }
        ReleaseSRWLockExclusive(&g_tex_lock);
    }
    if (hd == nullptr) {
        return nullptr;
    }
    if (hd->state == TexHd::IDLE && g_tex_hd_loading == nullptr) {
        if (!TexHdMakeRoom(hd)) {
            static bool said = false;
            if (!said) {
                said = true;
                Log("Textures: no room for %08lX (%.0f MB) now, with %.0f MB in use; the game's own shows until others are idle", hd->hash,
                    hd->bytes / 1048576.0, TexHdBytes(false) / 1048576.0);
            }
            g_tex_hd_room_at = GetTickCount64() + 1000;
            return nullptr;   // settled until TexHdFrameEnd looks again
        }
        g_tex_hd_loading = hd;
        TexHdQueueRead(hd);
    } else if (hd->state == TexHd::STRIP && hd->building == nullptr) {
        TexInside inside;
        TexHdBegin(device, texture, hd);   // here, with the game's texture at hand
    }
    *settled = hd->state == TexHd::READY || hd->state == TexHd::FAILED;
    return hd->state == TexHd::READY ? hd : nullptr;
}

// D5SetTexture: what to bind for the game's texture.
IDirect3DBaseTexture9* TexHdFor(IDirect3DDevice9* device, IDirect3DBaseTexture9* texture)
{
    if (!g_tex_hd_enable || !g_tex_hd_on || texture == nullptr) {
        return texture;
    }
    TexHdSlot& slot = g_tex_hd_slots[static_cast<unsigned>(reinterpret_cast<std::uintptr_t>(texture) >> 4) * 2654435761u >> 21];
    const LONG generation = g_tex_generation;
    if (slot.texture != texture || slot.generation != generation) {
        bool settled = true;
        TexHd* hd = texture->GetType() == D3DRTYPE_TEXTURE ? TexHdResolve(device, static_cast<IDirect3DTexture9*>(texture), &settled) : nullptr;
        if (!settled) {
            return texture;
        }
        slot = {texture, generation, hd};
    }
    if (slot.hd == nullptr || slot.hd->texture == nullptr) {
        return texture;
    }
    // The address may hold another kind of texture by now: releases are not watched.
    D3DSURFACE_DESC desc = {};
    if (texture->GetType() != D3DRTYPE_TEXTURE || FAILED(static_cast<IDirect3DTexture9*>(texture)->GetLevelDesc(0, &desc)) ||
        desc.Width != slot.hd->w || desc.Height != slot.hd->h || desc.Format != slot.hd->format) {
        return texture;
    }
    g_tex_hd_bound_frame = g_d5_frame_index;
    slot.hd->bound_frame = g_d5_frame_index;
    return slot.hd->texture;
}

void TexHdFrameEnd()
{
    g_tex_hd_hashed_this_frame = 0;
    if (TexHd* hd = g_tex_hd_loading) {
        if (hd->state == TexHd::FAILED) {
            D5SafeRelease(hd->building);
            TexHdClose(hd);
        } else if (hd->state == TexHd::STRIP && hd->building != nullptr) {
            TexInside inside;
            TexHdSendStrip(hd);
        }
    }
    if (g_tex_hd_room_at != 0 && GetTickCount64() >= g_tex_hd_room_at) {
        g_tex_hd_room_at = 0;
        InterlockedIncrement(&g_tex_generation);
    }
    if (g_tex_hd_log_at == 0 || GetTickCount64() < g_tex_hd_log_at) {
        return;
    }
    g_tex_hd_log_at = 0;
    unsigned ready = 0, failed = 0;
    for (const auto& hd : g_tex_hd) {
        ready += hd->state == TexHd::READY ? 1 : 0;
        failed += hd->state == TexHd::FAILED ? 1 : 0;
    }
    double free_mb = 0, largest_mb = 0;
    TexAddressSpace(&free_mb, &largest_mb);
    Log("Textures: %u of %zu replacements in use, %.0f MB, failed %u, pushed out %u | free address space %.0f MB, largest block %.0f MB (frame %ld)",
        ready, g_tex_hd.size(), TexHdBytes(false) / 1048576.0, failed, g_tex_hd_pushed_out, free_mb, largest_mb, static_cast<long>(g_d5_frame_index));
}

// Dlss5OnReset: the default pool goes; the files are read again when their textures are bound next.
void TexHdOnReset(IDirect3DDevice9* device)
{
    if (!g_tex_hd_enable) {
        return;
    }
    for (DWORD stage = 0; stage < 16; ++stage) {
        g_d5_set_texture(device, stage, nullptr);
    }
    if (TexHd* hd = g_tex_hd_loading) {
        while (hd->state == TexHd::READING) {
            Sleep(1);
        }
        D5SafeRelease(hd->building);
        TexHdClose(hd);
        if (hd->state == TexHd::STRIP) {
            hd->state = TexHd::IDLE;
        }
    }
    for (const auto& hd : g_tex_hd) {
        if (hd->texture != nullptr) {
            D5SafeRelease(hd->texture);
            hd->state = TexHd::IDLE;
        }
    }
    InterlockedIncrement(&g_tex_generation);
}

bool TexHdGone()
{
    for (const auto& hd : g_tex_hd) {
        if (hd->state != TexHd::FAILED) {
            return false;
        }
    }
    return true;
}

bool TexHdShowing()
{
    return g_tex_hd_bound_frame == g_d5_frame_index;
}
