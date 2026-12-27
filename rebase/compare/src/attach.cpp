// attach.exe [seconds]: loads dsf_bridge.dll from its own folder into the running Driver.exe. An older version of the bridge there is replaced without restarting the game.
// A copy from %TEMP%\dsf-bridge is loaded, so bin\dsf_bridge.dll can be built while the game runs. The name of the copy = date and size of the file.
// Driver.exe starts twice and the first process goes away after about 20 s: only one in which the game's engine already works is taken.
#include "inject.h"
#include <stdint.h>

bool test(const wchar_t* path) { return wcsstr(path, L"\\obj\\test\\") != 0; }
// 2 = this version of the bridge is loaded, 1 = another one
int has(DWORD pid, const wchar_t* name) {
  int y = 0; libraries(pid, [&](const wchar_t* m) { if (!_wcsicmp(m, name)) y = 2; else if (!y && !_wcsnicmp(m, L"dsf-bridge-", 11)) y = 1; }); return y;
}
// The newest Driver.exe in which Lua (0x122B498) and the graphics device (0x19B0CD4) already work. The test program and the game keep out of each other's way.
HANDLE find(DWORD& pid, bool testing) {
  HANDLE best = 0;
  processes([&](const wchar_t* exe, DWORD id) {
    if (_wcsicmp(exe, L"Driver.exe")) return;
    HANDLE p = OpenProcess(kInject, FALSE, id); DWORD lua = 0, dev = 0, len = MAX_PATH; SIZE_T n; wchar_t path[MAX_PATH] = {};
    if (p) { QueryFullProcessImageNameW(p, 0, path, &len); ReadProcessMemory(p, (void*)0x0122B498, &lua, 4, &n); ReadProcessMemory(p, (void*)0x019B0CD4, &dev, 4, &n); }
    if (lua && dev && test(path) == testing) { if (best) CloseHandle(best); best = p; pid = id; } else if (p) CloseHandle(p);
  });
  return best;
}
int wmain(int argc, wchar_t** argv) {
  int wait = argc > 1 ? _wtoi(argv[1]) : 60; DWORD pid = 0;
  wchar_t from[MAX_PATH], dir[MAX_PATH], dll[MAX_PATH], name[64]; GetModuleFileNameW(0, from, MAX_PATH); bool testing = test(from); wcscpy_s(wcsrchr(from, L'\\') + 1, 40, L"dsf_bridge.dll");
  WIN32_FILE_ATTRIBUTE_DATA a; if (!GetFileAttributesExW(from, GetFileExInfoStandard, &a)) { puts("No dsf_bridge.dll next to attach.exe (run build.py)."); return 2; }
  swprintf(name, 64, L"dsf-bridge-%08lx%08lx-%lx.dll", a.ftLastWriteTime.dwHighDateTime, a.ftLastWriteTime.dwLowDateTime, a.nFileSizeLow);
  HANDLE p = find(pid, testing);
  for (int i = 0; !p && i < wait * 2; i++) { Sleep(500); p = find(pid, testing); }
  if (!p) { puts("The game is not running or is still loading."); return 3; }
  int old = has(pid, name); if (old == 2) { printf("The bridge already works, process %lu.\n", pid); return 0; }
  if (old) {                                                 // the old version gives the game its code back and closes the pipe
    const wchar_t* pipe = testing ? L"\\\\.\\pipe\\dsf-bridge-test" : L"\\\\.\\pipe\\dsf-bridge"; HANDLE h = INVALID_HANDLE_VALUE; uint32_t m[2] = {7, 0}; DWORD k;
    for (int i = 0; i < 500 && h == INVALID_HANDLE_VALUE; i++) { h = CreateFileW(pipe, GENERIC_READ | GENERIC_WRITE, 0, 0, OPEN_EXISTING, 0, 0); if (h == INVALID_HANDLE_VALUE) { if (GetLastError() == ERROR_FILE_NOT_FOUND && i > 20) break; Sleep(10); } }
    if (h != INVALID_HANDLE_VALUE) { if (!WriteFile(h, m, 8, &k, 0) || !ReadFile(h, m, 8, &k, 0) || k != 8 || m[0]) { puts("The old bridge does not let go: restart the game."); return 9; } CloseHandle(h); Sleep(100); }
  }
  GetTempPathW(MAX_PATH - 80, dir); wcscat_s(dir, L"dsf-bridge\\"); CreateDirectoryW(dir, 0);
  WIN32_FIND_DATAW f; wchar_t all[MAX_PATH]; swprintf(all, MAX_PATH, L"%lsdsf-bridge-*.dll", dir);
  if (HANDLE h = FindFirstFileW(all, &f); h != INVALID_HANDLE_VALUE) { do { swprintf(all, MAX_PATH, L"%ls%ls", dir, f.cFileName); DeleteFileW(all); } while (FindNextFileW(h, &f)); FindClose(h); }   // those loaded in the game stay, the system does not give them up
  swprintf(dll, MAX_PATH, L"%ls%ls", dir, name); if (!CopyFileW(from, dll, FALSE) && GetFileAttributesW(dll) == INVALID_FILE_ATTRIBUTES) { puts("Cannot copy the bridge to TEMP."); return 5; }
  if (int bad = inject(p, dll)) return bad;
  printf(old ? "The bridge was replaced by the new version, process %lu.\n" : "The bridge works, process %lu.\n", pid); return 0;
}
