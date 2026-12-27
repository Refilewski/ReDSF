// A program that pretends to be the game for test.py: base 0x400000, no ASLR. Ends by itself after 150 s.
#include <windows.h>
#include <cstdio>
volatile LONG counter = 0, exceptions = 0; volatile float speed = 0;
extern "C" __declspec(noinline) void step(int n) { counter = n; speed = n * 0.5f; }
static LONG CALLBACK handler(EXCEPTION_POINTERS* e) {
  if (e->ExceptionRecord->ExceptionCode != 0xE0000001) return EXCEPTION_CONTINUE_SEARCH;
  exceptions = exceptions + 1; return EXCEPTION_CONTINUE_EXECUTION;
}
volatile LONG often = 0;
extern "C" __declspec(noinline) void busy() { often = often + 1; }
static DWORD WINAPI fast(void*) { for (;;) { busy(); for (int i = 0; i < 20000; i++) YieldProcessor(); } }
int main() {
  for (int i = 0; i < 3; i++) CreateThread(nullptr, 0, fast, nullptr, 0, nullptr);
  AddVectoredExceptionHandler(1, handler);
  printf("%p %p %p %p %p\n", reinterpret_cast<void*>(step), const_cast<LONG*>(&counter), const_cast<float*>(&speed), const_cast<LONG*>(&exceptions), reinterpret_cast<void*>(busy)); fflush(stdout);
  for (int n = 1; n < 3000; n++) { step(n); if (n % 40 == 0) RaiseException(0xE0000001, 0, 0, nullptr); Sleep(50); }
}
