// dsf_most.dll: most do dzialajacego Driver.exe 1.04 (PC). Doczepia go podepnij.exe, takze nowa wersje w miejsce starej bez restartu gry; w folderze gry nic nie zapisuje.
// Cztery rzeczy, wszystko przez potok \\.\pipe\dsf-most (tylko ten komputer):
//   1. Lua: tekst wykonany w Lua gry, w watku gry, miedzy jej wlasnymi wywolaniami.
//   2. Obraz: lista przebiegow rysowania klatki i zapis dowolnego z nich albo gotowej klatki do pliku.
//   3. Jazda: podstawienie gazu, hamulca i skretu auta gracza przed krokiem fizyki (na zyczenie).
//   4. Menu: wejscie prosto do gry i potwierdzenie komunikatu o serwerze Ubisoftu.
// Wiadomosc: u32 rodzaj, u32 dlugosc, tresc. Odpowiedz: u32 stan (0 = dobrze), u32 dlugosc, tresc.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <tlhelp32.h>
#include <d3d9.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <string>
#include <vector>

struct lua_State;
constexpr uint32_t kCalls[2] = {0x005E4771, 0x005E48E5};    // dwa miejsca, w ktorych silnik gry wola lua_pcall
constexpr uint32_t kStep = 0x008C0DF0, kEngine = 0x00FE7228;
lua_State*& gameL = *(lua_State**)0x0122B498;
IDirect3DDevice9*& gameDevice = *(IDirect3DDevice9**)0x019B0CD4;
const auto luaPcall = (int(__cdecl*)(lua_State*, int, int, int))0x005F1CA0;
const auto luaLoad = (int(__cdecl*)(lua_State*, const char*, size_t, const char*))0x00607A50;
const auto luaStr = (const char*(__cdecl*)(lua_State*, int, size_t*))0x005F2D20;
const auto luaTop = (void(__cdecl*)(lua_State*, int))0x005E9310;

volatile bool gone_; HANDLE watch_;
LONG luaCalls_, frames_, steps_; DWORD luaThread_, picThread_;

// ---- Zlecenie: watek potoku wklada, watek gry wykonuje ----
struct Job {
  volatile LONG state = 0;      // 0 wolne, 1 czeka, 2 w trakcie, 3 gotowe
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
  auto cells = (uint8_t**)((uint8_t*)L + 8);                 // top, base; wartosc w stosie ma 8 bajtow
  int top = (int)(cells[0] - cells[1]) / 8;
  int bad = luaLoad(L, luaJob_.in.data(), luaJob_.in.size(), "=most");
  if (!bad) bad = luaPcall(L, 0, 1, 0);
  size_t n = 0; const char* s = luaStr(L, -1, &n);
  std::string r = s ? std::string(s, n) : "nil";
  luaTop(L, top);
  luaJob_.finish(!bad, r);
}
int __cdecl hookPcall(lua_State* L, int args, int results, int handler) {
  static int depth; static DWORD thread;
  bool mine = L == gameL && (!depth || thread == GetCurrentThreadId());
  if (mine) { thread = GetCurrentThreadId(); depth++; }
  int bad = luaPcall(L, args, results, handler);
  if (mine && !--depth) { luaCalls_++; luaThread_ = thread; if (luaJob_.take()) serveLua(L); }
  return bad;
}

// ---- 2. Obraz ----
// Obraz z konsoli na czas zdjecia: oba programy (pikseli i wierzcholkow) z moda "PostProcess Enable" w miejsce ostatniego kroku obrazu (tylko karta graficzna, pliki gry bez zmian).
// Zlecenie: Film, tabela barw 16^3 BGRA, ziarno 128 x 128 DXT1, program pikseli, program wierzcholkow. was, wasV: sumy FNV-1a programow gry. Wzory stalych: 0x5DC580 i wstepna czesc programu wierzcholkow z moda.
struct Film { uint32_t was, wasV; float grain, from, frame, border, at[2]; uint32_t pixel; }; IDirect3DVertexShader9* filmVs_; std::string film_; IDirect3DPixelShader9* filmPs_; IDirect3DVolumeTexture9* filmLut_; IDirect3DTexture9* filmGrain_; int filmed_;
constexpr size_t kLut = 16384, kGrain = 8192;
void filmEnd() { if (filmPs_) filmPs_->Release(); if (filmVs_) filmVs_->Release(); if (filmLut_) filmLut_->Release(); if (filmGrain_) filmGrain_->Release(); filmPs_ = 0; filmVs_ = 0; filmLut_ = 0; filmGrain_ = 0; }
struct Pass { IDirect3DSurface9* rt; D3DSURFACE_DESC d; uint32_t draws, prims, depth; };
std::vector<Pass> now_, last_;
std::vector<int> want_;
std::wstring prefix_; std::string report_;
int phase_;                    // 0 nic, 1 spis przebiegow, 2 zapis
bool dirty_;                   // zmieniono cel rysowania: nastepne rysowanie otwiera nowy przebieg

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

// Plik: "DSFO", szerokosc, wysokosc, format D3D, bajty na piksel, potem wiersze bez odstepow.
void save(IDirect3DDevice9* dev, IDirect3DSurface9* rt, const wchar_t* name) {
  D3DSURFACE_DESC d; rt->GetDesc(&d); int bpp = pixelSize(d.Format);
  std::wstring path = prefix_ + name; IDirect3DSurface9 *plain = 0, *mem = 0; D3DLOCKED_RECT r; HRESULT h = E_FAIL;
  const char* where = "format";
  if (bpp) {
    where = "CreateRenderTarget"; h = dev->CreateRenderTarget(d.Width, d.Height, d.Format, D3DMULTISAMPLE_NONE, 0, FALSE, &plain, 0);
    if (SUCCEEDED(h)) { where = "StretchRect"; h = dev->StretchRect(rt, 0, plain, 0, D3DTEXF_NONE); }
    if (SUCCEEDED(h)) { where = "pamiec"; h = dev->CreateOffscreenPlainSurface(d.Width, d.Height, d.Format, D3DPOOL_SYSTEMMEM, &mem, 0); }
    if (SUCCEEDED(h)) { where = "GetRenderTargetData"; h = dev->GetRenderTargetData(plain, mem); }
    if (SUCCEEDED(h)) { where = "LockRect"; h = mem->LockRect(&r, 0, D3DLOCK_READONLY); }
    if (SUCCEEDED(h)) {
      where = "plik"; h = E_FAIL;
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
  if (SUCCEEDED(h)) say("plik %ls %u %u %d\n", name, d.Width, d.Height, d.Format);
  else say("blad %ls %s %08lx format %d\n", name, where, h, d.Format);
}

typedef HRESULT(WINAPI* PresentFn)(IDirect3DDevice9*, const RECT*, const RECT*, HWND, const RGNDATA*);
typedef HRESULT(WINAPI* TargetFn)(IDirect3DDevice9*, DWORD, IDirect3DSurface9*);
typedef HRESULT(WINAPI* DrawFn)(IDirect3DDevice9*, D3DPRIMITIVETYPE, UINT, UINT);
typedef HRESULT(WINAPI* DrawIFn)(IDirect3DDevice9*, D3DPRIMITIVETYPE, INT, UINT, UINT, UINT, UINT);
typedef HRESULT(WINAPI* DrawUFn)(IDirect3DDevice9*, D3DPRIMITIVETYPE, UINT, const void*, UINT);
PresentFn present_; TargetFn target_; DrawFn draw_; DrawIFn drawI_; DrawUFn drawU_;

// Stan jednego rysowania (na zyczenie, -2 w zleceniu): programy karty, ich stale, tekstury i czy sa czytane jako sRGB. Uklad czyta widoki.py.
struct Draw { uint32_t ps, vs, prims, srgbWrite; float p[64][4], v[64][4]; struct { uint32_t size, format, srgb, filter; float bias; } t[8]; }; // filter: powiekszanie, pomniejszanie, mniejsze wersje (po bajcie, jak w Direct3D 9)
std::vector<Draw> draws_; bool states_; struct Known { void* at; uint32_t hash; }; std::vector<Known> known_;
template <class T> uint32_t program(T* s) {                   // FNV-1a bajtow programu, jak w gpch.py
  if (!s) return 0;
  for (Known& k : known_) if (k.at == s) return k.hash;
  UINT n = 0; s->GetFunction(0, &n); std::string b(n, 0); s->GetFunction(b.data(), &n); uint32_t h = 2166136261u;
  for (unsigned char c : b) h = (h ^ c) * 16777619u;
  known_.push_back({s, h}); return h;
}
// Ktore rysowanie zmienia jeden piksel: jego kolor czytany przed kazdym rysowaniem i na koncu przebiegu.
bool watch1_; POINT spot_; IDirect3DSurface9 *dot_, *dotMem_; uint8_t was_[16];
void dotEnd() { if (dot_) dot_->Release(); if (dotMem_) dotMem_->Release(); dot_ = dotMem_ = 0; }
void look(IDirect3DDevice9* dev, const Pass& p, int draw) {
  int n = pixelSize(p.d.Format); if (!n || spot_.x >= (LONG)p.d.Width || spot_.y >= (LONG)p.d.Height) return;
  if (!dot_ && (FAILED(dev->CreateRenderTarget(1, 1, p.d.Format, D3DMULTISAMPLE_NONE, 0, FALSE, &dot_, 0)) || FAILED(dev->CreateOffscreenPlainSurface(1, 1, p.d.Format, D3DPOOL_SYSTEMMEM, &dotMem_, 0)))) { dotEnd(); return; }
  RECT a{spot_.x, spot_.y, spot_.x + 1, spot_.y + 1}, b{0, 0, 1, 1}; D3DLOCKED_RECT r;
  if (FAILED(dev->StretchRect(p.rt, &a, dot_, &b, D3DTEXF_NONE)) || FAILED(dev->GetRenderTargetData(dot_, dotMem_)) || FAILED(dotMem_->LockRect(&r, 0, D3DLOCK_READONLY))) return;
  if (!draw || memcmp(was_, r.pBits, n)) { say("piksel po %d", draw); for (int i = 0; i < n; i++) say(i ? "%02x" : " %02x", ((uint8_t*)r.pBits)[i]); say("\n"); memcpy(was_, r.pBits, n); }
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
    if (k >= (int)last_.size() || last_[k].d.Width != p.d.Width || last_[k].d.Format != p.d.Format) say("uwaga: przebieg %d jest inny niz w spisie\n", k);
    int keep = phase_; phase_ = 0; if (watch1_) look(dev, p, p.draws), dotEnd(); save(dev, p.rt, n); phase_ = keep;
    say("rysowan %u, w spisie %u\n", p.draws, k < (int)last_.size() ? last_[k].draws : 0);
    if (states_) {
      swprintf(n, 32, L"-%d.stan", k); HANDLE f = CreateFileW((prefix_ + n).c_str(), GENERIC_WRITE, 0, 0, CREATE_ALWAYS, 0, 0); DWORD w = 0, all = (DWORD)(draws_.size() * sizeof(Draw));
      bool ok = f != INVALID_HANDLE_VALUE && WriteFile(f, draws_.data(), all, &w, 0) && w == all; if (f != INVALID_HANDLE_VALUE) CloseHandle(f);
      say(ok ? "stany %u po %u bajtow\n" : "blad stany %u %u\n", (uint32_t)draws_.size(), (uint32_t)sizeof(Draw)); draws_.clear();
    }
  }
  dirty_ = true;
}
void count(IDirect3DDevice9* dev, uint32_t prims) {
  if (!phase_) return;
  if (dirty_ || now_.empty()) {
    IDirect3DSurface9 *rt = 0, *z = 0; if (FAILED(dev->GetRenderTarget(0, &rt)) || !rt) return;
    Pass p{rt}; rt->GetDesc(&p.d); rt->Release();             // tylko porownanie wskaznikow, gra trzyma swoje cele
    if (SUCCEEDED(dev->GetDepthStencilSurface(&z)) && z) { D3DSURFACE_DESC d; z->GetDesc(&d); p.depth = d.Format; z->Release(); }
    now_.push_back(p); dirty_ = false;
  }
  if (watch1_ && phase_ == 2) for (int w : want_) if (w == (int)now_.size() - 1) { int keep = phase_; phase_ = 0; look(dev, now_.back(), now_.back().draws); phase_ = keep; }
  now_.back().draws++; now_.back().prims += prims;
  if (states_ && phase_ == 2) note(dev, prims);
}
// Na jedno rysowanie: program, stale, tekstury i filtry konsoli, potem wszystko z powrotem, bo gra pamieta, co ustawila.
struct Swap {
  IDirect3DDevice9* dev; IDirect3DPixelShader9* ps = 0; IDirect3DVertexShader9* vs = 0; bool on = false; float c[6][4], v[12][4]; IDirect3DBaseTexture9* t[3] = {}; DWORD s[3][7];
  static constexpr D3DSAMPLERSTATETYPE kinds[7] = {D3DSAMP_ADDRESSU, D3DSAMP_ADDRESSV, D3DSAMP_ADDRESSW, D3DSAMP_MAGFILTER, D3DSAMP_MINFILTER, D3DSAMP_MIPFILTER, D3DSAMP_SRGBTEXTURE};
  Swap(IDirect3DDevice9* d) : dev(d) {
    if (!phase_ || film_.empty()) return;
    Film f; memcpy(&f, film_.data(), sizeof f); const char* at = film_.data() + sizeof f;
    if (FAILED(dev->GetPixelShader(&ps)) || !ps || program(ps) != f.was || FAILED(dev->GetVertexShader(&vs)) || !vs) return;
    if (program(vs) != f.wasV) { say("blad: inny program wierzcholkow %08x\n", program(vs)); return; }
    if (!filmPs_) {
      D3DLOCKED_BOX b; D3DLOCKED_RECT r;
      if (FAILED(dev->CreatePixelShader((const DWORD*)(at + kLut + kGrain), &filmPs_)) || FAILED(dev->CreateVertexShader((const DWORD*)(at + kLut + kGrain + f.pixel), &filmVs_)) || FAILED(dev->CreateVolumeTexture(16, 16, 16, 1, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &filmLut_, 0)) || FAILED(dev->CreateTexture(128, 128, 1, 0, D3DFMT_DXT1, D3DPOOL_MANAGED, &filmGrain_, 0))
          || FAILED(filmLut_->LockBox(0, &b, 0, 0))) { say("blad: nie moge zrobic obrazu konsoli\n"); filmEnd(); return; }
      for (int z = 0; z < 16; z++) for (int y = 0; y < 16; y++) memcpy((char*)b.pBits + z * b.SlicePitch + y * b.RowPitch, at + (z * 16 + y) * 64, 64);
      filmLut_->UnlockBox(0); if (FAILED(filmGrain_->LockRect(0, &r, 0, 0))) { filmEnd(); return; }
      for (int y = 0; y < 32; y++) memcpy((char*)r.pBits + y * r.Pitch, at + kLut + y * 256, 256);
      filmGrain_->UnlockRect(0);
    }
    dev->GetPixelShaderConstantF(0, c[0], 6); dev->GetVertexShaderConstantF(0, v[0], 12); D3DVIEWPORT9 p; dev->GetViewport(&p); float w = (float)p.Width, h = (float)p.Height, bw = w / f.border, bh = h / f.border;
    float n[6][4] = {{c[0][0], c[0][1], c[0][2], c[0][3]}, {}, {f.grain * .5f, f.from, 1, 0}, {.2125f, .7154f, .0721f, f.from}, {f.frame, 1, 0, 0}, {c[1][0], c[1][1], c[1][2], c[1][3]}};
    float u[12][4]; memcpy(u, v, sizeof u);                       // 0-2 (ekspozycja) sa w obu programach takie same
    const float mine_[][5] = {{3, bw, bh}, {4, 1 / (bw - 2), 1 / (bh - 2)}, {8, bw - 2, bh - 2}, {9, v[3][0], v[3][1], v[3][2], v[3][3]}, {10, f.at[0], f.at[1], w / 128, h / 128}, {11, v[4][0], v[4][1], v[4][2], v[4][3]}};
    for (auto& q : mine_) memcpy(u[(int)q[0]], q + 1, 16);
    dev->SetVertexShader(filmVs_); dev->SetVertexShaderConstantF(0, u[0], 12); dev->SetPixelShader(filmPs_); dev->SetPixelShaderConstantF(0, n[0], 6); IDirect3DBaseTexture9* mine[3] = {filmLut_, filmLut_, filmGrain_};
    for (int i = 0; i < 3; i++) {
      DWORD a = i == 2 ? D3DTADDRESS_WRAP : D3DTADDRESS_CLAMP, w[7] = {a, a, a, D3DTEXF_LINEAR, D3DTEXF_LINEAR, D3DTEXF_NONE, 0};
      dev->GetTexture(3 + i, &t[i]); dev->SetTexture(3 + i, mine[i]); for (int k = 0; k < 7; k++) dev->GetSamplerState(3 + i, kinds[k], &s[i][k]), dev->SetSamplerState(3 + i, kinds[k], w[k]);
    }
    on = true; filmed_++; if (phase_ == 2) say("konsola przebieg %d ekran %.0f x %.0f\n", (int)now_.size() - 1, w, h);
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
// Zlecenie obrazu: pierwszy wiersz = poczatek nazwy pliku (UTF-8, pusty = sam spis), drugi = numery przebiegow, -1 = gotowa klatka, -2 = do kazdego przebiegu takze stan jego rysowan (plik .stan), trzeci (niekonieczny) = piksel "x y": ktore rysowania go zmieniaja.
void frameEnd(IDirect3DDevice9* dev) {
  frames_++; picThread_ = GetCurrentThreadId();
  if (phase_ == 1) {
    last_ = now_; now_.clear(); dirty_ = true;
    if (!prefix_.empty()) { phase_ = 2; report_.clear(); return; }
    phase_ = 0; listen(dev, false);
    for (size_t i = 0; i < last_.size(); i++) {
      Pass& p = last_[i];
      say("%d cel %08x %ux%u format %d probki %d glebia %u rysowan %u trojkatow %u\n", (int)i, (uint32_t)p.rt, p.d.Width, p.d.Height, p.d.Format, p.d.MultiSampleType, p.depth, p.draws, p.prims);
    }
    picJob_.finish(true, report_); return;
  }
  if (phase_ == 2) {
    endPass(dev); phase_ = 0; listen(dev, false); filmEnd();
    for (int w : want_) if (w == -1) {
      IDirect3DSurface9* b = 0; if (SUCCEEDED(dev->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &b)) && b) { save(dev, b, L"-klatka.raw"); b->Release(); }
    } else if (w >= (int)now_.size()) say("blad: przebiegu %d nie bylo w tej klatce\n", w);
    if (!film_.empty() && !filmed_) say("blad: w klatce nie bylo ostatniego kroku obrazu\n");
    now_.clear(); picJob_.finish(report_.find("blad") == std::string::npos, report_); return;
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

// ---- 3. Jazda ----
struct Drive { float gas, brake, stick; uint32_t hand; };     // jeden wpis na krok fizyki (0,04 s); stick = kierownica -1..1
std::vector<Drive> plan_; volatile LONG at_ = -1; std::string track_, whole_; CRITICAL_SECTION lock_;   // whole_: cala bryla auta (0x1400 bajtow) przed kazdym krokiem i po nim, jak w loggerze m5
bool copy(void* to, uint32_t from, uint32_t n) {
  SIZE_T got = 0; if (from > 0xFFFF && ReadProcessMemory(GetCurrentProcess(), (const void*)from, to, n, &got) && got == n) return true;
  memset(to, 0, n); return false;
}
uint32_t rd(uint32_t a) { uint32_t v; copy(&v, a, 4); return v; }
// Auto gracza: ta sama droga co w loggerze m5. Zwraca bryle, na ktorej liczy sie krok fizyki.
uint32_t player() {
  uint32_t m = rd(rd(kEngine) + 0x684), gv = m && !rd(m + 0x688) ? rd(m + 0x678) : 0;
  uint32_t p = gv && rd(gv + 0x544) == 3 ? rd(rd(gv + 0x53C) + 8) : 0, body = p ? rd(p + 0x1150) : 0; return body ? body : p;
}
typedef void(__thiscall* StepFn)(uint32_t, uint32_t, uint32_t);
StepFn step_;
void __fastcall hookStep(uint32_t self, void*, uint32_t spec, uint32_t ctl) {
  LONG i = at_;
  if (i < 0 || player() != self) return step_(self, spec, ctl);
  steps_++;
  EnterCriticalSection(&lock_);
  if (i < (LONG)plan_.size()) {
    Drive d = plan_[i];
    *(float*)(self + 0xC0) = d.gas - d.brake; *(float*)(self + 0xC4) = d.gas < d.brake ? d.gas : d.brake; *(float*)(self + 0xC8) = d.gas; *(float*)(self + 0xCC) = d.brake;
    if (d.stick == d.stick) *(float*)(self + 0xDC) = d.stick;  // NaN = zostaw kierownice gry
    *(uint8_t*)(self + 0xD0) = (uint8_t)d.hand;
    size_t n = whole_.size(); whole_.resize(n + 0x2800); copy(&whole_[n], self, 0x1400);
    step_(self, spec, ctl); copy(&whole_[n + 0x1400], self, 0x1400);
    float r[24]; memcpy(r, (void*)self, 0x5C); r[3] = *(float*)(self + 0xDC); r[7] = *(float*)(self + 0xC8); r[11] = *(float*)(self + 0xCC); r[23] = *(float*)(self + 0xBC);
    track_.append((char*)r, sizeof r);   // macierz (w wolnych polach: kierownica, gaz, hamulec), predkosc, obrot, kat kol
    at_ = i + 1;
  } else { at_ = -1; step_(self, spec, ctl); }
  LeaveCriticalSection(&lock_);
}

// Sterowanie gracza co klatke: 0x8735D0 dostaje [gaz - hamulec, kierownica, mniejsze z nich, ?, bajty: klakson, reczny, ...] i budzi stojace auto.
constexpr uint32_t kInput = 0x008735D0; typedef void(__thiscall* InputFn)(uint32_t, const uint32_t*); InputFn input_;
void __fastcall hookInput(uint32_t self, void*, const uint32_t* c) {
  LONG i = at_; uint32_t mine[6];
  if (i < 0 || !player() || rd(self + 0x1150) != player()) return input_(self, c);
  memcpy(mine, c, sizeof mine); EnterCriticalSection(&lock_);
  if (i < (LONG)plan_.size()) { Drive d = plan_[i]; float* f = (float*)mine; f[0] = d.gas - d.brake; if (d.stick == d.stick) f[1] = d.stick; f[2] = d.gas < d.brake ? d.gas : d.brake; ((uint8_t*)mine)[0x11] = (uint8_t)d.hand; }
  LeaveCriticalSection(&lock_); input_(self, mine);
}
// Kat kol liczy 0x8AF860, wolana spod 0x8B1DA3 przed krokiem fizyki: kierownica musi tam byc nasza, zanim gra policzy kat.
const auto steering = (void(__thiscall*)(uint32_t))0x008AF860; constexpr uint32_t kSteer = 0x008B1DA3;
void __fastcall hookSteer(uint32_t self) {
  LONG i = at_;
  if (i >= 0 && player() == self) { EnterCriticalSection(&lock_); if (i < (LONG)plan_.size() && plan_[i].stick == plan_[i].stick) *(float*)(self + 0xDC) = plan_[i].stick; LeaveCriticalSection(&lock_); }
  steering(self);
}

// ---- Menu: "utracono polaczenie z serwerem Ubisoftu" (ID:249127) zatrzymuje gre do nacisniecia Continue. Odpowiadamy za gracza, inne komunikaty zostaja. ----
// Uklad strony komunikatu: dsf-enhanced (MIT), AutoAcknowledgeUbisoftServerLostPrompt.
constexpr uint32_t kMessage = 0x0072AD80;
typedef uint32_t(__thiscall* MessageFn)(uint32_t, uint32_t);
MessageFn message_; LONG closed_;
uint32_t __fastcall hookMessage(uint32_t self, void*, uint32_t input) {
  wchar_t id[10]; copy(id, self + 0x218, sizeof id);
  if (memcmp(id, L"ID:249127", sizeof id)) return message_(self, input);
  auto answer = (void(__cdecl*)(uint32_t, uint32_t, int, uint32_t))rd(self + 0x10); if (!answer) return message_(self, input);
  closed_++; answer(rd(self + 4), self + 8, 1, self); return 3;
}

// ---- Wpisywanie skoku: watki zatrzymane, zaden nie stoi w zmienianych bajtach. Kazda zmiana jest zapamietana, undo() oddaje grze jej kod. ----
struct Patch { uint32_t at; uint8_t was[5]; }; std::vector<Patch> patches_;
bool write(uint32_t at, const uint8_t* b) {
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
// steal: ile bajtow zajmuja cale instrukcje na poczatku funkcji (co najmniej 5)
bool jump(uint32_t at, void* to, void** old, uint8_t kind = 0xE9, int steal = 5) {
  uint8_t j[5] = {kind}; *(int32_t*)(j + 1) = (int32_t)((uint32_t)to - (at + 5)); Patch was{at}; memcpy(was.was, (void*)at, 5);
  if (old) {
    if (*(uint8_t*)at == 0xE9) *old = (void*)(at + 5 + *(int32_t*)(at + 1));       // ktos juz tu jest (logger m5): wolamy go dalej
    else {
      auto t = (uint8_t*)VirtualAlloc(0, 32, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE); if (!t) return false;
      memcpy(t, (void*)at, steal); t[steal] = 0xE9; *(int32_t*)(t + steal + 1) = (int32_t)(at + steal - (uint32_t)(t + steal + 5)); *old = t;
    }
  }
  if (!write(at, j)) return false;
  patches_.push_back(was); return true;
}
void undo() { while (!patches_.empty()) { write(patches_.back().at, patches_.back().was); patches_.pop_back(); } }

// ---- Potok ----
bool all(HANDLE h, void* b, DWORD n, bool write) {
  for (DWORD d = 0, k; d < n; d += k) if (!(write ? WriteFile(h, (char*)b + d, n - d, &k, 0) : ReadFile(h, (char*)b + d, n - d, &k, 0)) || !k) return false;
  return true;
}
bool serve(uint32_t kind, std::string& in, std::string& out) {
  if (kind == 0) {
    char b[300]; snprintf(b, sizeof b, "lua %ld klatki %ld kroki %ld stan %08x urzadzenie %08x jazda %ld watki %lu %lu serwer %ld", luaCalls_, frames_, steps_, (uint32_t)gameL, (uint32_t)gameDevice, at_, luaThread_, picThread_, closed_);
    out = b; return true;
  }
  if (kind == 1) { bool ok = luaJob_.run(in, 8000, "gra nie wykonuje teraz Lua (menu, wczytywanie albo okno zminimalizowane)"); out = luaJob_.out; return ok; }
  if (kind == 2) { bool ok = picJob_.run(in, 8000, "gra nie rysuje klatek (okno zminimalizowane?)"); out = picJob_.out; return ok; }
  if (kind == 3) {                                                   // plan jazdy: tablica Drive
    static bool hooked; const uint8_t want[5] = {0x83, 0xEC, 0x38, 0x53, 0x55}; uint8_t have = *(uint8_t*)kStep;
    if (!hooked) { if (have != 0xE9 && memcmp((void*)kStep, want, 5)) { out = "inne bajty w kroku fizyki"; return false; } hooked = *(uint8_t*)kSteer == 0xE8 && kSteer + 5 + *(int32_t*)(kSteer + 1) == (uint32_t)steering && jump(kSteer, (void*)hookSteer, 0, 0xE8) && !memcmp((void*)kInput, "\x81\xEC\x00\x01\x00\x00", 6) && jump(kInput, (void*)hookInput, (void**)&input_, 0xE9, 6) && jump(kStep, (void*)hookStep, (void**)&step_); }
    if (!hooked || in.size() % sizeof(Drive)) { out = "nie moge przejac kroku fizyki albo zly plan"; return false; }
    EnterCriticalSection(&lock_); plan_.assign((Drive*)in.data(), (Drive*)(in.data() + in.size())); track_.clear(); whole_.clear(); at_ = plan_.empty() ? -1 : 0; LeaveCriticalSection(&lock_);
    return true;
  }
  if (kind == 4) { EnterCriticalSection(&lock_); out = track_; LeaveCriticalSection(&lock_); return true; }   // slad: 24 float na krok
  if (kind == 8) { EnterCriticalSection(&lock_); out = whole_; LeaveCriticalSection(&lock_); return true; }   // to samo, ale cala bryla przed krokiem i po nim: 0x2800 bajtow na krok
  if (kind == 5) {                                                   // menu: ktora strona; "graj" = to samo co wybranie opowiesci na stronie Main Menu
    uint32_t e = rd(kEngine), menu = rd(0x01245B58 + 0x28), i = rd(menu + 8), k = rd(i + 0x250), stage = rd(rd(e + 0x37C) + 0x54); char page[64] = {};
    copy(page, rd(rd(i + (k == 1 || k == 4 ? 0x1BC : 0x1B8))), 63); out = "etap " + std::to_string(stage) + " strona " + (menu ? page : "-");
    if (in != "graj") return true;
    uint32_t flag = rd(menu + 0x3C); if (stage != 1 || strcmp(page, "Main Menu") || !flag) return false;
    *(uint32_t*)flag = 1; return true;
  }
  if (kind == 6) {                                                   // bryla auta gracza: 24 float jak w sladzie jazdy
    float r[24]; uint32_t p = player(); if (!p || !copy(r, p, 0x5C) || !copy(r + 23, p + 0xBC, 4)) { out = "gracz nie siedzi teraz w aucie"; return false; }
    out.assign((char*)r, sizeof r); return true;
  }
  if (kind == 9) {                                                   // obraz z konsoli przy nastepnych zdjeciach (Film), pusty = koniec
    if (phase_ || (!in.empty() && in.size() < sizeof(Film) + kLut + kGrain + 8)) { out = "zly program obrazu albo trwa zdjecie"; return false; }
    film_ = in; return true;
  }
  if (kind == 7) {                                                   // nowa wersja mostu czeka: oddaj grze jej kod i zamknij potok. Ta biblioteka zostaje w pamieci, bo watek gry moze w niej wlasnie byc
    at_ = -1; gone_ = true; WaitForSingleObject(watch_, 2000); undo();
    if (IDirect3DDevice9* d = gameDevice) { listen(d, false); unslot(*(void***)d, 17, (void*)hookPresent, (void*)present_); }
    return true;
  }
  out = "nieznany rodzaj"; return false;
}
DWORD WINAPI watch(void*) {                                          // Present: czekaj na urzadzenie i pilnuj, czy gra go nie podmienila
  while (!gone_) { if (IDirect3DDevice9* d = gameDevice) slot(*(void***)d, 17, (void*)hookPresent, (void**)&present_); Sleep(100); }
  return 0;
}
DWORD WINAPI run(void*) {
  for (uint32_t c : kCalls) if (*(uint8_t*)c != 0xE8 || c + 5 + *(int32_t*)(c + 1) != (uint32_t)luaPcall) { MessageBeep(MB_ICONERROR); return 1; }
  for (uint32_t c : kCalls) jump(c, (void*)hookPcall, 0, 0xE8);
  const uint8_t page[5] = {0x51, 0x53, 0x56, 0x8B, 0xF1};
  if (!memcmp((void*)kMessage, page, 5)) jump(kMessage, (void*)hookMessage, (void**)&message_);   // zajete przez moda = on to robi
  watch_ = CreateThread(0, 0, watch, 0, 0, 0);
  wchar_t host[MAX_PATH] = {}; GetModuleFileNameW(0, host, MAX_PATH); const wchar_t* pipe = wcsstr(host, L"\\obj\\test\\") ? L"\\\\.\\pipe\\dsf-most-test" : L"\\\\.\\pipe\\dsf-most";   // test nie moze przeszkadzac grze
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
    DisableThreadLibraryCalls(m); InitializeCriticalSection(&lock_);
    if (HANDLE h = CreateThread(0, 0, run, 0, 0, 0)) CloseHandle(h);
  }
  return TRUE;
}
