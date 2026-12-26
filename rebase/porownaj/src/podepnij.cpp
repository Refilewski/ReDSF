// podepnij.exe [sekundy]: doczepia dsf_most.dll z tego samego folderu do dzialajacego Driver.exe. Gdy dziala tam starsza wersja mostu, wymienia ja bez restartu gry.
// Laduje sie kopia z %TEMP%\\dsf-most, wiec bin\\dsf_most.dll mozna budowac, gdy gra dziala. Nazwa kopii = data i rozmiar pliku.
// Driver.exe startuje dwa razy, pierwszy proces znika po ok. 20 s: bierzemy tylko taki, w ktorym dziala juz silnik gry.
#include <windows.h>
#include <tlhelp32.h>
#include <stdio.h>
#include <stdint.h>

bool test(const wchar_t* path) { return wcsstr(path, L"\\obj\\test\\") != 0; }
// 2 = ta wersja mostu juz jest wczytana, 1 = jakas inna
int has(DWORD pid, const wchar_t* name) {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid); MODULEENTRY32W e{sizeof e}; int y = 0;
  if (s == INVALID_HANDLE_VALUE) return 0;
  for (BOOL ok = Module32FirstW(s, &e); ok; ok = Module32NextW(s, &e)) { if (!_wcsicmp(e.szModule, name)) y = 2; else if (!y && !_wcsnicmp(e.szModule, L"dsf-most-", 9)) y = 1; }
  CloseHandle(s); return y;
}
// Najnowszy Driver.exe, w ktorym dziala juz Lua (0x122B498) i urzadzenie obrazu (0x19B0CD4). Program testowy i gra nie wchodza sobie w droge.
HANDLE find(DWORD& pid, bool testing) {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0), best = 0; PROCESSENTRY32W e{sizeof e};
  for (BOOL ok = Process32FirstW(s, &e); ok; ok = Process32NextW(s, &e)) {
    if (_wcsicmp(e.szExeFile, L"Driver.exe")) continue;
    HANDLE p = OpenProcess(PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_WRITE | PROCESS_VM_READ, FALSE, e.th32ProcessID);
    DWORD lua = 0, dev = 0, len = MAX_PATH; SIZE_T n; wchar_t path[MAX_PATH] = {};
    if (p) { QueryFullProcessImageNameW(p, 0, path, &len); ReadProcessMemory(p, (void*)0x0122B498, &lua, 4, &n); ReadProcessMemory(p, (void*)0x019B0CD4, &dev, 4, &n); }
    if (lua && dev && test(path) == testing) { if (best) CloseHandle(best); best = p; pid = e.th32ProcessID; } else if (p) CloseHandle(p);
  }
  CloseHandle(s); return best;
}
int wmain(int argc, wchar_t** argv) {
  int wait = argc > 1 ? _wtoi(argv[1]) : 60; DWORD pid = 0, r = 0; SIZE_T n;
  wchar_t from[MAX_PATH], dir[MAX_PATH], dll[MAX_PATH], name[64]; GetModuleFileNameW(0, from, MAX_PATH); bool testing = test(from); wcscpy_s(wcsrchr(from, L'\\') + 1, 40, L"dsf_most.dll");
  WIN32_FILE_ATTRIBUTE_DATA a; if (!GetFileAttributesExW(from, GetFileExInfoStandard, &a)) { puts("Brak dsf_most.dll obok podepnij.exe (uruchom build.ps1)."); return 2; }
  swprintf(name, 64, L"dsf-most-%08lx%08lx-%lx.dll", a.ftLastWriteTime.dwHighDateTime, a.ftLastWriteTime.dwLowDateTime, a.nFileSizeLow);
  HANDLE p = find(pid, testing);
  for (int i = 0; !p && i < wait * 2; i++) { Sleep(500); p = find(pid, testing); }
  if (!p) { puts("Gra nie dziala albo jeszcze sie wczytuje."); return 3; }
  int old = has(pid, name); if (old == 2) { printf("Most juz dziala, proces %lu.\n", pid); return 0; }
  if (old) {                                                 // stara wersja oddaje grze jej kod i zamyka potok
    const wchar_t* pipe = testing ? L"\\\\.\\pipe\\dsf-most-test" : L"\\\\.\\pipe\\dsf-most"; HANDLE h = INVALID_HANDLE_VALUE; uint32_t m[2] = {7, 0}; DWORD k;
    for (int i = 0; i < 500 && h == INVALID_HANDLE_VALUE; i++) { h = CreateFileW(pipe, GENERIC_READ | GENERIC_WRITE, 0, 0, OPEN_EXISTING, 0, 0); if (h == INVALID_HANDLE_VALUE) { if (GetLastError() == ERROR_FILE_NOT_FOUND && i > 20) break; Sleep(10); } }
    if (h != INVALID_HANDLE_VALUE) { if (!WriteFile(h, m, 8, &k, 0) || !ReadFile(h, m, 8, &k, 0) || k != 8 || m[0]) { puts("Stary most nie chce sie odlaczyc: zrestartuj gre."); return 9; } CloseHandle(h); Sleep(100); }
  }
  GetTempPathW(MAX_PATH - 80, dir); wcscat_s(dir, L"dsf-most\\"); CreateDirectoryW(dir, 0);
  WIN32_FIND_DATAW f; wchar_t all[MAX_PATH]; swprintf(all, MAX_PATH, L"%lsdsf-most-*.dll", dir);
  if (HANDLE h = FindFirstFileW(all, &f); h != INVALID_HANDLE_VALUE) { do { swprintf(all, MAX_PATH, L"%ls%ls", dir, f.cFileName); DeleteFileW(all); } while (FindNextFileW(h, &f)); FindClose(h); }   // wczytane w grze zostaja, system ich nie odda
  swprintf(dll, MAX_PATH, L"%ls%ls", dir, name); if (!CopyFileW(from, dll, FALSE) && GetFileAttributesW(dll) == INVALID_FILE_ATTRIBUTES) { puts("Nie moge skopiowac mostu do TEMP."); return 5; }
  SIZE_T size = (wcslen(dll) + 1) * 2; void* mem = VirtualAllocEx(p, 0, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  if (!mem || !WriteProcessMemory(p, mem, dll, size, &n)) { puts("Blad zapisu sciezki."); return 6; }
  HANDLE t = CreateRemoteThread(p, 0, 0, (LPTHREAD_START_ROUTINE)GetProcAddress(GetModuleHandleW(L"kernel32.dll"), "LoadLibraryW"), mem, 0, 0);
  if (!t) { printf("Nie moge doczepic mostu (blad %lu).\n", GetLastError()); return 7; }
  WaitForSingleObject(t, 15000); GetExitCodeThread(t, &r);
  if (r && r != STILL_ACTIVE) VirtualFreeEx(p, mem, 0, MEM_RELEASE);
  if (!r) { puts("Gra odrzucila biblioteke."); return 8; }
  printf(old ? "Most wymieniony na nowa wersje, proces %lu.\n" : "Most dziala, proces %lu.\n", pid); return 0;
}
