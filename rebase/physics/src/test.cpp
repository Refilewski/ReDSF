// A test without the game: a made-up car of the player and another one, the physics step called from two threads.
// test.exe <Driver.exe> <dsf_logger.dll>
#include "fake_game.h"
alignas(16) uint8_t car[2][0x1400], spec[2][0x3800], ctl[2][0x100];
DWORD WINAPI drive(void* a) {
  int i = (int)a;
  for (int k = 0; k < 500; k++) {
    *(float*)(car[i] + 0x30) = i * 100.f + k * .5f; *(float*)(car[i] + 0x48) = 12.5f; *(float*)(ctl[i] + 0xD8) = k / 500.f;
    *(float*)(gv + 0x74) = *(float*)(car[0] + 0x30);
    physicsStep(car[i], spec[i], ctl[i]); if (k % 20 == 0) Sleep(1);
  }
  return 0;
}
int wmain(int, wchar_t** v) {
  if (!v[3]) return parent(v, 40000);
  uint8_t* b = mapGame(v[1]); CHECK(b); putPlayer(car[0]);
  *(float*)(spec[0] + 0x2960) = 1724; *(float*)(spec[1] + 0x2960) = 900;
  void** slot = 0; DWORD p;   // the import of CreateFileW is not resolved: put in the real address
  imports(b, [&](char* dll, char* name, void** s) { if (!_stricmp(dll, "kernel32.dll") && !strcmp(name, "CreateFileW")) slot = s; });
  CHECK(slot); VirtualProtect(slot, 4, PAGE_READWRITE, &p); *slot = (void*)CreateFileW;
  if (GetFileAttributesW(L"attach.exe") == INVALID_FILE_ATTRIBUTES) { CHECK(LoadLibraryW(v[2])); }
  else for (int i = 0; i < 400 && !GetModuleHandleW(L"dsf_logger.dll"); i++) Sleep(50);   // attach.exe puts the library in
  Sleep(600);
  CHECK(*(uint8_t*)0x8C0DF0 == 0xE9);
  shortStep();
  HANDLE t[2] = {CreateThread(0, 0, drive, (void*)0, 0, 0), CreateThread(0, 0, drive, (void*)1, 0, 0)};
  WaitForMultipleObjects(2, t, TRUE, 20000);
  CHECK(*(int*)(car[0] + 0x13F0) == 500 && *(int*)(car[1] + 0x13F0) == 500);
  HANDLE f = ((decltype(&CreateFileW))*slot)(v[2], GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, 0, 0); CHECK(f != INVALID_HANDLE_VALUE);
  // memory of the parameters that cannot be read: the logger must write zeros and not crash the game
  physicsStep(car[1], VirtualAlloc(0, 0x4000, MEM_RESERVE, PAGE_NOACCESS), ctl[1]); CHECK(*(int*)(car[1] + 0x13F0) == 501);
  LARGE_INTEGER a, c, z; QueryPerformanceFrequency(&z); QueryPerformanceCounter(&a);
  for (int i = 0; i < 1000; i++) physicsStep(car[0], spec[0], ctl[0]);
  QueryPerformanceCounter(&c); printf("cost of a step of the player's car: %.1f us\n", (c.QuadPart - a.QuadPart) * 1e6 / z.QuadPart / 1000);
  Sleep(400); puts("OK"); return 0;
}
