// dsf_bridge.dll: a bridge to the running Driver.exe 1.04 (PC). attach.exe loads it, also a new version in place of an old one without restarting the game; it writes nothing to the game's folder.
// All through the pipe \\.\pipe\dsf-bridge (this computer only):
//   1. Lua: a text run in the game's Lua, in the game's thread, between its own calls.
//   2. Picture: a list of the drawing passes of a frame, and any of them or the finished frame saved to a file.
//   3. Driving: throttle, brake and steering of the player's car put in before the physics step (on request).
//   4. Menu: straight into the game, and an answer to the message about Ubisoft's server.
//   5. Which functions of the game run for the first time (code/live.py).
//   6. Shift: the player's stick put in, the camera written down after each of its steps (1/120 s).
//   7. The cameras of the car: where to look put in (as a stick), the camera and the car written down after each step (1/120 s).
//   8. The beginning: without the film of Ubisoft, and the legal screen only as long as the game still loads.
//   9. The clock and chance: a fixed piece of game time for each picture (faster or slower than real time), every random number from one seed.
//  11. Which lines of the game's scripts run for the first time (code/live.py).
//  10. A scene: Lua at given steps of the game's clock (1/120 s), and a record of what happens: sounds, sirens, values.
// Message: u32 kind, u32 length, content. Answer: u32 state (0 = good), u32 length, content.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <tlhelp32.h>
#include <d3d9.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <algorithm>
#include <initializer_list>
#include <intrin.h>
#include <string>
#include <unordered_map>
#include <vector>

struct lua_State;
constexpr uint32_t kCalls[2] = {0x005E4771, 0x005E48E5};    // the two places where the game's engine calls lua_pcall
constexpr uint32_t kStep = 0x008C0DF0, kEngine = 0x00FE7228;
lua_State*& gameL = *(lua_State**)0x0122B498;
IDirect3DDevice9*& gameDevice = *(IDirect3DDevice9**)0x019B0CD4;
const auto luaPcall = (int(__cdecl*)(lua_State*, int, int, int))0x005F1CA0;
const auto luaLoad = (int(__cdecl*)(lua_State*, const char*, size_t, const char*))0x00607A50;
const auto luaStr = (const char*(__cdecl*)(lua_State*, int, size_t*))0x005F2D20;
const auto luaTop = (void(__cdecl*)(lua_State*, int))0x005E9310;

volatile bool gone_; HANDLE watch_;
LONG luaCalls_, frames_, steps_; DWORD luaThread_, picThread_;

// ---- A job: the thread of the pipe puts it in, the thread of the game does it ----
struct Job {
  volatile LONG state = 0;      // 0 free, 1 waits, 2 being done, 3 ready
  std::string in, out; bool ok = false;
  HANDLE done = CreateEventW(0, FALSE, FALSE, 0);
  bool take() { return state == 1 && InterlockedCompareExchange(&state, 2, 1) == 1; }
  void finish(bool good, std::string text) { ok = good; out = std::move(text); state = 3; SetEvent(done); }
  bool run(std::string text, DWORD ms, const char* late) {
    in = std::move(text); ResetEvent(done); state = 1;
    if (WaitForSingleObject(done, ms) && InterlockedCompareExchange(&state, 0, 1) == 1) { out = late; return false; }
    if (state != 3) WaitForSingleObject(done, INFINITE);
    state = 0; return ok;
  }
} luaJob_, picJob_;

// ---- 1. Lua ----
void serveLua(lua_State* L) {
  auto cells = (uint8_t**)((uint8_t*)L + 8);                 // top, base; a value on the stack has 8 bytes
  int top = (int)(cells[0] - cells[1]) / 8;
  int bad = luaLoad(L, luaJob_.in.data(), luaJob_.in.size(), "=bridge");
  if (!bad) bad = luaPcall(L, 0, 1, 0);
  size_t n = 0; const char* s = luaStr(L, -1, &n);
  std::string r = s ? std::string(s, n) : "nil";
  luaTop(L, top);
  luaJob_.finish(!bad, r);
}
// ---- 11. Which lines of the scripts run: Lua's own hook for each line, as debug.sethook sets it. Every line is told once ----
// lua_State: +0x10 what all share, +0x14 the call now (+4 where its function is), +0x36 for what the hook is called (4 = lines), +0x38 +0x3C counters, +0x40 the hook. Shared: +0x1C all objects, in a list. A function: +0x10 its code; that: +0x20 its file, +0x3C its first line. A text: +8 its sum, +16 its letters
struct Line { uint32_t file, line; bool operator==(const Line& o) const { return file == o.file && line == o.line; } }; struct LineSum { size_t operator()(const Line& l) const { return l.file ^ l.line * 0x9E3779B1u; } };
std::unordered_map<Line, bool, LineSum> ran_; std::string lines_; Line quick_[1 << 14]; volatile LONG lining_, forget_; CRITICAL_SECTION lineLock_;   // lining_: 0 off, 1 the hook still has to be set, 2 on
void __cdecl eachLine(lua_State* L, int32_t* told) {
  auto s = (uint32_t*)L; if (!lining_) { *((uint8_t*)L + 0x36) = 0; s[0x40 / 4] = 0; return; }   // the end: each coroutine takes its hook away by itself
  if (told[0] != 2) return;
  uint32_t code = *(uint32_t*)(**(uint32_t**)(s[0x14 / 4] + 4) + 0x10), file = *(uint32_t*)(code + 0x20); Line l{*(uint32_t*)(file + 8), (uint32_t)told[5]};
  if (forget_) { memset(quick_, 0, sizeof quick_); forget_ = 0; }
  Line& q = quick_[LineSum()(l) >> 7 & (std::size(quick_) - 1)]; if (q == l) return; q = l;
  EnterCriticalSection(&lineLock_); if (ran_.emplace(l, true).second && lines_.size() < 4u << 20) { char b[40]; lines_.append(b, snprintf(b, sizeof b, "%u %u %u ", l.line, *(uint32_t*)(code + 0x3C), l.file)).append((char*)file + 16).push_back('\n'); } LeaveCriticalSection(&lineLock_);
}
void hookLines(lua_State* L) {                                // in the thread of the game's Lua: this state and every coroutine; a new one takes the hook from the one that makes it
  auto set = [](uint32_t s) { if (*(uint32_t*)(s + 0x40) && *(uint32_t*)(s + 0x40) != (uint32_t)eachLine) return; *(uint32_t*)(s + 0x38) = *(uint32_t*)(s + 0x3C) = 0; *(uint32_t*)(s + 0x40) = (uint32_t)eachLine; *(uint8_t*)(s + 0x36) = 4; };
  set((uint32_t)L); for (uint32_t o = *(uint32_t*)(((uint32_t*)L)[4] + 0x1C); o; o = *(uint32_t*)o) if (*(uint8_t*)(o + 4) == 8) set(o);
}
void sceneLua(lua_State* L);
int __cdecl hookPcall(lua_State* L, int args, int results, int handler) {
  static int depth; static DWORD thread;
  bool mine = L == gameL && (!depth || thread == GetCurrentThreadId());
  if (mine) { thread = GetCurrentThreadId(); if (!depth++ && lining_ == 1 && InterlockedCompareExchange(&lining_, 2, 1) == 1) hookLines(L); }
  int bad = luaPcall(L, args, results, handler);
  if (mine && !--depth) { luaCalls_++; luaThread_ = thread; sceneLua(L); if (luaJob_.take()) serveLua(L); }
  return bad;
}

// ---- 2. Picture ----
// The console picture for the time of a photo: both shaders (pixel and vertex) of the mod "PostProcess Enable" in place of the last step of the picture (only on the graphics card, the game's files stay as they are).
// The job: Film, colour table 16^3 BGRA, grain 128 x 128 DXT1, pixel shader, vertex shader. was, wasV: FNV-1a sums of the game's shaders. Formulas of the constants: 0x5DC580 and the first part of the mod's vertex shader.
struct Film { uint32_t was, wasV; float grain, from, frame, border, at[2]; uint32_t pixel; }; IDirect3DVertexShader9* filmVs_; std::string film_; IDirect3DPixelShader9* filmPs_; IDirect3DVolumeTexture9* filmLut_; IDirect3DTexture9* filmGrain_; int filmed_;
constexpr size_t kLut = 16384, kGrain = 8192;
void filmEnd() { if (filmPs_) filmPs_->Release(); if (filmVs_) filmVs_->Release(); if (filmLut_) filmLut_->Release(); if (filmGrain_) filmGrain_->Release(); filmPs_ = 0; filmVs_ = 0; filmLut_ = 0; filmGrain_ = 0; }
struct Pass { IDirect3DSurface9* rt; D3DSURFACE_DESC d; uint32_t draws, prims, depth; };
std::vector<Pass> now_, last_;
std::vector<int> want_;
std::wstring prefix_; std::string report_;
int phase_;                    // 0 nothing, 1 list of the passes, 2 saving
bool dirty_;                   // the render target has changed: the next draw opens a new pass

int pixelSize(D3DFORMAT f) {
  switch ((int)f) {
    case D3DFMT_A32B32G32R32F: return 16;
    case D3DFMT_A16B16G16R16F: case D3DFMT_A16B16G16R16: case D3DFMT_G32R32F: return 8;
    case D3DFMT_A8R8G8B8: case D3DFMT_X8R8G8B8: case D3DFMT_A2R10G10B10: case D3DFMT_A2B10G10R10: case D3DFMT_R32F:
    case D3DFMT_G16R16: case D3DFMT_G16R16F: case D3DFMT_A8B8G8R8: case D3DFMT_X8B8G8R8: return 4;
    case D3DFMT_R16F: case D3DFMT_R5G6B5: case D3DFMT_A8L8: case D3DFMT_L16: return 2;
    case D3DFMT_L8: case D3DFMT_A8: return 1;
  }
  return 0;
}
void say(const char* f, ...) { char b[400]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a); report_ += b; }

// The file: "DSFO", width, height, D3D format, bytes per pixel, then the rows without gaps.
void save(IDirect3DDevice9* dev, IDirect3DSurface9* rt, const wchar_t* name) {
  D3DSURFACE_DESC d; rt->GetDesc(&d); int bpp = pixelSize(d.Format);
  std::wstring path = prefix_ + name; IDirect3DSurface9 *plain = 0, *mem = 0; D3DLOCKED_RECT r; HRESULT h = E_FAIL;
  const char* where = "format";
  if (bpp) {
    where = "CreateRenderTarget"; h = dev->CreateRenderTarget(d.Width, d.Height, d.Format, D3DMULTISAMPLE_NONE, 0, FALSE, &plain, 0);
    if (SUCCEEDED(h)) { where = "StretchRect"; h = dev->StretchRect(rt, 0, plain, 0, D3DTEXF_NONE); }
    if (SUCCEEDED(h)) { where = "memory"; h = dev->CreateOffscreenPlainSurface(d.Width, d.Height, d.Format, D3DPOOL_SYSTEMMEM, &mem, 0); }
    if (SUCCEEDED(h)) { where = "GetRenderTargetData"; h = dev->GetRenderTargetData(plain, mem); }
    if (SUCCEEDED(h)) { where = "LockRect"; h = mem->LockRect(&r, 0, D3DLOCK_READONLY); }
    if (SUCCEEDED(h)) {
      where = "file"; h = E_FAIL;
      HANDLE f = CreateFileW(path.c_str(), GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0);
      if (f != INVALID_HANDLE_VALUE) {
        uint32_t head[5] = {0x4F465344, d.Width, d.Height, (uint32_t)d.Format, (uint32_t)bpp}; DWORD w; BOOL ok = WriteFile(f, head, sizeof head, &w, 0);
        std::vector<uint8_t> all((size_t)d.Width * bpp * d.Height);
        for (UINT y = 0; y < d.Height; y++) memcpy(&all[(size_t)y * d.Width * bpp], (uint8_t*)r.pBits + y * r.Pitch, d.Width * bpp);
        ok = ok && WriteFile(f, all.data(), (DWORD)all.size(), &w, 0) && w == all.size();
        CloseHandle(f); if (ok) h = S_OK;
      }
      mem->UnlockRect();
    }
  }
  if (mem) mem->Release();
  if (plain) plain->Release();
  if (SUCCEEDED(h)) say("file %ls %u %u %d\n", name, d.Width, d.Height, d.Format);
  else say("error %ls %s %08lx format %d\n", name, where, h, d.Format);
}

typedef HRESULT(WINAPI* PresentFn)(IDirect3DDevice9*, const RECT*, const RECT*, HWND, const RGNDATA*);
typedef HRESULT(WINAPI* TargetFn)(IDirect3DDevice9*, DWORD, IDirect3DSurface9*);
typedef HRESULT(WINAPI* DrawFn)(IDirect3DDevice9*, D3DPRIMITIVETYPE, UINT, UINT);
typedef HRESULT(WINAPI* DrawIFn)(IDirect3DDevice9*, D3DPRIMITIVETYPE, INT, UINT, UINT, UINT, UINT);
typedef HRESULT(WINAPI* DrawUFn)(IDirect3DDevice9*, D3DPRIMITIVETYPE, UINT, const void*, UINT);
PresentFn present_; TargetFn target_; DrawFn draw_; DrawIFn drawI_; DrawUFn drawU_;

// State of one draw (on request, -2 in the job): shaders, their constants, textures and whether they are read as sRGB. views.py reads this layout.
struct Draw { uint32_t ps, vs, prims, srgbWrite; float p[64][4], v[64][4]; struct { uint32_t size, format, srgb, filter; float bias; } t[8]; }; // filter: enlarging, reducing, smaller versions (a byte each, as in Direct3D 9)
std::vector<Draw> draws_; bool states_; struct Known { void* at; uint32_t hash; }; std::vector<Known> known_;
template <class T> uint32_t program(T* s) {                   // FNV-1a of the bytes of a shader, as in gpch.py
  if (!s) return 0;
  for (Known& k : known_) if (k.at == s) return k.hash;
  UINT n = 0; s->GetFunction(0, &n); std::string b(n, 0); s->GetFunction(b.data(), &n); uint32_t h = 2166136261u;
  for (unsigned char c : b) h = (h ^ c) * 16777619u;
  known_.push_back({s, h}); return h;
}
// Which draw changes one pixel: its colour is read before every draw and at the end of the pass.
bool watch1_; POINT spot_; IDirect3DSurface9 *dot_, *dotMem_; uint8_t was_[16];
void dotEnd() { if (dot_) dot_->Release(); if (dotMem_) dotMem_->Release(); dot_ = dotMem_ = 0; }
void look(IDirect3DDevice9* dev, const Pass& p, int draw) {
  int n = pixelSize(p.d.Format); if (!n || spot_.x >= (LONG)p.d.Width || spot_.y >= (LONG)p.d.Height) return;
  if (!dot_ && (FAILED(dev->CreateRenderTarget(1, 1, p.d.Format, D3DMULTISAMPLE_NONE, 0, FALSE, &dot_, 0)) || FAILED(dev->CreateOffscreenPlainSurface(1, 1, p.d.Format, D3DPOOL_SYSTEMMEM, &dotMem_, 0)))) { dotEnd(); return; }
  RECT a{spot_.x, spot_.y, spot_.x + 1, spot_.y + 1}, b{0, 0, 1, 1}; D3DLOCKED_RECT r;
  if (FAILED(dev->StretchRect(p.rt, &a, dot_, &b, D3DTEXF_NONE)) || FAILED(dev->GetRenderTargetData(dot_, dotMem_)) || FAILED(dotMem_->LockRect(&r, 0, D3DLOCK_READONLY))) return;
  if (!draw || memcmp(was_, r.pBits, n)) { say("pixel after %d", draw); for (int i = 0; i < n; i++) say(i ? "%02x" : " %02x", ((uint8_t*)r.pBits)[i]); say("\n"); memcpy(was_, r.pBits, n); }
  dotMem_->UnlockRect();
}
void note(IDirect3DDevice9* dev, uint32_t prims) {
  int k = (int)now_.size() - 1; bool mine = false; for (int w : want_) mine |= w == k;
  if (!mine) return;
  Draw d{}; d.prims = prims; IDirect3DPixelShader9* ps = 0; IDirect3DVertexShader9* vs = 0;
  if (SUCCEEDED(dev->GetPixelShader(&ps)) && ps) { d.ps = program(ps); ps->Release(); }
  if (SUCCEEDED(dev->GetVertexShader(&vs)) && vs) { d.vs = program(vs); vs->Release(); }
  dev->GetPixelShaderConstantF(0, d.p[0], 64); dev->GetVertexShaderConstantF(0, d.v[0], 64); dev->GetRenderState(D3DRS_SRGBWRITEENABLE, (DWORD*)&d.srgbWrite);
  for (int i = 0; i < 8; i++) {
    IDirect3DBaseTexture9* t = 0; if (FAILED(dev->GetTexture(i, &t)) || !t) continue;
    D3DSURFACE_DESC e; if (t->GetType() == D3DRTYPE_TEXTURE && SUCCEEDED(((IDirect3DTexture9*)t)->GetLevelDesc(0, &e))) { d.t[i].size = e.Width << 16 | e.Height; d.t[i].format = e.Format; }
    t->Release(); dev->GetSamplerState(i, D3DSAMP_SRGBTEXTURE, (DWORD*)&d.t[i].srgb); dev->GetSamplerState(i, D3DSAMP_MIPMAPLODBIAS, (DWORD*)&d.t[i].bias);
    DWORD q; int at = 0; for (auto s : {D3DSAMP_MAGFILTER, D3DSAMP_MINFILTER, D3DSAMP_MIPFILTER}) { dev->GetSamplerState(i, s, &q); d.t[i].filter |= q << 8 * at++; }
  }
  draws_.push_back(d);
}

void endPass(IDirect3DDevice9* dev) {
  if (phase_ != 2 || now_.empty() || dirty_) return;
  int k = (int)now_.size() - 1;
  for (int w : want_) if (w == k) {
    wchar_t n[32]; swprintf(n, 32, L"-%d.raw", k); Pass& p = now_[k];
    if (k >= (int)last_.size() || last_[k].d.Width != p.d.Width || last_[k].d.Format != p.d.Format) say("note: pass %d is not the same as in the list\n", k);
    int keep = phase_; phase_ = 0; if (watch1_) look(dev, p, p.draws), dotEnd(); save(dev, p.rt, n); phase_ = keep;
    say("draws %u, in the list %u\n", p.draws, k < (int)last_.size() ? last_[k].draws : 0);
    if (states_) {
      swprintf(n, 32, L"-%d.state", k); HANDLE f = CreateFileW((prefix_ + n).c_str(), GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0); DWORD w = 0, all = (DWORD)(draws_.size() * sizeof(Draw));
      bool ok = f != INVALID_HANDLE_VALUE && WriteFile(f, draws_.data(), all, &w, 0) && w == all; if (f != INVALID_HANDLE_VALUE) CloseHandle(f);
      say(ok ? "states %u, %u bytes each\n" : "error states %u %u\n", (uint32_t)draws_.size(), (uint32_t)sizeof(Draw)); draws_.clear();
    }
  }
  dirty_ = true;
}
void count(IDirect3DDevice9* dev, uint32_t prims) {
  if (!phase_) return;
  if (dirty_ || now_.empty()) {
    IDirect3DSurface9 *rt = 0, *z = 0; if (FAILED(dev->GetRenderTarget(0, &rt)) || !rt) return;
    Pass p{rt}; rt->GetDesc(&p.d); rt->Release();             // only pointers are compared, the game keeps its targets
    if (SUCCEEDED(dev->GetDepthStencilSurface(&z)) && z) { D3DSURFACE_DESC d; z->GetDesc(&d); p.depth = d.Format; z->Release(); }
    now_.push_back(p); dirty_ = false;
  }
  if (watch1_ && phase_ == 2) for (int w : want_) if (w == (int)now_.size() - 1) { int keep = phase_; phase_ = 0; look(dev, now_.back(), now_.back().draws); phase_ = keep; }
  now_.back().draws++; now_.back().prims += prims;
  if (states_ && phase_ == 2) note(dev, prims);
}
// For one draw: shader, constants, textures and filters of the console, then everything back, because the game remembers what it has set.
struct Swap {
  IDirect3DDevice9* dev; IDirect3DPixelShader9* ps = 0; IDirect3DVertexShader9* vs = 0; bool on = false; float c[6][4], v[12][4]; IDirect3DBaseTexture9* t[3] = {}; DWORD s[3][7];
  static constexpr D3DSAMPLERSTATETYPE kinds[7] = {D3DSAMP_ADDRESSU, D3DSAMP_ADDRESSV, D3DSAMP_ADDRESSW, D3DSAMP_MAGFILTER, D3DSAMP_MINFILTER, D3DSAMP_MIPFILTER, D3DSAMP_SRGBTEXTURE};
  Swap(IDirect3DDevice9* d) : dev(d) {
    if (!phase_ || film_.empty()) return;
    Film f; memcpy(&f, film_.data(), sizeof f); const char* at = film_.data() + sizeof f;
    if (FAILED(dev->GetPixelShader(&ps)) || !ps || program(ps) != f.was || FAILED(dev->GetVertexShader(&vs)) || !vs) return;
    if (program(vs) != f.wasV) { say("error: another vertex shader %08x\n", program(vs)); return; }
    if (!filmPs_) {
      D3DLOCKED_BOX b; D3DLOCKED_RECT r;
      if (FAILED(dev->CreatePixelShader((const DWORD*)(at + kLut + kGrain), &filmPs_)) || FAILED(dev->CreateVertexShader((const DWORD*)(at + kLut + kGrain + f.pixel), &filmVs_)) || FAILED(dev->CreateVolumeTexture(16, 16, 16, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &filmLut_, 0)) || FAILED(dev->CreateTexture(128, 128, 1, 0, D3DFMT_DXT1, D3DPOOL_MANAGED, &filmGrain_, 0))
          || FAILED(filmLut_->LockBox(0, &b, 0, 0))) { say("error: cannot make the console picture\n"); filmEnd(); return; }
      for (int z = 0; z < 16; z++) for (int y = 0; y < 16; y++) memcpy((char*)b.pBits + z * b.SlicePitch + y * b.RowPitch, at + (z * 16 + y) * 64, 64);
      filmLut_->UnlockBox(0); if (FAILED(filmGrain_->LockRect(0, &r, 0, 0))) { filmEnd(); return; }
      for (int y = 0; y < 32; y++) memcpy((char*)r.pBits + y * r.Pitch, at + kLut + y * 256, 256);
      filmGrain_->UnlockRect(0);
    }
    dev->GetPixelShaderConstantF(0, c[0], 6); dev->GetVertexShaderConstantF(0, v[0], 12); D3DVIEWPORT9 p; dev->GetViewport(&p); float w = (float)p.Width, h = (float)p.Height, bw = w / f.border, bh = h / f.border;
    float n[6][4] = {{c[0][0], c[0][1], c[0][2], c[0][3]}, {}, {f.grain * .5f, f.from, 1, 0}, {.2125f, .7154f, .0721f, f.from}, {f.frame, 1, 0, 0}, {c[1][0], c[1][1], c[1][2], c[1][3]}};
    float u[12][4]; memcpy(u, v, sizeof u);                       // 0-2 (exposure) are the same in both shaders
    const float mine_[][5] = {{3, bw, bh}, {4, 1 / (bw - 2), 1 / (bh - 2)}, {8, bw - 2, bh - 2}, {9, v[3][0], v[3][1], v[3][2], v[3][3]}, {10, f.at[0], f.at[1], w / 128, h / 128}, {11, v[4][0], v[4][1], v[4][2], v[4][3]}};
    for (auto& q : mine_) memcpy(u[(int)q[0]], q + 1, 16);
    dev->SetVertexShader(filmVs_); dev->SetVertexShaderConstantF(0, u[0], 12); dev->SetPixelShader(filmPs_); dev->SetPixelShaderConstantF(0, n[0], 6); IDirect3DBaseTexture9* mine[3] = {filmLut_, filmLut_, filmGrain_};
    for (int i = 0; i < 3; i++) {
      DWORD a = i == 2 ? D3DTADDRESS_WRAP : D3DTADDRESS_CLAMP, w[7] = {a, a, a, D3DTEXF_LINEAR, D3DTEXF_LINEAR, D3DTEXF_NONE, 0};
      dev->GetTexture(3 + i, &t[i]); dev->SetTexture(3 + i, mine[i]); for (int k = 0; k < 7; k++) dev->GetSamplerState(3 + i, kinds[k], &s[i][k]), dev->SetSamplerState(3 + i, kinds[k], w[k]);
    }
    on = true; filmed_++; if (phase_ == 2) say("console pass %d screen %.0f x %.0f\n", (int)now_.size() - 1, w, h);
  }
  ~Swap() {
    if (on) {
      dev->SetVertexShader(vs); dev->SetVertexShaderConstantF(0, v[0], 12); dev->SetPixelShader(ps); dev->SetPixelShaderConstantF(0, c[0], 6);
      for (int i = 0; i < 3; i++) { dev->SetTexture(3 + i, t[i]); if (t[i]) t[i]->Release(); for (int k = 0; k < 7; k++) dev->SetSamplerState(3 + i, kinds[k], s[i][k]); }
    }
    if (ps) ps->Release();
    if (vs) vs->Release();
  }
};
HRESULT WINAPI hookTarget(IDirect3DDevice9* dev, DWORD i, IDirect3DSurface9* s) {
  if (phase_ && !i && (now_.empty() || now_.back().rt != s)) endPass(dev), dirty_ = true;
  return target_(dev, i, s);
}
HRESULT WINAPI hookDraw(IDirect3DDevice9* d, D3DPRIMITIVETYPE t, UINT s, UINT n) { count(d, n); Swap x(d); return draw_(d, t, s, n); }
HRESULT WINAPI hookDrawI(IDirect3DDevice9* d, D3DPRIMITIVETYPE t, INT b, UINT m, UINT v, UINT s, UINT n) { count(d, n); Swap x(d); return drawI_(d, t, b, m, v, s, n); }
HRESULT WINAPI hookDrawU(IDirect3DDevice9* d, D3DPRIMITIVETYPE t, UINT n, const void* v, UINT z) { count(d, n); Swap x(d); return drawU_(d, t, n, v, z); }

void slot(void** table, int i, void* to, void** old) {
  if (table[i] == to) return;
  DWORD p; if (!VirtualProtect(table + i, 4, PAGE_EXECUTE_READWRITE, &p)) return;
  *old = table[i]; InterlockedExchangePointer(table + i, to); VirtualProtect(table + i, 4, p, &p);
}
void unslot(void** table, int i, void* mine, void* old) {
  if (table[i] != mine) return;
  DWORD p; if (VirtualProtect(table + i, 4, PAGE_EXECUTE_READWRITE, &p)) { InterlockedExchangePointer(table + i, old); VirtualProtect(table + i, 4, p, &p); }
}
void listen(IDirect3DDevice9* dev, bool on) {
  void** t = *(void***)dev;
  if (on) {
    slot(t, 37, (void*)hookTarget, (void**)&target_); slot(t, 81, (void*)hookDraw, (void**)&draw_);
    slot(t, 82, (void*)hookDrawI, (void**)&drawI_); slot(t, 83, (void*)hookDrawU, (void**)&drawU_);
  } else {
    unslot(t, 37, (void*)hookTarget, (void*)target_); unslot(t, 81, (void*)hookDraw, (void*)draw_);
    unslot(t, 82, (void*)hookDrawI, (void*)drawI_); unslot(t, 83, (void*)hookDrawU, (void*)drawU_);
  }
}
// Job for a picture: first line = start of the file name (UTF-8, empty = only the list), second = numbers of passes, -1 = finished frame, -2 = also the state of the draws of each pass (a .state file), third (optional) = a pixel "x y": which draws change it.
void frameEnd(IDirect3DDevice9* dev) {
  frames_++; picThread_ = GetCurrentThreadId();
  if (phase_ == 1) {
    last_ = now_; now_.clear(); dirty_ = true;
    if (!prefix_.empty()) { phase_ = 2; report_.clear(); return; }
    phase_ = 0; listen(dev, false);
    for (size_t i = 0; i < last_.size(); i++) {
      Pass& p = last_[i];
      say("%d target %08x %ux%u format %d samples %d depth %u draws %u triangles %u\n", (int)i, (uint32_t)p.rt, p.d.Width, p.d.Height, p.d.Format, p.d.MultiSampleType, p.depth, p.draws, p.prims);
    }
    picJob_.finish(true, report_); return;
  }
  if (phase_ == 2) {
    endPass(dev); phase_ = 0; listen(dev, false); filmEnd();
    for (int w : want_) if (w == -1) {
      IDirect3DSurface9* b = 0; if (SUCCEEDED(dev->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &b)) && b) { save(dev, b, L"-frame.raw"); b->Release(); }
    } else if (w >= (int)now_.size()) say("error: there was no pass %d in this frame\n", w);
    if (!film_.empty() && !filmed_) say("error: the frame had no last step of the picture\n");
    now_.clear(); picJob_.finish(report_.find("error") == std::string::npos, report_); return;
  }
  if (picJob_.take()) {
    size_t n = picJob_.in.find('\n'); std::string a = picJob_.in.substr(0, n), b = n == std::string::npos ? "" : picJob_.in.substr(n + 1);
    wchar_t w[MAX_PATH] = {}; MultiByteToWideChar(CP_UTF8, 0, a.c_str(), -1, w, MAX_PATH); prefix_ = w; want_.clear(); states_ = false; draws_.clear(); known_.clear();
    for (const char* s = b.c_str(); *s && *s != '\n';) { char* e; long v = strtol(s, &e, 10); if (e == s) break; if (v == -2) states_ = true; else want_.push_back(v); s = e; }
    size_t m = b.find('\n'); watch1_ = m != std::string::npos && sscanf(b.c_str() + m, "%ld %ld", &spot_.x, &spot_.y) == 2;
    report_.clear(); now_.clear(); dirty_ = true; filmed_ = 0; phase_ = 1; listen(dev, true);
  }
}
HRESULT WINAPI hookPresent(IDirect3DDevice9* dev, const RECT* a, const RECT* b, HWND w, const RGNDATA* r) {
  if (dev == gameDevice) frameEnd(dev);
  return present_(dev, a, b, w, r);
}

// ---- 3. Driving ----
struct Drive { float gas, brake, stick; uint32_t hand; };     // one entry for each physics step (0.04 s); stick = steering wheel -1..1; hand: 1 the handbrake, 8 the horn
std::vector<Drive> plan_; volatile LONG at_ = -1; std::string track_, whole_; CRITICAL_SECTION lock_;   // whole_: the whole body of the car (0x1400 bytes) before each step and after it, as in the logger of physics/
bool copy(void* to, uint32_t from, uint32_t n) {
  SIZE_T got = 0; if (from > 0xFFFF && ReadProcessMemory(GetCurrentProcess(), (const void*)from, to, n, &got) && got == n) return true;
  memset(to, 0, n); return false;
}
uint32_t rd(uint32_t a) { uint32_t v; copy(&v, a, 4); return v; }
// The player's car: the same way as in the logger. Returns the body on which the physics step works.
uint32_t player() {
  uint32_t m = rd(rd(kEngine) + 0x684), gv = m && !rd(m + 0x688) ? rd(m + 0x678) : 0;
  uint32_t p = gv && rd(gv + 0x544) == 3 ? rd(rd(gv + 0x53C) + 8) : 0, body = p ? rd(p + 0x1150) : 0; return body ? body : p;
}
// ---- 10. A scene. Its time is the game's own clock, so it also holds at another pace and while the player's car is not driven (Shift) ----
uint32_t ticks() { return rd(rd(rd(kEngine) + 0x7C) + 8); }   // steps of 1/120 s since the start
struct Cue { uint32_t at; std::string text; }; std::vector<Cue> cues_; size_t cue_; std::string watch_lua_, record_; volatile LONG scene_; uint32_t began_, seen_, every_;   // scene_: 0 none, 1 waits for its plan of driving, 2 runs
constexpr uint32_t kEnd = 0xFFFFFFFF; constexpr size_t kMost = 12u << 20;
void tell(const char* f, ...) {
  if (scene_ != 2) return; char b[900]; int n = snprintf(b, sizeof b, "%u ", ticks() - began_); va_list a; va_start(a, f); n += vsnprintf(b + n, sizeof b - n, f, a); va_end(a); n = n < (int)sizeof b - 1 ? n : (int)sizeof b - 2; b[n++] = '\n';
  EnterCriticalSection(&lock_); if (record_.size() < kMost) record_.append(b, n); LeaveCriticalSection(&lock_);
}
LONG place() {                                                // which entry of the plan is due
  LONG i = at_; if (i < 0 || !scene_) return i;
  return scene_ == 1 ? 0 : (LONG)((ticks() - began_) / 4.8 + .5);  // 0.04 s are 4.8 steps
}
std::string runLua(lua_State* L, const std::string& t, bool& good) {
  auto cells = (uint8_t**)((uint8_t*)L + 8); int top = (int)(cells[0] - cells[1]) / 8; int bad = luaLoad(L, t.data(), t.size(), "=scene"); if (!bad) bad = luaPcall(L, 0, 1, 0);
  size_t n = 0; const char* s = luaStr(L, -1, &n); std::string r = s ? std::string(s, n) : ""; luaTop(L, top); good = !bad; for (char& c : r) if (c == '\n' || c == '\r') c = ' '; return r;
}
void sceneLua(lua_State* L) {
  if (scene_ != 2) return;
  uint32_t t = ticks() - began_; bool good;
  while (scene_ == 2 && cue_ < cues_.size() && cues_[cue_].at <= t) { std::string text = cues_[cue_].text; cue_++; std::string r = runLua(L, text, good); tell(good ? "did %s" : "error %s", r.c_str()); }
  if (seen_ != kEnd && t < seen_ + every_) return;
  seen_ = t; float b[24] = {}, hurt = 0; uint32_t m = rd(rd(kEngine) + 0x684), gv = m ? rd(m + 0x678) : 0, body = player(); if (body) copy(b, body, 0x5C); if (uint32_t car = gv && rd(gv + 0x544) == 3 ? rd(rd(gv + 0x53C) + 8) : 0) copy(&hurt, car + 0x11C8, 4);   // physicsCar.damage, 0 to 1
  uint32_t lamps = gv ? rd(gv + 0x55C) : 0; std::string r = watch_lua_.empty() ? "" : runLua(L, watch_lua_, good);
  tell("now body=%d x=%.4f y=%.4f z=%.4f vx=%.4f vy=%.4f vz=%.4f zx=%.6f zz=%.6f damage=%.5f siren=%u lamps=%u %s", body != 0, b[12], b[13], b[14], b[16], b[17], b[18], b[8], b[10], hurt, gv ? rd(gv + 0x5F0) & 0xFF : 0, lamps ? rd(lamps + 0x220) >> 6 & 1 : 0, r.c_str());
}
constexpr uint32_t kSound = 0x00C54DA0; typedef uint32_t(__cdecl* SoundFn)(uint32_t, uint32_t, uint32_t, void*, void*, uint32_t, void*); SoundFn sound_;
uint32_t __cdecl hookSound(uint32_t id, uint32_t who, uint32_t flags, void* call, void* cookie, uint32_t n, void* more) {
  uint32_t from = (uint32_t)_ReturnAddress(), r = sound_(id, who, flags, call, cookie, n, more); tell("sound %08X who %08X from %08X%s", id, who, from, r ? "" : " silent"); return r;
}

// ---- 9. The clock and chance ----
constexpr uint32_t kBeat = 0x0085D820; typedef uint32_t*(__thiscall* BeatFn)(uint32_t, uint32_t*, uint64_t); BeatFn beat_; float piece_, rate_; volatile LONG loops_; double due_;
// The main loop hands the time since its last turn (at most one picture) to the list of things to do; here it gets a fixed piece instead, and waits only as long as the pace asks for
uint32_t* __fastcall hookBeat(uint32_t self, void*, uint32_t* out, uint64_t budget) {
  loops_++; float piece = piece_; if (piece <= 0) return beat_(self, out, budget);
  LARGE_INTEGER hz, now; QueryPerformanceFrequency(&hz);
  if (float rate = rate_; rate > 0) { for (;;) { QueryPerformanceCounter(&now); double t = (double)now.QuadPart / hz.QuadPart; if (t > due_ + .1 || t < due_ - 1) due_ = t; if (t >= due_) break; Sleep(due_ - t > .002 ? 1 : 0); } due_ += piece / rate; }
  return beat_(self, out, (uint64_t)(hz.QuadPart * (double)piece + .5));
}
// The code for the online game talks to Windows once in every turn of the loop: at full pace that was 40 % of the time (measured 2026-12-29). When the clock is ours it gets a turn only as often as in ordinary play, 120 times in a real second.
constexpr uint32_t kOnline = 0x004AA170; typedef void(__cdecl* OnlineFn)(); OnlineFn online_; double talked_;
void __cdecl hookOnline() {
  if (piece_ > 0) { LARGE_INTEGER hz, now; QueryPerformanceFrequency(&hz); QueryPerformanceCounter(&now); double t = (double)now.QuadPart / hz.QuadPart; if (t - talked_ < 1. / 120 && t >= talked_) return; talked_ = t; }
  online_();
}
// The game keeps many states of chance (17 words each). Only those sown from a clock get a number of ours, one that depends on the seed, on who sows and how many times. A number that the game chose itself stays: the lanes of a road are
// sown with the road's number (0x77BD90) and must come out the same every time. Until 2026-12-30 they got new numbers too, and the traffic stopped the game at its own checks (int3 at 0x77CB5A, 0x77ECDD).
// A state from before the seed is sown anew when somebody draws from it, so only living ones are touched.
constexpr uint32_t kSow = 0x00866370, kDraws[4] = {0x00866260, 0x008662A0, 0x008662E0, 0x00866320}; typedef void(__thiscall* SowFn)(uint32_t, uint32_t); SowFn sow_; typedef uint32_t(__thiscall* DrawNumber)(uint32_t); typedef double(__thiscall* DrawUnit)(uint32_t); DrawNumber number_[3]; DrawUnit unit_;
volatile uint32_t seed_; CRITICAL_SECTION chance_; std::unordered_map<uint32_t, uint32_t> sown_, times_;
void sowOne(uint32_t self, uint32_t from) { uint32_t n = seed_ * 0x9E3779B1u ^ from * 0x85EBCA6Bu ^ times_[from]++ * 0xC2B2AE35u; sown_[self] = 1; sow_(self, n ^ n >> 15); }
// The five places that make their number out of the time since something (returns of their calls)
bool timed(uint32_t from) { for (uint32_t a : {0x008664F3u, 0x0045C51Cu, 0x005433A2u, 0x00545976u, 0x0054E19Bu}) if (a == from) return true; return false; }
// From a clock: what QueryPerformanceCounter says now (up to 20 ms ago), also with its lowest bit set, or the steps since the start of the program
bool clocked(uint32_t n) {
  LARGE_INTEGER hz, now; QueryPerformanceFrequency(&hz); QueryPerformanceCounter(&now); uint32_t ago = now.LowPart - n + 1; return ago <= (uint32_t)(hz.QuadPart / 50) || n == ticks();
}
void __fastcall hookSow(uint32_t self, void*, uint32_t n) {
  uint32_t from = (uint32_t)_ReturnAddress(); if (!seed_) return sow_(self, n);
  EnterCriticalSection(&chance_); if (timed(from) || clocked(n)) sowOne(self, from); else { sown_[self] = 1; sow_(self, n); } LeaveCriticalSection(&chance_);
}
void drawn(uint32_t self, uint32_t from) { if (!seed_) return; EnterCriticalSection(&chance_); if (seed_ && !sown_.count(self)) sowOne(self, from); LeaveCriticalSection(&chance_); }
uint32_t __fastcall hookDraw0(uint32_t self) { drawn(self, (uint32_t)_ReturnAddress()); return number_[0](self); }
uint32_t __fastcall hookDraw1(uint32_t self) { drawn(self, (uint32_t)_ReturnAddress()); return number_[1](self); }
uint32_t __fastcall hookDraw2(uint32_t self) { drawn(self, (uint32_t)_ReturnAddress()); return number_[2](self); }
double __fastcall hookDraw3(uint32_t self) { drawn(self, (uint32_t)_ReturnAddress()); return unit_(self); }

typedef void(__thiscall* StepFn)(uint32_t, uint32_t, uint32_t);
StepFn step_;
void __fastcall hookStep(uint32_t self, void*, uint32_t spec, uint32_t ctl) {
  if (scene_ == 1 && at_ >= 0 && player() == self) { began_ = ticks(); seen_ = kEnd; cue_ = 0; scene_ = 2; }   // a scene begins with a step of the car, so that its orders always fall on the same steps
  LONG i = place();
  if (i < 0 || player() != self) return step_(self, spec, ctl);
  steps_++;
  EnterCriticalSection(&lock_);
  if (i < (LONG)plan_.size()) {
    Drive d = plan_[i];
    *(float*)(self + 0xC0) = d.gas - d.brake; *(float*)(self + 0xC4) = d.gas < d.brake ? d.gas : d.brake; *(float*)(self + 0xC8) = d.gas; *(float*)(self + 0xCC) = d.brake;
    if (d.stick == d.stick) *(float*)(self + 0xDC) = d.stick;  // NaN = leave the game's steering
    *(uint8_t*)(self + 0xD0) = (uint8_t)(d.hand & 7);
    size_t n = whole_.size(); if (!scene_) whole_.resize(n + 0x2800), copy(&whole_[n], self, 0x1400);
    step_(self, spec, ctl); if (!scene_) copy(&whole_[n + 0x1400], self, 0x1400);
    float r[24]; memcpy(r, (void*)self, 0x5C); r[3] = *(float*)(self + 0xDC); r[7] = *(float*)(self + 0xC8); r[11] = *(float*)(self + 0xCC); r[23] = *(float*)(self + 0xBC);
    track_.append((char*)r, sizeof r);   // matrix (in its free fields: steering wheel, throttle, brake), speed, rotation, angle of the wheels
    at_ = i + 1;
  } else { at_ = -1; step_(self, spec, ctl); }
  LeaveCriticalSection(&lock_);
}

// Controls of the player, every frame: 0x8735D0 gets [throttle - brake, steering wheel, the smaller of them, ?, bytes: horn, handbrake, ...] and wakes a standing car.
constexpr uint32_t kInput = 0x008735D0; typedef void(__thiscall* InputFn)(uint32_t, const uint32_t*); InputFn input_;
void __fastcall hookInput(uint32_t self, void*, const uint32_t* c) {
  LONG i = place(); uint32_t mine[6];
  if (i < 0 || !player() || rd(self + 0x1150) != player()) return input_(self, c);
  memcpy(mine, c, sizeof mine); EnterCriticalSection(&lock_);
  if (i < (LONG)plan_.size()) { Drive d = plan_[i]; float* f = (float*)mine; f[0] = d.gas - d.brake; if (d.stick == d.stick) f[1] = d.stick; f[2] = d.gas < d.brake ? d.gas : d.brake; ((uint8_t*)mine)[0x10] = d.hand >> 3 & 1; ((uint8_t*)mine)[0x11] = (uint8_t)(d.hand & 7); }
  LeaveCriticalSection(&lock_); input_(self, mine);
}
// The angle of the wheels comes from 0x8AF860, called at 0x8B1DA3 before the physics step: the steering wheel must be ours there before the game works out the angle.
const auto steering = (void(__thiscall*)(uint32_t))0x008AF860; constexpr uint32_t kSteer = 0x008B1DA3;
void __fastcall hookSteer(uint32_t self) {
  LONG i = place();
  if (i >= 0 && player() == self) { EnterCriticalSection(&lock_); if (i < (LONG)plan_.size() && plan_[i].stick == plan_[i].stick) *(float*)(self + 0xDC) = plan_[i].stick; LeaveCriticalSection(&lock_); }
  steering(self);
}

// ---- 6. Shift: the stick of the player for each step of the input (0x7BA580, 1/120 s), and the camera after each of its own steps (0x5B9BF0), also on the way between two heights ----
struct Stick { float ahead, side, turn; }; std::vector<Stick> fly_; std::string flown_; volatile LONG flyAt_ = -1; typedef void(__thiscall* PlainFn)(uint32_t); PlainFn stick_, aloft_;
uint32_t shift() { return rd(rd(kEngine) + 0x678); }           // the part for player 0
void __fastcall hookStick(uint32_t self) {
  stick_(self); LONG i = flyAt_ < 0 || !scene_ ? flyAt_ : scene_ == 1 ? -1 : (LONG)(ticks() - began_); if (i < 0 || self != shift() + 0xC4) return;
  EnterCriticalSection(&lock_);
  if (i < (LONG)fly_.size()) { Stick s = fly_[i]; memcpy((void*)(self + 0x28), &s, sizeof s); *(uint8_t*)(self + 0x23) = s.side || s.ahead || s.turn; flyAt_ = i + 1; } else flyAt_ = -1;
  LeaveCriticalSection(&lock_);
}
void __fastcall hookAloft(uint32_t self) {
  aloft_(self); LONG i = flyAt_; uint32_t s = shift(); if (i < 0 || rd(s + 0xEDC) != self) return;
  static LARGE_INTEGER hz; LARGE_INTEGER now; if (!hz.QuadPart) QueryPerformanceFrequency(&hz); QueryPerformanceCounter(&now);
  float r[40]; copy(r, self + 0x108, 64); copy(r + 16, self + 0x49C, 12); copy(r + 19, self + 0x4BC, 12); copy(r + 22, self + 0x4D8, 4); copy(r + 23, self + 0x1E0, 4);
  r[24] = (float)(int)rd(s + 0x3B0); r[25] = (float)(int)rd(s + 0x3B4); r[26] = (float)(int)rd(s + 0x3B8); copy(r + 27, s + 0x3BC, 4); copy(r + 28, s + 0x420, 12); r[31] = (float)(int)rd(s + 0x440);
  r[32] = (float)i; r[33] = (float)fmod((double)now.QuadPart / hz.QuadPart, 4096.); copy(r + 34, s + 0xC4 + 0x28, 12); copy(r + 37, s + 0x590, 4); copy(r + 38, s + 0xAF4, 4); copy(r + 39, self + 0x4A0, 4);
  EnterCriticalSection(&lock_); if (flown_.size() < 120 * 120 * sizeof r) flown_.append((char*)r, sizeof r); LeaveCriticalSection(&lock_);
}

// ---- 7. The cameras of the car: function 7 of each kind of camera is its step. A stick for looking around is put in where the cameras ask for their controls (0x861BE0; 0 to the side, 1 ahead, 0x8A look back) ----
constexpr uint32_t kViews[5] = {0x00DE51E0, 0x00DE5290, 0x00DE59E8, 0x00DE52F8, 0x00DE53A8}; constexpr uint32_t kViewSteps[5] = {0x005B0A90, 0x005B0A90, 0x005CD7F0, 0x005B4AF0, 0x005B8D30}; constexpr float kViewNames[5] = {0, 0, 1, 2, 3};   // behind the car, the same, bonnet, bumper, driver's eyes: the numbers of our engine
struct Gaze { float side, ahead, back; }; std::vector<Gaze> gaze_; std::string gazed_; volatile LONG gazeAt_ = -1; Gaze gazeNow_; float gazeKind_; bool viewed_;
struct Fake { void** table; float value; } fakes_[4]; float __fastcall fakeValue(Fake* f) { return f->value; } void* fakeTable_[2] = {(void*)fakeValue, (void*)fakeValue};
typedef void*(__thiscall* ControlFn)(uint32_t, void*, uint32_t); ControlFn control_;
void* __fastcall hookControl(uint32_t self, void*, void** out, uint32_t id) {
  uint32_t from = (uint32_t)_ReturnAddress(); int k = id == 0 ? 0 : id == 1 ? 1 : id == 0x8A ? 2 : id == 0x84 ? 3 : -1; // 0x84: the mouse, which stays still during a test
  if (gazeAt_ < 0 || k < 0 || from < 0x005B0000 || from >= 0x005CF000) return control_(self, out, id);
  fakes_[k] = {fakeTable_, k == 3 ? 0.f : (&gazeNow_.side)[k]}; *out = &fakes_[k]; return out;
}
void __fastcall hookView(uint32_t self) {
  uint32_t table = rd(self); int k = 0; while (k < 4 && kViews[k] != table) k++;
  LONG i = gazeAt_; bool mine = i >= 0 && kViewNames[k] == gazeKind_;
  if (mine) { EnterCriticalSection(&lock_); if (i < (LONG)gaze_.size()) gazeNow_ = gaze_[i]; else { gazeAt_ = -1; mine = false; } LeaveCriticalSection(&lock_); }
  ((PlainFn)kViewSteps[k])(self); uint32_t car = rd(self + 0x438), body = player(); if (!mine || !car || !body) return;
  static LARGE_INTEGER hz; LARGE_INTEGER now; if (!hz.QuadPart) QueryPerformanceFrequency(&hz); QueryPerformanceCounter(&now);
  float r[80] = {}, v[4]; copy(r, self + 0x108, 64); copy(r + 16, self + 0x1E0, 4); r[17] = kViewNames[k];
  copy(r + 18, ((uint32_t(__thiscall*)(uint32_t))0x008D5100)(car), 64); copy(r + 34, ((uint32_t(__thiscall*)(uint32_t))0x008D4470)(car), 12);
  ((void(__thiscall*)(uint32_t, float*))0x008D4740)(car, v); memcpy(r + 37, v, 12); uint32_t down = rd(body + 0xDB0); r[40] = (float)(int)down;
  if (down > 2) { ((void(__thiscall*)(uint32_t, float*))0x008ADCD0)(body, v); memcpy(r + 41, v, 12); }
  ((void(__thiscall*)(uint32_t, float*))0x008ABC30)(body, v); memcpy(r + 44, v, 12); copy(r + 47, body + 0xD44, 12);
  r[50] = (float)i; r[51] = (float)fmod((double)now.QuadPart / hz.QuadPart, 4096.); memcpy(r + 52, &gazeNow_, 12); copy(r + 55, body + 0xAC, 4);
  // from 56 on what the camera remembers. Behind the car and driver's eyes: how far a shock moved it, how fast that goes, then single numbers
  auto keep = [&](int at, std::initializer_list<uint32_t> fields) { for (uint32_t f : fields) copy(r + at++, self + f, 4); };
  if (k < 2) keep(56, {0x4F0, 0x4F4, 0x4F8, 0x514, 0x518, 0x51C, 0x5DC, 0x5D0, 0x5F4, 0x62C, 0x53C, 0x56C, 0x55C, 0x600, 0x5E8, 0x614, 0x57C, 0x510, 0x534, 0x5E4, 0x5D8, 0x55C});
  if (k == 2) keep(56, {0x558, 0x55C, 0x560, 0x57C, 0x580, 0x584, 0x540, 0x54C, 0x518, 0x528, 0x530});
  if (k == 2 || k == 3) {                                                // when they read the stick again; how far the front is pushed in (its middle)
    r[78] = (float)*(uint8_t*)(self + (k == 2 ? 0x5A0 : 0x521)); if (uint32_t dent = rd(car + 0x558)) r[79] = (*(float*)(dent + 0x18) + *(float*)(dent + 0x1C)) / 2;
  }
  if (k == 3) keep(56, {0x508, 0x51C, 0x4FC, 0x510, 0x47C, 0x480, 0x484});
  if (k == 4) keep(56, {0x480, 0x484, 0x488, 0x4A4, 0x4A8, 0x4AC, 0x468, 0x4FC, 0x500, 0x43C, 0x440, 0x4C8, 0x474, 0x4A0, 0x4C4, 0x504, 0x470, 0x46C, 0x448, 0x44C, 0x450, 0x188, 0x18C, 0x190});
  EnterCriticalSection(&lock_); if (gazed_.size() < 120 * 120 * sizeof r) gazed_.append((char*)r, sizeof r); gazeAt_ = i + 1; LeaveCriticalSection(&lock_);
}
bool views(bool on) {                                                // their steps in the tables of the classes
  if (on == viewed_) return true;
  for (int k = 0; k < 5; k++) if (rd(kViews[k] + 0x1C) != (on ? kViewSteps[k] : (uint32_t)hookView)) return false;
  for (int k = 0; k < 5; k++) { auto at = (uint32_t*)(kViews[k] + 0x1C); DWORD p; if (!VirtualProtect(at, 4, PAGE_READWRITE, &p)) return false; *at = on ? (uint32_t)hookView : kViewSteps[k]; VirtualProtect(at, 4, p, &p); }
  viewed_ = on; return true;
}

// ---- Menu: "the connection to the Ubisoft server was lost" (ID:249127) stops the game until Continue is pressed. We answer for the player, other messages stay. ----
// Layout of the message page: dsf-enhanced (MIT), AutoAcknowledgeUbisoftServerLostPrompt.
constexpr uint32_t kMessage = 0x0072AD80;
typedef uint32_t(__thiscall* MessageFn)(uint32_t, uint32_t);
MessageFn message_; LONG closed_;
uint32_t __fastcall hookMessage(uint32_t self, void*, uint32_t input) {
  wchar_t id[10]; copy(id, self + 0x218, sizeof id);
  if (memcmp(id, L"ID:249127", sizeof id)) return message_(self, input);
  auto answer = (void(__cdecl*)(uint32_t, uint32_t, int, uint32_t))rd(self + 0x10); if (!answer) return message_(self, input);
  closed_++; answer(rd(self + 4), self + 8, 1, self); return 3;
}

// ---- 8. The beginning ----
constexpr uint32_t kFilm = 0x00799890, kLegal = 0x00799B70; typedef uint32_t(__thiscall* FilmFn)(uint32_t); FilmFn film0_; PlainFn legal_; LONG cut_;
// State 3 is the game's own answer to a missing file: no film. Only before it has been opened
uint32_t __fastcall hookFilm(uint32_t self) { if (!rd(self + 0x98)) { *(uint32_t*)(self + 0x98) = 3; cut_ |= 1; } return film0_(self); }
// The legal screen waits 5 s in state 4, and what it starts afterwards throws away references that still wait for their files (0x188A6B8): found by driversf-forza (MIT), in-game-tests.md. So the wait ends early only after nothing has waited for half a second
void __fastcall hookLegal(uint32_t self) {
  static DWORD calm; if (rd(self + 0xA4) != 4 || rd(0x0188A6B8)) calm = 0; else if (!calm) calm = GetTickCount() | 1;
  if (calm && GetTickCount() - calm > 500) { *(uint32_t*)(self + 0xB8) = 0; *(uint32_t*)(self + 0xBC) = 0; cut_ |= 2; }
  legal_(self);
}

// ---- Which functions run: INT3 in place of the first byte of each. Its first call puts the byte back, so every function stops the game once, for microseconds ----
constexpr uint32_t kCode = 0x00401000, kCodeSize = 0x9C7200;          // .text
std::vector<uint8_t> first_, waits_;                                 // the byte that belongs there; 1 waits for the first call, 2 was called or given back
uint32_t called_[1 << 20]; volatile LONG ncalled_; LONG told_;       // in the order of the calls; how many the last answer has already told
LONG CALLBACK firstCall(EXCEPTION_POINTERS* e) {
  uint32_t a = (uint32_t)e->ExceptionRecord->ExceptionAddress - kCode;
  if (e->ExceptionRecord->ExceptionCode != EXCEPTION_BREAKPOINT || a >= kCodeSize || !waits_[a]) return EXCEPTION_CONTINUE_SEARCH;
  if (_InterlockedExchange8((char*)&waits_[a], 2) == 1) {            // another thread may stand at the same byte: it only tries again
    *(volatile uint8_t*)(kCode + a) = first_[a]; LONG n = InterlockedIncrement(&ncalled_); if (n <= (LONG)std::size(called_)) called_[n - 1] = kCode + a;
  }
  e->ContextRecord->Eip = kCode + a; return EXCEPTION_CONTINUE_EXECUTION;
}
void uncover() { for (uint32_t a = 0; a < waits_.size(); a++) if (waits_[a] == 1 && _InterlockedExchange8((char*)&waits_[a], 2) == 1) *(volatile uint8_t*)(kCode + a) = first_[a]; }
int cover(const uint32_t* at, size_t n) {                            // how many wait now; the handler and the right to write stay, because a thread may still be on its way
  if (DWORD p; waits_.empty()) {
    if (!VirtualProtect((void*)kCode, kCodeSize, PAGE_EXECUTE_READWRITE, &p)) return -1;
    first_.resize(kCodeSize); waits_.resize(kCodeSize); AddVectoredExceptionHandler(1, firstCall);
  }
  int armed = 0;
  for (size_t i = 0; i < n; i++) {
    uint32_t a = at[i] - kCode; if (a >= kCodeSize) continue;
    auto b = (volatile uint8_t*)at[i]; if (*b == 0xCC) continue;
    first_[a] = *b; waits_[a] = 1; MemoryBarrier(); *b = 0xCC; armed++;
  }
  return armed;
}

// ---- Writing a jump: threads stopped, none of them stands in the changed bytes. Every change is remembered, undo() gives the game its code back. ----
struct Patch { uint32_t at; uint8_t was[5]; }; std::vector<Patch> patches_;
bool write(uint32_t at, const uint8_t* b) {
  uncover();
  DWORD p; if (!VirtualProtect((void*)at, 5, PAGE_EXECUTE_READWRITE, &p)) return false;
  static HANDLE th[1024]; bool done = false;
  for (int k = 0; k < 200 && !done; k++) {
    int n = 0; HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0); THREADENTRY32 e{sizeof e};
    for (BOOL ok = Thread32First(s, &e); ok && n < 1024; ok = Thread32Next(s, &e))
      if (e.th32OwnerProcessID == GetCurrentProcessId() && e.th32ThreadID != GetCurrentThreadId())
        if (HANDLE h = OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT, FALSE, e.th32ThreadID)) th[n++] = h;
    CloseHandle(s);
    bool safe = true;
    for (int i = 0; i < n; i++) {
      if (SuspendThread(th[i]) == (DWORD)-1) { CloseHandle(th[i]); th[i--] = th[--n]; continue; }
      CONTEXT c{}; c.ContextFlags = CONTEXT_CONTROL;
      if (GetThreadContext(th[i], &c) && c.Eip > at && c.Eip < at + 5) safe = false;
    }
    if (safe) { memcpy((void*)at, b, 5); done = true; }
    for (int i = 0; i < n; i++) { ResumeThread(th[i]); CloseHandle(th[i]); }
    if (!done) Sleep(3);
  }
  VirtualProtect((void*)at, 5, p, &p); FlushInstructionCache(GetCurrentProcess(), (void*)at, 5);
  return done;
}
// steal: how many bytes the whole instructions at the start of the function take (at least 5)
bool jump(uint32_t at, void* to, void** old, uint8_t kind = 0xE9, int steal = 5) {
  uint8_t j[5] = {kind}; *(int32_t*)(j + 1) = (int32_t)((uint32_t)to - (at + 5)); Patch was{at}; memcpy(was.was, (void*)at, 5);
  if (old) {
    if (*(uint8_t*)at == 0xE9) *old = (void*)(at + 5 + *(int32_t*)(at + 1));       // somebody is already here (the logger): it is called further on
    else {
      auto t = (uint8_t*)VirtualAlloc(0, 32, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE); if (!t) return false;
      memcpy(t, (void*)at, steal); t[steal] = 0xE9; *(int32_t*)(t + steal + 1) = (int32_t)(at + steal - (uint32_t)(t + steal + 5)); *old = t;
    }
  }
  if (!write(at, j)) return false;
  patches_.push_back(was); return true;
}
void undo() { while (!patches_.empty()) { write(patches_.back().at, patches_.back().was); patches_.pop_back(); } }

// ---- The pipe ----
bool all(HANDLE h, void* b, DWORD n, bool write) {
  for (DWORD d = 0, k; d < n; d += k) if (!(write ? WriteFile(h, (char*)b + d, n - d, &k, 0) : ReadFile(h, (char*)b + d, n - d, &k, 0)) || !k) return false;
  return true;
}
bool serve(uint32_t kind, std::string& in, std::string& out) {
  if (kind == 0) {
    char b[300]; snprintf(b, sizeof b, "lua %ld frames %ld steps %ld state %08x device %08x drive %ld threads %lu %lu server %ld cut %ld loops %ld ticks %u scene %ld chance %u", luaCalls_, frames_, steps_, (uint32_t)gameL, (uint32_t)gameDevice, at_, luaThread_, picThread_, closed_, cut_, loops_, ticks(), scene_, (uint32_t)sown_.size());
    out = b; return true;
  }
  if (kind == 1) { bool ok = luaJob_.run(in, 8000, "the game does not run Lua now (menu, loading or a minimised window)"); out = luaJob_.out; return ok; }
  if (kind == 2) { bool ok = picJob_.run(in, 8000, "the game does not draw (minimised window?)"); out = picJob_.out; return ok; }
  if (kind == 3) {                                                   // plan of a drive: an array of Drive
    static bool hooked; const uint8_t want[5] = {0x83, 0xEC, 0x38, 0x53, 0x55}; uint8_t have = *(uint8_t*)kStep;
    if (!hooked) { if (have != 0xE9 && memcmp((void*)kStep, want, 5)) { out = "other bytes in the physics step"; return false; } hooked = *(uint8_t*)kSteer == 0xE8 && kSteer + 5 + *(int32_t*)(kSteer + 1) == (uint32_t)steering && jump(kSteer, (void*)hookSteer, 0, 0xE8) && !memcmp((void*)kInput, "\x81\xEC\x00\x01\x00\x00", 6) && jump(kInput, (void*)hookInput, (void**)&input_, 0xE9, 6) && jump(kStep, (void*)hookStep, (void**)&step_); }
    if (!hooked || in.size() % sizeof(Drive)) { out = "cannot take over the physics step, or a bad plan"; return false; }
    EnterCriticalSection(&lock_); plan_.assign((Drive*)in.data(), (Drive*)(in.data() + in.size())); track_.clear(); whole_.clear(); at_ = plan_.empty() ? -1 : 0; LeaveCriticalSection(&lock_);
    return true;
  }
  if (kind == 4) { EnterCriticalSection(&lock_); out = track_; LeaveCriticalSection(&lock_); return true; }   // track: 24 floats for each step
  if (kind == 8) { EnterCriticalSection(&lock_); out = whole_; LeaveCriticalSection(&lock_); return true; }   // the same, but the whole body before the step and after it: 0x2800 bytes for each step
  if (kind == 5) {                                                   // menu: which page; "play" = the same as choosing the story on the page Main Menu
    uint32_t e = rd(kEngine), menu = rd(0x01245B58 + 0x28), i = rd(menu + 8), k = rd(i + 0x250), stage = rd(rd(e + 0x37C) + 0x54); char page[64] = {};
    copy(page, rd(rd(i + (k == 1 || k == 4 ? 0x1BC : 0x1B8))), 63); out = "stage " + std::to_string(stage) + " page " + (menu ? page : "-");
    if (in != "play") return true;
    uint32_t flag = rd(menu + 0x3C); if (stage != 1 || strcmp(page, "Main Menu") || !flag) return false;
    *(uint32_t*)flag = 1; return true;
  }
  if (kind == 6) {                                                   // body of the player's car: 24 floats as in the track of a drive
    float r[24]; uint32_t p = player(); if (!p || !copy(r, p, 0x5C) || !copy(r + 23, p + 0xBC, 4)) { out = "the player is not in a car now"; return false; }
    out.assign((char*)r, sizeof r); return true;
  }
  if (kind == 9) {                                                   // the console picture in the next photos (Film), empty = the end
    if (phase_ || (!in.empty() && in.size() < sizeof(Film) + kLut + kGrain + 8)) { out = "bad shader of the picture, or a photo is being taken"; return false; }
    film_ = in; return true;
  }
  if (kind == 10) {                                                  // which functions run: addresses = wait for their first calls, empty = those called since the last question, "end" = no more waiting
    if (in == "end") { uncover(); return true; }
    if (in.empty()) {
      if (waits_.empty()) { out = "nothing waits"; return false; }
      LONG n = ncalled_; if (n > (LONG)std::size(called_)) n = (LONG)std::size(called_);
      for (; told_ < n; told_++) { while (!called_[told_]) Sleep(0); out.append((char*)&called_[told_], 4); }
      return true;
    }
    int n = in.size() % 4 ? -1 : cover((uint32_t*)in.data(), in.size() / 4); out = n < 0 ? "bad addresses, or the code cannot be written to" : std::to_string(n); return n >= 0;
  }
  if (kind == 11) {                                                  // plan of a flight in Shift: an array of Stick, empty = the end
    static bool hooked; if (!hooked) hooked = !memcmp((void*)0x007BA580, "\x83\xEC\x10\x53\x56", 5) && !memcmp((void*)0x005B9BF0, "\x81\xEC\xB8\x00\x00\x00", 6) && jump(0x007BA580, (void*)hookStick, (void**)&stick_) && jump(0x005B9BF0, (void*)hookAloft, (void**)&aloft_, 0xE9, 6);
    if (!hooked || in.size() % sizeof(Stick)) { out = "cannot take over the stick of Shift, or a bad plan"; return false; }
    EnterCriticalSection(&lock_); fly_.assign((Stick*)in.data(), (Stick*)(in.data() + in.size())); if (!in.empty()) flown_.clear(); flyAt_ = fly_.empty() ? -1 : 0; LeaveCriticalSection(&lock_); return true;
  }
  if (kind == 12) { EnterCriticalSection(&lock_); out = flown_; LeaveCriticalSection(&lock_); return true; }   // 40 floats for each step of the camera
  if (kind == 13) {                                                  // the cameras of the car: which one (0-3), then an array of Gaze; empty = the end
    static bool hooked; if (!hooked) hooked = !memcmp((void*)0x00861BE0, "\x83\xEC\x08\x56\x57", 5) && jump(0x00861BE0, (void*)hookControl, (void**)&control_);
    if (!hooked || !views(true) || (!in.empty() && in.size() % sizeof(Gaze) != 4)) { out = "cannot take over the cameras of the car, or a bad plan"; return false; }
    EnterCriticalSection(&lock_); gazeAt_ = -1; gaze_.clear(); if (!in.empty()) { memcpy(&gazeKind_, in.data(), 4); gaze_.assign((Gaze*)(in.data() + 4), (Gaze*)(in.data() + in.size())); gazed_.clear(); gazeAt_ = 0; } LeaveCriticalSection(&lock_); return true;
  }
  if (kind == 14) { EnterCriticalSection(&lock_); out = gazed_; LeaveCriticalSection(&lock_); return true; }   // 80 floats for each step
  if (kind == 15) {                                                  // the clock and chance: float seconds of the game for one picture (0 = real time), float how many times as fast as real time (0 = as fast as it can), u32 seed (0 = the game's own chance)
    struct { float piece, rate; uint32_t seed; } q; if (in.size() != sizeof q) { out = "bad message"; return false; } memcpy(&q, in.data(), sizeof q);
    if (!(q.piece >= 0 && q.piece <= .1f && q.rate >= 0)) { out = "a piece of at most 0.1 s, and a pace of 0 or more"; return false; }
    static bool clock, chance; if (q.piece > 0 && !clock) clock = !memcmp((void*)kBeat, "\x83\xEC\x10\xF6\x05\x54\xA7\xFE\x00\x01", 10) && jump(kBeat, (void*)hookBeat, (void**)&beat_, 0xE9, 10);
    static bool online; if (clock && !online) online = !memcmp((void*)kOnline, "\x83\x3D\x4C\xE6\x18\x01\x02", 7) && jump(kOnline, (void*)hookOnline, (void**)&online_, 0xE9, 7);
    if (q.seed && !chance) {
      static const void* mine[3] = {(void*)hookDraw0, (void*)hookDraw1, (void*)hookDraw2}; bool good = !memcmp((void*)kSow, "\x8B\x44\x24\x04\x53", 5) && !memcmp((void*)kDraws[3], "\x51\x8B\x01\x48\x33\xD2", 6); for (int i = 0; i < 3; i++) good = good && !memcmp((void*)kDraws[i], "\x8B\x01\x48\x33\xD2", 5);
      chance = good && jump(kSow, (void*)hookSow, (void**)&sow_) && jump(kDraws[3], (void*)hookDraw3, (void**)&unit_, 0xE9, 6); for (int i = 0; i < 3; i++) chance = chance && jump(kDraws[i], (void*)mine[i], (void**)&number_[i]);
    }
    if ((q.piece > 0 && !clock) || (q.seed && !chance)) { out = "other bytes in the clock or in the random numbers of the game"; return false; }
    EnterCriticalSection(&chance_); sown_.clear(); times_.clear(); seed_ = q.seed; LeaveCriticalSection(&chance_); rate_ = q.rate; piece_ = q.piece; return true;
  }
  if (kind == 16) {                                                  // a scene: u32 how often it is looked at (steps), then u32 step, u32 length, Lua; step 0xFFFFFFFF = the Lua that tells the values. It begins with the next plan of driving. Empty = the end
    static bool hooked; if (!hooked && !in.empty()) hooked = !memcmp((void*)kSound, "\x83\xEC\x10\x53\x57", 5) && jump(kSound, (void*)hookSound, (void**)&sound_);
    if (!in.empty() && !hooked) { out = "other bytes where the game starts its sounds"; return false; }
    std::vector<Cue> all; std::string look; uint32_t every = 0; size_t at = 4; if (in.size() >= 4) memcpy(&every, in.data(), 4);
    while (at < in.size()) { uint32_t h[2]; if (in.size() - at < 8) { out = "a bad scene"; return false; } memcpy(h, &in[at], 8); at += 8; if (h[1] > in.size() - at) { out = "a bad scene"; return false; } if (h[0] == kEnd) look = in.substr(at, h[1]); else all.push_back({h[0], in.substr(at, h[1])}); at += h[1]; }
    scene_ = 0; at_ = -1; Sleep(60);        // the thread of Lua has left the old scene by then
    if (in.empty()) return true;
    EnterCriticalSection(&lock_); record_.clear(); LeaveCriticalSection(&lock_); cues_ = std::move(all); watch_lua_ = look; every_ = every ? every : 4; scene_ = 1; return true;
  }
  if (kind == 17) { uint32_t from = 0; if (in.size() == 4) memcpy(&from, in.data(), 4); EnterCriticalSection(&lock_); if (from < record_.size()) out = record_.substr(from); LeaveCriticalSection(&lock_); return true; }   // the record from this byte on: lines "step what ..."
  if (kind == 18) {                                                  // the lines of the scripts: "start"; "end"; empty = those that ran for the first time since the last question, each as "line, first line of the function, sum of the file name, file"; pairs of u32 sum, line = these are told again when they run
    if (in == "start") { EnterCriticalSection(&lineLock_); ran_.clear(); lines_.clear(); LeaveCriticalSection(&lineLock_); forget_ = 1; lining_ = 1; return true; }
    if (in == "end") { lining_ = 0; return true; }
    if (!lining_) { out = "nothing waits"; return false; }
    EnterCriticalSection(&lineLock_);
    if (in.empty()) out.swap(lines_); else { for (size_t i = 0; i + 8 <= in.size(); i += 8) ran_.erase(*(Line*)&in[i]); forget_ = 1; }
    LeaveCriticalSection(&lineLock_); return true;
  }
  if (kind == 7) {                                                   // a new version of the bridge waits: give the game its code back and close the pipe. This library stays in memory, because a thread of the game may be in it right now
    at_ = flyAt_ = gazeAt_ = -1; scene_ = 0; lining_ = 0; piece_ = 0; seed_ = 0; views(false); gone_ = true; WaitForSingleObject(watch_, 2000); undo();
    if (IDirect3DDevice9* d = gameDevice) { listen(d, false); unslot(*(void***)d, 17, (void*)hookPresent, (void*)present_); }
    return true;
  }
  out = "unknown kind"; return false;
}
DWORD WINAPI watch(void*) {                                          // Present: wait for the device and watch whether the game has changed it
  while (!gone_) { if (IDirect3DDevice9* d = gameDevice) slot(*(void***)d, 17, (void*)hookPresent, (void**)&present_); Sleep(100); }
  return 0;
}
DWORD WINAPI run(void*) {
  for (uint32_t c : kCalls) if (*(uint8_t*)c != 0xE8 || c + 5 + *(int32_t*)(c + 1) != (uint32_t)luaPcall) { MessageBeep(MB_ICONERROR); return 1; }
  for (uint32_t c : kCalls) jump(c, (void*)hookPcall, 0, 0xE8);
  const uint8_t page[5] = {0x51, 0x53, 0x56, 0x8B, 0xF1};
  if (!memcmp((void*)kMessage, page, 5)) jump(kMessage, (void*)hookMessage, (void**)&message_);   // taken by the mod = the mod does it
  if (!memcmp((void*)kFilm, "\x53\x56\x8B\xF1\x8B\x86\x98", 7)) jump(kFilm, (void*)hookFilm, (void**)&film0_, 0xE9, 10);
  if (!memcmp((void*)kLegal, "\x83\xEC\x1C\x56\x8B\xF1", 6)) jump(kLegal, (void*)hookLegal, (void**)&legal_, 0xE9, 6);
  watch_ = CreateThread(0, 0, watch, 0, 0, 0);
  wchar_t host[MAX_PATH] = {}; GetModuleFileNameW(0, host, MAX_PATH); const wchar_t* pipe = wcsstr(host, L"\\obj\\test\\") ? L"\\\\.\\pipe\\dsf-bridge-test" : L"\\\\.\\pipe\\dsf-bridge";   // the test must not disturb the game
  while (!gone_) {
    HANDLE h = CreateNamedPipeW(pipe, PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 16, 1 << 16, 0, 0);
    if (h == INVALID_HANDLE_VALUE) { Sleep(500); continue; }
    if (ConnectNamedPipe(h, 0) || GetLastError() == ERROR_PIPE_CONNECTED) {
      uint32_t m[2];
      while (all(h, m, 8, false) && m[1] < (16u << 20)) {
        std::string in(m[1], 0), out; if (m[1] && !all(h, in.data(), m[1], false)) break;
        m[0] = serve(m[0], in, out) ? 0 : 1; m[1] = (uint32_t)out.size();
        if (!all(h, m, 8, true) || (m[1] && !all(h, out.data(), m[1], true))) break;
      }
      FlushFileBuffers(h);
    }
    DisconnectNamedPipe(h); CloseHandle(h);
  }
  return 0;
}
BOOL WINAPI DllMain(HMODULE m, DWORD why, void*) {
  if (why == DLL_PROCESS_ATTACH) {
    DisableThreadLibraryCalls(m); InitializeCriticalSection(&lock_); InitializeCriticalSection(&chance_); InitializeCriticalSection(&lineLock_);
    if (HANDLE h = CreateThread(0, 0, run, 0, 0, 0)) CloseHandle(h);
  }
  return TRUE;
}
