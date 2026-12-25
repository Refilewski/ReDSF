#pragma once
// [Textures]: a texture's top mip read row by row, its content hash and a DDS file of it.
// Used by texture_survey.inl and tests/texture_survey_test.cpp.
#include <windows.h>
#include <d3d9.h>

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstring>

struct TexLayout
{
    size_t row_bytes = 0;   // of a row of 4x4 blocks, or of pixels
    UINT rows = 0;
    bool blocks = false;
    size_t Bytes() const { return row_bytes * rows; }
};

// rows == 0: a format not read here.
inline TexLayout TexLayoutOf(D3DFORMAT format, UINT w, UINT h)
{
    TexLayout l;
    UINT block = 0, pixel = 0;
    switch (static_cast<DWORD>(format)) {
    case D3DFMT_DXT1: case MAKEFOURCC('A', 'T', 'I', '1'): block = 8; break;
    case D3DFMT_DXT2: case D3DFMT_DXT3: case D3DFMT_DXT4: case D3DFMT_DXT5: case MAKEFOURCC('A', 'T', 'I', '2'): block = 16; break;
    case D3DFMT_A16B16G16R16F: case D3DFMT_A16B16G16R16: pixel = 8; break;
    case D3DFMT_A8R8G8B8: case D3DFMT_X8R8G8B8: case D3DFMT_A8B8G8R8: case D3DFMT_R32F: case D3DFMT_G16R16F: case D3DFMT_G16R16: pixel = 4; break;
    case D3DFMT_R5G6B5: case D3DFMT_A1R5G5B5: case D3DFMT_A4R4G4B4: case D3DFMT_A8L8: case D3DFMT_R16F: case D3DFMT_L16: case D3DFMT_V8U8: pixel = 2; break;
    case D3DFMT_L8: case D3DFMT_A8: pixel = 1; break;
    default: return l;
    }
    l.blocks = block != 0;
    l.row_bytes = block != 0 ? static_cast<size_t>(std::max(1u, (w + 3) / 4)) * block : static_cast<size_t>(w) * pixel;
    l.rows = block != 0 ? std::max(1u, (h + 3) / 4) : h;
    return l;
}

// FNV-1a over the size and format, then the rows without the pitch padding (as ReplayFilmHash).
inline DWORD TexHash(const D3DLOCKED_RECT& rect, const TexLayout& l, UINT w, UINT h, D3DFORMAT format)
{
    DWORD hash = 2166136261u;
    const DWORD header[3] = {w, h, static_cast<DWORD>(format)};
    for (size_t i = 0; i < sizeof(header); ++i) {
        hash = (hash ^ reinterpret_cast<const std::uint8_t*>(header)[i]) * 16777619u;
    }
    for (UINT row = 0; row < l.rows; ++row) {
        const auto* bytes = static_cast<const std::uint8_t*>(rect.pBits) + static_cast<size_t>(row) * rect.Pitch;
        for (size_t i = 0; i < l.row_bytes; ++i) {
            hash = (hash ^ bytes[i]) * 16777619u;
        }
    }
    return hash;
}

// The top mip alone. DXT and 32-bit colour, what the game's scene textures are; false for the rest.
inline bool TexWriteDds(const char* path, const D3DLOCKED_RECT& rect, const TexLayout& l, UINT w, UINT h, D3DFORMAT format)
{
    const bool colour = format == D3DFMT_A8R8G8B8 || format == D3DFMT_X8R8G8B8;
    if (l.rows == 0 || (!l.blocks && !colour)) {
        return false;
    }
    DWORD d[32] = {};
    d[0] = MAKEFOURCC('D', 'D', 'S', ' ');
    d[1] = 124;
    d[2] = 0x1007u | (l.blocks ? 0x80000u : 0x8u);   // caps, height, width, pixel format; linear size or pitch
    d[3] = h;
    d[4] = w;
    d[5] = static_cast<DWORD>(l.blocks ? l.Bytes() : l.row_bytes);
    d[19] = 32;
    if (l.blocks) {
        d[20] = 0x4;
        d[21] = static_cast<DWORD>(format);
    } else {
        d[20] = format == D3DFMT_A8R8G8B8 ? 0x41 : 0x40;
        d[22] = 32;
        d[23] = 0x00FF0000;
        d[24] = 0x0000FF00;
        d[25] = 0x000000FF;
        d[26] = format == D3DFMT_A8R8G8B8 ? 0xFF000000 : 0;
    }
    d[27] = 0x1000;
    FILE* f = nullptr;
    if (fopen_s(&f, path, "wb") != 0 || f == nullptr) {
        return false;
    }
    bool ok = std::fwrite(d, sizeof(d), 1, f) == 1;
    for (UINT row = 0; ok && row < l.rows; ++row) {
        ok = std::fwrite(static_cast<const std::uint8_t*>(rect.pBits) + static_cast<size_t>(row) * rect.Pitch, l.row_bytes, 1, f) == 1;
    }
    ok = std::fclose(f) == 0 && ok;
    if (!ok) {
        std::remove(path);   // a full disk: no half files
    }
    return ok;
}
