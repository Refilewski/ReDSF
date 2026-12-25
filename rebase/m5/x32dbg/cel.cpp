// Program testowy udający grę dla test.py: baza 0x400000, bez ASLR. Kończy się sam po 150 s.
#include <windows.h>
#include <cstdio>
volatile LONG licznik = 0, wyjatki = 0; volatile float predkosc = 0;
extern "C" __declspec(noinline) void krok(int n) { licznik = n; predkosc = n * 0.5f; }
static LONG CALLBACK obsluga(EXCEPTION_POINTERS* e) {
  if (e->ExceptionRecord->ExceptionCode != 0xE0000001) return EXCEPTION_CONTINUE_SEARCH;
  wyjatki = wyjatki + 1; return EXCEPTION_CONTINUE_EXECUTION;
}
volatile LONG czeste = 0;
extern "C" __declspec(noinline) void czesto() { czeste = czeste + 1; }
static DWORD WINAPI szybki(void*) { for (;;) { czesto(); for (int i = 0; i < 20000; i++) YieldProcessor(); } }
int main() {
  for (int i = 0; i < 3; i++) CreateThread(nullptr, 0, szybki, nullptr, 0, nullptr);
  AddVectoredExceptionHandler(1, obsluga);
  printf("%p %p %p %p %p\n", reinterpret_cast<void*>(krok), const_cast<LONG*>(&licznik), const_cast<float*>(&predkosc), const_cast<LONG*>(&wyjatki), reinterpret_cast<void*>(czesto)); fflush(stdout);
  for (int n = 1; n < 3000; n++) { krok(n); if (n % 40 == 0) RaiseException(0xE0000001, 0, 0, nullptr); Sleep(50); }
}
