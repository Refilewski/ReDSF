// Loading a library into the running game, for both attach.exe (physics/ and compare/).
#pragma once
#include <windows.h>
#include <tlhelp32.h>
#include <stdio.h>

constexpr DWORD kInject = PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_WRITE | PROCESS_VM_READ;

// Calls f(name, pid) for every process, f(name) for every library of a process
template <class F> void processes(F f) {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0); PROCESSENTRY32W e{sizeof e};
  for (BOOL ok = Process32FirstW(s, &e); ok; ok = Process32NextW(s, &e)) f(e.szExeFile, e.th32ProcessID);
  CloseHandle(s);
}
template <class F> void libraries(DWORD pid, F f) {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid); MODULEENTRY32W e{sizeof e};
  if (s == INVALID_HANDLE_VALUE) return;
  for (BOOL ok = Module32FirstW(s, &e); ok; ok = Module32NextW(s, &e)) f(e.szModule);
  CloseHandle(s);
}
// 0 = loaded, otherwise the exit code of attach.exe; the reason is printed
inline int inject(HANDLE p, const wchar_t* dll) {
  SIZE_T n, size = (wcslen(dll) + 1) * 2; void* mem = VirtualAllocEx(p, 0, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  if (!mem || !WriteProcessMemory(p, mem, dll, size, &n)) { puts("Cannot write the path into the game."); return 6; }
  HANDLE t = CreateRemoteThread(p, 0, 0, (LPTHREAD_START_ROUTINE)GetProcAddress(GetModuleHandleW(L"kernel32.dll"), "LoadLibraryW"), mem, 0, 0);
  if (!t) { printf("Cannot load the library (error %lu).\n", GetLastError()); return 7; }
  DWORD r = 0; WaitForSingleObject(t, 15000); GetExitCodeThread(t, &r);
  if (r && r != STILL_ACTIVE) VirtualFreeEx(p, mem, 0, MEM_RELEASE);
  if (!r) { puts("The game refused the library."); return 8; }
  return 0;
}
