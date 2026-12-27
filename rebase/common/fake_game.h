// Pretending to be Driver.exe in the tests: the game's own image is only mapped, with a made-up car of the player in its memory.
#pragma once
#include <windows.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define CHECK(x) if (!(x)) { printf("TEST FAILED: %s (error %lu)\n", #x, GetLastError()); fflush(stdout); return 1; }

alignas(16) uint8_t engine[0x700], mgr[0x700], gv[0x600], sim[0x20];
typedef void(__thiscall* StepFn)(void*, void*, void*);
const auto physicsStep = (StepFn)0x8C0DF0;

// Windows itself takes low addresses and the game must lie at 0x400000 (it cannot be moved): the same program
// starts again, suspended, with that area reserved, and frees it just before the game is loaded.
inline int parent(wchar_t** v, DWORD wait) {
  wchar_t exe[MAX_PATH], cmd[2000]; GetModuleFileNameW(0, exe, MAX_PATH);
  swprintf_s(cmd, L"\"%ls\" \"%ls\" \"%ls\" child", exe, v[1], v[2]);
  for (int i = 0; i < 20; i++) {
    STARTUPINFOW si{sizeof si}; PROCESS_INFORMATION pi;
    CHECK(CreateProcessW(exe, cmd, 0, 0, TRUE, CREATE_SUSPENDED, 0, 0, &si, &pi));
    if (!VirtualAllocEx(pi.hProcess, (void*)0x400000, 0x19C0000, MEM_RESERVE, PAGE_NOACCESS)) { TerminateProcess(pi.hProcess, 1); continue; }
    ResumeThread(pi.hThread); DWORD r = 1;
    if (WaitForSingleObject(pi.hProcess, wait)) TerminateProcess(pi.hProcess, 1);
    GetExitCodeProcess(pi.hProcess, &r); if (r) printf("exit code of the test: %lX\n", r);
    return r;
  }
  puts("TEST FAILED: cannot reserve 0x400000"); return 1;
}
inline uint8_t* mapGame(const wchar_t* path) {
  VirtualFree((void*)0x400000, 0, MEM_RELEASE);
  auto b = (uint8_t*)LoadLibraryExW(path, 0, DONT_RESOLVE_DLL_REFERENCES); return (uint32_t)b == 0x400000 ? b : 0;
}
// Calls f(library, name of the function, its slot) for every import by name
template <class F> void imports(uint8_t* b, F f) {
  auto nt = (IMAGE_NT_HEADERS32*)(b + ((IMAGE_DOS_HEADER*)b)->e_lfanew);
  for (auto d = (IMAGE_IMPORT_DESCRIPTOR*)(b + nt->OptionalHeader.DataDirectory[1].VirtualAddress); d->Name; d++) {
    auto o = (uint32_t*)(b + d->OriginalFirstThunk); auto s = (void**)(b + d->FirstThunk);
    for (int i = 0; o[i]; i++) if (!(o[i] >> 31)) f((char*)b + d->Name, (char*)b + o[i] + 2, s + i);
  }
}
inline void putPlayer(void* car) {
  *(void**)0xFE7228 = engine; *(void**)(engine + 0x684) = mgr; *(void**)(mgr + 0x678) = gv; *(int*)(gv + 0x544) = 3; *(void**)(gv + 0x53C) = sim; *(void**)(sim + 8) = car;
}
// The rest of the physics step: inc dword [ecx+0x13F0]; pop ebp; pop ebx; add esp,38h; ret 8
inline void shortStep() {
  const uint8_t body[] = {0xFF, 0x81, 0xF0, 0x13, 0, 0, 0x5D, 0x5B, 0x83, 0xC4, 0x38, 0xC2, 8, 0}; DWORD p;
  VirtualProtect((void*)0x8C0DF5, sizeof body, PAGE_EXECUTE_READWRITE, &p); memcpy((void*)0x8C0DF5, body, sizeof body);
}
