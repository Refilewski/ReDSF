// attach.exe: czeka na Driver.exe i laduje do niego dsf_logger.dll z tego samego folderu.
#include <windows.h>
#include <tlhelp32.h>
#include <stdio.h>

DWORD find() {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); PROCESSENTRY32W e{sizeof e}; DWORD id = 0;
  for (BOOL ok = Process32FirstW(s, &e); ok; ok = Process32NextW(s, &e)) if (!_wcsicmp(e.szExeFile, L"Driver.exe")) id = e.th32ProcessID;
  CloseHandle(s); return id;
}
bool loaded(DWORD pid) {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid); MODULEENTRY32W e{sizeof e}; bool y = false;
  if (s == INVALID_HANDLE_VALUE) return false;
  for (BOOL ok = Module32FirstW(s, &e); ok; ok = Module32NextW(s, &e)) if (!_wcsicmp(e.szModule, L"dsf_logger.dll")) y = true;
  CloseHandle(s); return y;
}
int wmain(int argc, wchar_t** argv) {
  int wait = argc > 1 ? _wtoi(argv[1]) : 600;
  wchar_t dll[MAX_PATH]; GetModuleFileNameW(0, dll, MAX_PATH);
  wcscpy_s(wcsrchr(dll, L'\\') + 1, 40, L"dsf_logger.dll");
  if (GetFileAttributesW(dll) == INVALID_FILE_ATTRIBUTES) { puts("Brak dsf_logger.dll obok attach.exe (uruchom build.ps1)."); return 2; }
  DWORD pid = find();
  if (!pid) printf("Czekam na gre (do %d s)...\n", wait);
  for (int i = 0; !pid && i < wait * 2; i++) { Sleep(500); pid = find(); }
  if (!pid) { puts("Gra sie nie uruchomila."); return 3; }
  if (loaded(pid)) { puts("Logger juz dziala w tej grze."); return 0; }
  HANDLE p = OpenProcess(PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_WRITE | PROCESS_VM_READ, FALSE, pid);
  if (!p) { printf("Nie moge otworzyc gry (blad %lu).\n", GetLastError()); return 4; }
  // Czekaj, az gra zacznie dzialac: pojawi sie obiekt silnika (0xFE7228).
  DWORD engine = 0; SIZE_T n;
  for (int i = 0; i < 240 && !engine; i++) { ReadProcessMemory(p, (void*)0x00FE7228, &engine, 4, &n); if (!engine) Sleep(500); }
  if (!engine) { puts("Silnik gry nie wystartowal."); return 5; }
  SIZE_T size = (wcslen(dll) + 1) * 2;
  void* mem = VirtualAllocEx(p, 0, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  if (!mem || !WriteProcessMemory(p, mem, dll, size, &n)) { puts("Blad zapisu sciezki."); return 6; }
  HANDLE t = CreateRemoteThread(p, 0, 0, (LPTHREAD_START_ROUTINE)GetProcAddress(GetModuleHandleW(L"kernel32.dll"), "LoadLibraryW"), mem, 0, 0);
  if (!t) { printf("Nie moge zaladowac loggera (blad %lu).\n", GetLastError()); return 7; }
  WaitForSingleObject(t, 15000); DWORD r = 0; GetExitCodeThread(t, &r);
  if (r && r != STILL_ACTIVE) VirtualFreeEx(p, mem, 0, MEM_RELEASE);
  if (!r) { puts("Gra odrzucila biblioteke."); return 8; }
  puts("Logger dziala. F8 w grze = znacznik."); return 0;
}
