// Test bez gry: udaje Driver.exe. Wczytuje obraz gry (tylko mapowanie), rusza jego prawdziwe Lua, rysuje klatki w D3D9
// tak jak gra (cel HDR 16F z glebia, potem gotowa klatka) i czeka, az doczepi sie do niego podepnij.exe.
// test.exe <Driver.exe gry> <sekundy>
#include <windows.h>
#include <d3d9.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#define CHECK(x) if (!(x)) { printf("BLAD testu: %s (blad %lu)\n", #x, GetLastError()); fflush(stdout); return 1; }
alignas(16) uint8_t car[0x1400], spec[0x3800], ctl[0x100], engine[0x700], mgr[0x700], gv[0x600], sim[0x20];
void* __cdecl memory(void*, void* p, size_t, size_t n) { if (!n) { free(p); return 0; } return realloc(p, n); }

LONG CALLBACK crash(EXCEPTION_POINTERS* e) {
  if (e->ExceptionRecord->ExceptionCode != EXCEPTION_ACCESS_VIOLATION) return EXCEPTION_CONTINUE_SEARCH;
  auto s = (uint32_t*)e->ContextRecord->Esp; printf("BLAD testu: eip %08lX adres %08lX stos", e->ContextRecord->Eip, (DWORD)e->ExceptionRecord->ExceptionInformation[1]);
  for (int i = 0, k = 0; i < 200 && k < 12; i++) if (s[i] > 0x401000 && s[i] < 0xDC9000) printf(" %08X", s[i]), k++;
  puts(""); fflush(stdout); ExitProcess(3);
}
int parent(wchar_t** v) {                       // Windows zajmuje niskie adresy: drugi start z zarezerwowanym 0x400000 (jak w m5)
  wchar_t exe[MAX_PATH], cmd[2000]; GetModuleFileNameW(0, exe, MAX_PATH);
  swprintf_s(cmd, L"\"%ls\" \"%ls\" %ls dziecko", exe, v[1], v[2]);
  for (int i = 0; i < 20; i++) {
    STARTUPINFOW si{sizeof si}; PROCESS_INFORMATION pi;
    CHECK(CreateProcessW(exe, cmd, 0, 0, TRUE, CREATE_SUSPENDED, 0, 0, &si, &pi));
    if (!VirtualAllocEx(pi.hProcess, (void*)0x400000, 0x19C0000, MEM_RESERVE, PAGE_NOACCESS)) { TerminateProcess(pi.hProcess, 1); continue; }
    ResumeThread(pi.hThread); DWORD r = 1;
    if (WaitForSingleObject(pi.hProcess, 90000)) TerminateProcess(pi.hProcess, 1);
    GetExitCodeProcess(pi.hProcess, &r); if (r) printf("kod wyjscia testu: %lX\n", r);
    return r;
  }
  puts("BLAD testu: nie da sie zarezerwowac 0x400000"); return 1;
}
int wmain(int, wchar_t** v) {
  if (!v[3]) return parent(v);
  VirtualFree((void*)0x400000, 0, MEM_RELEASE); AddVectoredExceptionHandler(1, crash);
  auto b = (uint8_t*)LoadLibraryExW(v[1], 0, DONT_RESOLVE_DLL_REFERENCES); CHECK((uint32_t)b == 0x400000);
  auto nt = (IMAGE_NT_HEADERS32*)(b + ((IMAGE_DOS_HEADER*)b)->e_lfanew); DWORD p;
  for (auto d = (IMAGE_IMPORT_DESCRIPTOR*)(b + nt->OptionalHeader.DataDirectory[1].VirtualAddress); d->Name; d++) {
    if (_stricmp((char*)b + d->Name, "kernel32.dll") && _stricmp((char*)b + d->Name, "user32.dll")) continue;
    HMODULE m = LoadLibraryA((char*)b + d->Name); auto o = (uint32_t*)(b + d->OriginalFirstThunk); auto f = (void**)(b + d->FirstThunk);
    for (int i = 0; o[i]; i++) if (!(o[i] >> 31)) { VirtualProtect(f + i, 4, PAGE_READWRITE, &p); f[i] = (void*)GetProcAddress(m, (char*)b + o[i] + 2); }
  }
  // biblioteka C gry: sterta i dane watku (tyle potrzebuje Lua i wyjatki)
  ((void(__cdecl*)())0xC47F52)(); CHECK(((int(__cdecl*)(int))0xC3B36B)(1)); CHECK(((int(__cdecl*)())0xC3797C)());
  (*(void(__cdecl**)(int))0xE98C80)(1); ((void(__cdecl*)())0xC386E0)();                 // liczby zmiennoprzecinkowe w tekscie
  void* L = ((void*(__cdecl*)(void*, void*))0x5F4E40)((void*)memory, 0); CHECK(L);
  ((void(__cdecl*)(void*))0x602060)(L);
  auto load = (int(__cdecl*)(void*, const char*, size_t, const char*))0x607A50; auto pcall = (int(__cdecl*)(void*, int, int, int))0x5E4760;
  auto top = (void(__cdecl*)(void*, int))0x5E9310;
  *(void**)0x122B498 = L;

  // auto gracza dla kroku fizyki; cialo kroku: inc dword [ecx+0x13F0]; pop ebp; pop ebx; add esp,38h; ret 8
  *(void**)0xFE7228 = engine; *(void**)(engine + 0x684) = mgr; *(void**)(mgr + 0x678) = gv; *(int*)(gv + 0x544) = 3; *(void**)(gv + 0x53C) = sim; *(void**)(sim + 8) = car;
  const uint8_t body[] = {0xFF, 0x81, 0xF0, 0x13, 0, 0, 0x5D, 0x5B, 0x83, 0xC4, 0x38, 0xC2, 8, 0};
  VirtualProtect((void*)0x8C0DF5, sizeof body, PAGE_EXECUTE_READWRITE, &p); memcpy((void*)0x8C0DF5, body, sizeof body);
  auto step = (void(__thiscall*)(void*, void*, void*))0x8C0DF0;

  HWND w = CreateWindowExW(0, L"STATIC", L"dsf-most test", WS_POPUP, 0, 0, 320, 180, 0, 0, 0, 0); CHECK(w);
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
  const char* idle = "licznik = (licznik or 0) + 1", *stop = "if koniec then error('stop') end"; int seconds = _wtoi(v[2]); DWORD end = GetTickCount() + seconds * 1000; int frame = 0;
  puts("test: gotowy"); fflush(stdout);
  while (GetTickCount() < end) {
    MSG m; while (PeekMessageW(&m, 0, 0, 0, PM_REMOVE)) DispatchMessageW(&m);
    if (!load(L, idle, strlen(idle), "=gra")) pcall(L, 0, 0, 0);
    if (!load(L, stop, strlen(stop), "=gra")) pcall(L, 0, 0, 0);
    if (*(uint8_t**)((uint8_t*)L + 8) != *(uint8_t**)((uint8_t*)L + 0xC)) { top(L, 0); break; }   // blad zostawia napis na stosie: koniec testu
    *(float*)(car + 0x30) += 1; step(car, spec, ctl);
    dev->BeginScene();
    dev->SetRenderTarget(0, mask); dev->SetDepthStencilSurface(0); quad(0, 0, 64, 64, 0xFF808080);
    dev->SetRenderTarget(0, hdr); dev->SetDepthStencilSurface(z); dev->Clear(0, 0, D3DCLEAR_TARGET | D3DCLEAR_ZBUFFER, 0x40102030, 1, 0);
    for (int i = 0; i < 20; i++) quad(i * 16.f, 0, i * 16.f + 8, 90, 0x80FF0000);
    dev->SetRenderTarget(0, back); dev->SetDepthStencilSurface(0); dev->Clear(0, 0, D3DCLEAR_TARGET, 0xFF0000FF, 1, 0); quad(0, 0, 160, 90, 0xFF00FF00);
    dev->EndScene(); dev->Present(0, 0, 0, 0); frame++; Sleep(8);
  }
  printf("test: %d klatek, krokow %d\n", frame, *(int*)(car + 0x13F0)); CHECK(*(int*)(car + 0x13F0) == frame); puts("OK"); return 0;
}
