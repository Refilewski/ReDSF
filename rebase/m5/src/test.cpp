// Test bez gry: laduje obraz Driver.exe (tylko mapowanie), podstawia sztuczne auto gracza i drugie auto,
// zastepuje cialo kroku fizyki prostym kodem i wola go z dwoch watkow. test.exe <Driver.exe> <dsf_logger.dll>
#include <windows.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define CHECK(x) if (!(x)) { printf("BLAD: %s (blad %lu)\n", #x, GetLastError()); return 1; }
alignas(16) uint8_t car[2][0x1400], spec[2][0x3800], ctl[2][0x100], engine[0x700], mgr[0x700], gv[0x600], sim[0x20];
typedef void(__thiscall* StepFn)(void*, void*, void*);
DWORD WINAPI drive(void* a) {
  int i = (int)a;
  for (int k = 0; k < 500; k++) {
    *(float*)(car[i] + 0x30) = i * 100.f + k * .5f; *(float*)(car[i] + 0x48) = 12.5f; *(float*)(ctl[i] + 0xD8) = k / 500.f;
    *(float*)(gv + 0x74) = *(float*)(car[0] + 0x30);
    ((StepFn)0x8C0DF0)(car[i], spec[i], ctl[i]); if (k % 20 == 0) Sleep(1);
  }
  return 0;
}
// Windows sam zajmuje niskie adresy, a obraz gry musi lezec pod 0x400000 (bez relokacji): ten sam program
// rusza drugi raz wstrzymany, z tym obszarem zarezerwowanym, i zwalnia go tuz przed wczytaniem gry.
int parent(wchar_t** v) {
  wchar_t exe[MAX_PATH], cmd[2000]; GetModuleFileNameW(0, exe, MAX_PATH);
  swprintf_s(cmd, L"\"%ls\" \"%ls\" \"%ls\" dziecko", exe, v[1], v[2]);
  for (int i = 0; i < 20; i++) {
    STARTUPINFOW si{sizeof si}; PROCESS_INFORMATION pi;
    CHECK(CreateProcessW(exe, cmd, 0, 0, TRUE, CREATE_SUSPENDED, 0, 0, &si, &pi));
    if (!VirtualAllocEx(pi.hProcess, (void*)0x400000, 0x19C0000, MEM_RESERVE, PAGE_NOACCESS)) { TerminateProcess(pi.hProcess, 1); continue; }
    ResumeThread(pi.hThread); DWORD r = 1;
    if (WaitForSingleObject(pi.hProcess, 40000)) TerminateProcess(pi.hProcess, 1);
    GetExitCodeProcess(pi.hProcess, &r); if (r) printf("kod wyjscia testu: %lX\n", r);
    return r;
  }
  puts("BLAD: nie da sie zarezerwowac 0x400000"); return 1;
}
int wmain(int, wchar_t** v) {
  if (!v[3]) return parent(v);
  VirtualFree((void*)0x400000, 0, MEM_RELEASE);
  HMODULE g = LoadLibraryExW(v[1], 0, DONT_RESOLVE_DLL_REFERENCES); CHECK((uint32_t)g == 0x400000);
  *(void**)0xFE7228 = engine; *(void**)(engine + 0x684) = mgr; *(void**)(mgr + 0x678) = gv;
  *(int*)(gv + 0x544) = 3; *(void**)(gv + 0x53C) = sim; *(void**)(sim + 8) = car[0];
  *(float*)(spec[0] + 0x2960) = 1724; *(float*)(spec[1] + 0x2960) = 900;
  // import CreateFileW obrazu nie jest rozwiazany: wpisz prawdziwy adres
  auto b = (uint8_t*)g; auto nt = (IMAGE_NT_HEADERS32*)(b + ((IMAGE_DOS_HEADER*)b)->e_lfanew); void** slot = 0; DWORD p;
  for (auto d = (IMAGE_IMPORT_DESCRIPTOR*)(b + nt->OptionalHeader.DataDirectory[1].VirtualAddress); d->Name; d++)
    if (!_stricmp((char*)b + d->Name, "kernel32.dll"))
      for (int i = 0; ((uint32_t*)(b + d->OriginalFirstThunk))[i]; i++)
        if (!strcmp((char*)b + ((uint32_t*)(b + d->OriginalFirstThunk))[i] + 2, "CreateFileW")) slot = (void**)(b + d->FirstThunk) + i;
  CHECK(slot); VirtualProtect(slot, 4, PAGE_READWRITE, &p); *slot = (void*)CreateFileW;
  if (GetFileAttributesW(L"attach.exe") == INVALID_FILE_ATTRIBUTES) { CHECK(LoadLibraryW(v[2])); }
  else for (int i = 0; i < 400 && !GetModuleHandleW(L"dsf_logger.dll"); i++) Sleep(50);   // biblioteke wstrzykuje attach.exe
  Sleep(600);
  CHECK(*(uint8_t*)0x8C0DF0 == 0xE9);
  // reszta funkcji: inc dword [ecx+0x13F0]; pop ebp; pop ebx; add esp,38h; ret 8
  const uint8_t body[] = {0xFF, 0x81, 0xF0, 0x13, 0, 0, 0x5D, 0x5B, 0x83, 0xC4, 0x38, 0xC2, 8, 0};
  VirtualProtect((void*)0x8C0DF5, sizeof body, PAGE_EXECUTE_READWRITE, &p); memcpy((void*)0x8C0DF5, body, sizeof body);
  HANDLE t[2] = {CreateThread(0, 0, drive, (void*)0, 0, 0), CreateThread(0, 0, drive, (void*)1, 0, 0)};
  WaitForMultipleObjects(2, t, TRUE, 20000);
  CHECK(*(int*)(car[0] + 0x13F0) == 500 && *(int*)(car[1] + 0x13F0) == 500);
  HANDLE f = ((decltype(&CreateFileW))*slot)(v[2], GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, 0, 0); CHECK(f != INVALID_HANDLE_VALUE);
  // niedostepna pamiec specyfikacji: logger ma zapisac zera, a nie wywrocic gre
  ((StepFn)0x8C0DF0)(car[1], VirtualAlloc(0, 0x4000, MEM_RESERVE, PAGE_NOACCESS), ctl[1]); CHECK(*(int*)(car[1] + 0x13F0) == 501);
  LARGE_INTEGER a, c, z; QueryPerformanceFrequency(&z); QueryPerformanceCounter(&a);
  for (int i = 0; i < 1000; i++) ((StepFn)0x8C0DF0)(car[0], spec[0], ctl[0]);
  QueryPerformanceCounter(&c); printf("koszt kroku auta gracza: %.1f us\n", (c.QuadPart - a.QuadPart) * 1e6 / z.QuadPart / 1000);
  Sleep(400); puts("OK"); return 0;
}
