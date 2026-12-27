// attach.exe [seconds]: waits for Driver.exe and loads dsf_logger.dll from its own folder into it.
#include "inject.h"

DWORD find() { DWORD id = 0; processes([&](const wchar_t* name, DWORD pid) { if (!_wcsicmp(name, L"Driver.exe")) id = pid; }); return id; }
bool loaded(DWORD pid) { bool y = false; libraries(pid, [&](const wchar_t* name) { y |= !_wcsicmp(name, L"dsf_logger.dll"); }); return y; }
int wmain(int argc, wchar_t** argv) {
  int wait = argc > 1 ? _wtoi(argv[1]) : 600;
  wchar_t dll[MAX_PATH]; GetModuleFileNameW(0, dll, MAX_PATH);
  wcscpy_s(wcsrchr(dll, L'\\') + 1, 40, L"dsf_logger.dll");
  if (GetFileAttributesW(dll) == INVALID_FILE_ATTRIBUTES) { puts("No dsf_logger.dll next to attach.exe (run build.py)."); return 2; }
  DWORD pid = find();
  if (!pid) printf("Waiting for the game (up to %d s)...\n", wait);
  for (int i = 0; !pid && i < wait * 2; i++) { Sleep(500); pid = find(); }
  if (!pid) { puts("The game did not start."); return 3; }
  if (loaded(pid)) { puts("The logger already works in this game."); return 0; }
  HANDLE p = OpenProcess(kInject, FALSE, pid);
  if (!p) { printf("Cannot open the game (error %lu).\n", GetLastError()); return 4; }
  // Wait until the game really works: the object of its engine appears (0xFE7228).
  DWORD engine = 0; SIZE_T n;
  for (int i = 0; i < 240 && !engine; i++) { ReadProcessMemory(p, (void*)0x00FE7228, &engine, 4, &n); if (!engine) Sleep(500); }
  if (!engine) { puts("The game's engine did not start."); return 5; }
  if (int bad = inject(p, dll)) return bad;
  puts("The logger works. F8 in the game = a mark."); return 0;
}
