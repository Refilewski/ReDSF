// A test without the game: pretends to be Driver.exe. It runs the game's real Lua, draws frames in D3D9 like the game
// (an HDR 16F target with depth, then the finished frame) and waits for attach.exe.
// test.exe <the game's Driver.exe> <seconds>
#include "fake_game.h"
#include <d3d9.h>
#include <stdlib.h>
alignas(16) uint8_t car[0x1400], spec[0x3800], ctl[0x100];
void* __cdecl memory(void*, void* p, size_t, size_t n) { if (!n) { free(p); return 0; } return realloc(p, n); }

LONG CALLBACK crash(EXCEPTION_POINTERS* e) {
  if (e->ExceptionRecord->ExceptionCode != EXCEPTION_ACCESS_VIOLATION) return EXCEPTION_CONTINUE_SEARCH;
  auto s = (uint32_t*)e->ContextRecord->Esp; printf("TEST FAILED: eip %08lX address %08lX stack", e->ContextRecord->Eip, (DWORD)e->ExceptionRecord->ExceptionInformation[1]);
  for (int i = 0, k = 0; i < 200 && k < 12; i++) if (s[i] > 0x401000 && s[i] < 0xDC9000) printf(" %08X", s[i]), k++;
  puts(""); fflush(stdout); ExitProcess(3);
}
int wmain(int, wchar_t** v) {
  if (!v[3]) return parent(v, 90000);
  uint8_t* b = mapGame(v[1]); CHECK(b); AddVectoredExceptionHandler(1, crash); DWORD p;
  imports(b, [&](char* dll, char* name, void** slot) {
    if (!_stricmp(dll, "kernel32.dll") || !_stricmp(dll, "user32.dll")) { VirtualProtect(slot, 4, PAGE_READWRITE, &p); *slot = (void*)GetProcAddress(LoadLibraryA(dll), name); }
  });
  // the game's C library: heap and thread data (Lua and exceptions need this much)
  ((void(__cdecl*)())0xC47F52)(); CHECK(((int(__cdecl*)(int))0xC3B36B)(1)); CHECK(((int(__cdecl*)())0xC3797C)());
  (*(void(__cdecl**)(int))0xE98C80)(1); ((void(__cdecl*)())0xC386E0)();                 // floating point numbers in text
  void* L = ((void*(__cdecl*)(void*, void*))0x5F4E40)((void*)memory, 0); CHECK(L);
  ((void(__cdecl*)(void*))0x602060)(L);
  auto load = (int(__cdecl*)(void*, const char*, size_t, const char*))0x607A50; auto pcall = (int(__cdecl*)(void*, int, int, int))0x5E4760;
  auto top = (void(__cdecl*)(void*, int))0x5E9310;
  *(void**)0x122B498 = L;

  putPlayer(car); shortStep();

  HWND w = CreateWindowExW(0, L"STATIC", L"dsf-bridge test", WS_POPUP, 0, 0, 320, 180, 0, 0, 0, 0); CHECK(w);
  IDirect3D9* d3d = Direct3DCreate9(D3D_SDK_VERSION); CHECK(d3d);
  D3DPRESENT_PARAMETERS pp{}; pp.Windowed = TRUE; pp.SwapEffect = D3DSWAPEFFECT_DISCARD; pp.BackBufferWidth = 320; pp.BackBufferHeight = 180; pp.BackBufferFormat = D3DFMT_X8R8G8B8; pp.hDeviceWindow = w;
  pp.PresentationInterval = D3DPRESENT_INTERVAL_IMMEDIATE;
  IDirect3DDevice9* dev = 0; HRESULT h = d3d->CreateDevice(0, D3DDEVTYPE_HAL, w, D3DCREATE_HARDWARE_VERTEXPROCESSING, &pp, &dev); CHECK(SUCCEEDED(h));
  IDirect3DSurface9 *back, *hdr, *z, *mask; CHECK(SUCCEEDED(dev->GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO, &back)));
  CHECK(SUCCEEDED(dev->CreateRenderTarget(320, 180, D3DFMT_A16B16G16R16F, D3DMULTISAMPLE_NONE, 0, FALSE, &hdr, 0)));
  CHECK(SUCCEEDED(dev->CreateRenderTarget(64, 64, D3DFMT_R32F, D3DMULTISAMPLE_NONE, 0, FALSE, &mask, 0)));
  CHECK(SUCCEEDED(dev->CreateDepthStencilSurface(320, 180, D3DFMT_D24S8, D3DMULTISAMPLE_NONE, 0, FALSE, &z, 0)));
  *(IDirect3DDevice9**)0x19B0CD4 = dev;

  struct V { float x, y, z, w; DWORD c; }; dev->SetFVF(D3DFVF_XYZRHW | D3DFVF_DIFFUSE); dev->SetRenderState(D3DRS_LIGHTING, FALSE); dev->SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE);
  auto quad = [&](float x0, float y0, float x1, float y1, DWORD c) { V q[4] = {{x0, y0, .5f, 1, c}, {x1, y0, .5f, 1, c}, {x0, y1, .5f, 1, c}, {x1, y1, .5f, 1, c}}; dev->DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, q, sizeof(V)); };
  const char* idle = "counter = (counter or 0) + 1", *stop = "if finished then error('stop') end"; int seconds = _wtoi(v[2]); DWORD end = GetTickCount() + seconds * 1000; int frame = 0;
  puts("test: ready"); fflush(stdout);
  while (GetTickCount() < end) {
    MSG m; while (PeekMessageW(&m, 0, 0, 0, PM_REMOVE)) DispatchMessageW(&m);
    if (!load(L, idle, strlen(idle), "=game")) pcall(L, 0, 0, 0);
    if (!load(L, stop, strlen(stop), "=game")) pcall(L, 0, 0, 0);
    if (*(uint8_t**)((uint8_t*)L + 8) != *(uint8_t**)((uint8_t*)L + 0xC)) { top(L, 0); break; }   // an error leaves a text on the stack: the end of the test
    *(float*)(car + 0x30) += 1; physicsStep(car, spec, ctl);
    dev->BeginScene();
    dev->SetRenderTarget(0, mask); dev->SetDepthStencilSurface(0); quad(0, 0, 64, 64, 0xFF808080);
    dev->SetRenderTarget(0, hdr); dev->SetDepthStencilSurface(z); dev->Clear(0, 0, D3DCLEAR_TARGET | D3DCLEAR_ZBUFFER, 0x40102030, 1, 0);
    for (int i = 0; i < 20; i++) quad(i * 16.f, 0, i * 16.f + 8, 90, 0x80FF0000);
    dev->SetRenderTarget(0, back); dev->SetDepthStencilSurface(0); dev->Clear(0, 0, D3DCLEAR_TARGET, 0xFF0000FF, 1, 0); quad(0, 0, 160, 90, 0xFF00FF00);
    dev->EndScene(); dev->Present(0, 0, 0, 0); frame++; Sleep(8);
  }
  printf("test: %d frames, %d steps\n", frame, *(int*)(car + 0x13F0)); CHECK(*(int*)(car + 0x13F0) == frame); puts("OK"); return 0;
}
