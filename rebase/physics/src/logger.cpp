// dsf_logger.dll: records the physics of the cars in Driver.exe 1.04 (PC) at every step of the game.
// attach.exe loads it into the running game. It writes nothing to the game's folder and does not change how the game behaves:
// it only reads memory around one function (the physics step of a car, 0x8C0DF0) and the import table of CreateFile.
// Log: ..\logs\<date>.dsflog (format: docs/physics.md). F8 in the game = a mark in the log (with a sound).
#define WIN32_LEAN_AND_MEAN              // without dlgs.h, which defines ctl1
#include <windows.h>
#include <tlhelp32.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

constexpr uint32_t kStep = 0x008C0DF0, kEngine = 0x00FE7228;
const uint8_t kStepBytes[10] = {0x83, 0xEC, 0x38, 0x53, 0x55, 0x56, 0x8B, 0xF1, 0x80, 0xBE};
constexpr uint32_t kObj = 0x1400, kCtl = 0x100, kSpec = 0x3800, kGv = 0x5A0, kOther = 0xE0;
constexpr uint64_t kMaxFile = 2ull << 30;

enum Type : uint16_t { T_START = 1, T_PLAYER = 2, T_OTHER = 3, T_SPEC = 4, T_EVENT = 5, T_GV = 6 };
#pragma pack(push, 4)
struct Head { uint32_t magic; uint16_t type, match; uint32_t size, step; uint64_t qpc; };       // 24 B
struct Refs { uint32_t self, spec, ctl, gv; };
struct PlayerRec { Head h; Refs r; uint8_t obj0[kObj], ctl0[kCtl], obj1[kObj], ctl1[kCtl]; };
struct OtherRec { Head h; Refs r; uint8_t obj1[kOther]; };
struct SpecRec { Head h; Refs r; uint8_t spec[kSpec]; };
struct GvRec { Head h; Refs r; uint8_t gv[kGv]; };
#pragma pack(pop)

HMODULE self_;
HANDLE file_ = INVALID_HANDLE_VALUE;
CRITICAL_SECTION lock_;
constexpr uint32_t kRing = 32u << 20;
uint8_t* ring_; uint32_t used_; uint8_t* spare_;
uint64_t written_; volatile LONG step_, dropped_; volatile bool on_;
uint32_t specs_[512]; int nspecs_; uint32_t playerHash_, playerSpec_;

bool copy(void* to, uint32_t from, uint32_t n) {
  // ReadProcessMemory instead of __try: a bad address gives an error, not an exception (the test showed that clang for mingw does not handle __try)
  SIZE_T got = 0;
  if (ReadProcessMemory(GetCurrentProcess(), (const void*)from, to, n, &got) && got == n) return true;
  memset(to, 0, n); return false;
}
uint32_t rd(uint32_t a) { uint32_t v = 0; if (a > 0xFFFF) copy(&v, a, 4); return v; }
uint64_t qpc() { LARGE_INTEGER t; QueryPerformanceCounter(&t); return t.QuadPart; }

void put(Head* h, uint16_t type, uint32_t size) {
  h->magic = 0x52465344; h->type = type; h->size = size; h->step = step_; h->qpc = qpc();
  EnterCriticalSection(&lock_);
  if (used_ + size <= kRing) { memcpy(ring_ + used_, h, size); used_ += size; } else InterlockedIncrement(&dropped_);
  LeaveCriticalSection(&lock_);
}
void event(const char* fmt, ...) {
  struct { Head h; char s[1000]; } e{};
  va_list a; va_start(a, fmt); int n = _vsnprintf_s(e.s, sizeof e.s, _TRUNCATE, fmt, a); va_end(a);
  if (n < 0) n = (int)strlen(e.s);
  put(&e.h, T_EVENT, sizeof(Head) + ((n + 4) & ~3));
}

// The player's car: *(engine+0x684)+0x678 when the field +0x688 is 0 (the speedometer of the HUD does the same, 0x7A7650).
uint32_t playerGv() {
  uint32_t m = rd(rd(kEngine) + 0x684);
  return m && !rd(m + 0x688) ? rd(m + 0x678) : 0;
}
// 1 = the pointer in the player's object leads to this physics object, 2 = only the position agrees (up to 3 m), 0 = another car
int isPlayer(uint32_t self, uint32_t gv) {
  if (!gv) return 0;
  if (rd(gv + 0x544) == 3) {
    uint32_t p = rd(rd(gv + 0x53C) + 8);
    if (p == self || (p && rd(p + 0x1150) == self)) return 1;
  }
  float a[3], b[3];
  if (!copy(a, gv + 0x74, 12) || !copy(b, self + 0x30, 12)) return 0;
  float x = a[0] - b[0], y = a[1] - b[1], z = a[2] - b[2];
  return x * x + y * y + z * z < 9 ? 2 : 0;
}
void spec(uint32_t self, uint32_t s, uint32_t ctl, uint32_t gv, int who) {
  static SpecRec r;                      // under lock_: the physics step may run on several threads
  EnterCriticalSection(&lock_);
  bool isNew = false;
  if (who) {
    uint32_t h = 2166136261u, v[608];
    if (copy(v, s + 0x2960, sizeof v)) for (uint32_t x : v) h = (h ^ x) * 16777619u;
    isNew = h != playerHash_ || s != playerSpec_; playerHash_ = h; playerSpec_ = s;
  } else {
    int i = 0; while (i < nspecs_ && specs_[i] != s) i++;
    if (i == nspecs_ && nspecs_ < 512) { specs_[nspecs_++] = s; isNew = true; }
  }
  if (isNew) { r.r = {self, s, ctl, gv}; r.h.match = (uint16_t)who; copy(r.spec, s, kSpec); put(&r.h, T_SPEC, sizeof r); }
  LeaveCriticalSection(&lock_);
}

typedef void(__thiscall* StepFn)(uint32_t, uint32_t, uint32_t);
StepFn orig_;
void __fastcall hook(uint32_t self, void*, uint32_t s, uint32_t ctl) {
  if (!on_) return orig_(self, s, ctl);
  InterlockedIncrement(&step_);
  uint32_t gv = playerGv();
  int who = isPlayer(self, gv);
  spec(self, s, ctl, gv, who);
  if (who) {
    PlayerRec r; r.h.match = (uint16_t)who; r.r = {self, s, ctl, gv};
    copy(r.obj0, self, kObj); copy(r.ctl0, ctl, kCtl);
    orig_(self, s, ctl);
    copy(r.obj1, self, kObj); copy(r.ctl1, ctl, kCtl);
    put(&r.h, T_PLAYER, sizeof r);
  } else {
    orig_(self, s, ctl);
    OtherRec r; r.h.match = 0; r.r = {self, s, ctl, gv};
    copy(r.obj1, self, kOther);
    put(&r.h, T_OTHER, sizeof r);
  }
}

// Files being opened: only their names, through the import table of Driver.exe (also works when other mods have changed it).
typedef HANDLE(WINAPI* OpenA)(LPCSTR, DWORD, DWORD, LPSECURITY_ATTRIBUTES, DWORD, DWORD, HANDLE);
typedef HANDLE(WINAPI* OpenW)(LPCWSTR, DWORD, DWORD, LPSECURITY_ATTRIBUTES, DWORD, DWORD, HANDLE);
OpenA openA_; OpenW openW_;
HANDLE WINAPI hookA(LPCSTR n, DWORD a, DWORD s, LPSECURITY_ATTRIBUTES sa, DWORD c, DWORD f, HANDLE t) {
  HANDLE h = openA_(n, a, s, sa, c, f, t); DWORD e = GetLastError();
  if (on_) event("file %s %s", h == INVALID_HANDLE_VALUE ? "MISSING" : a & GENERIC_WRITE ? "write" : "read", n ? n : "?");
  SetLastError(e); return h;
}
HANDLE WINAPI hookW(LPCWSTR n, DWORD a, DWORD s, LPSECURITY_ATTRIBUTES sa, DWORD c, DWORD f, HANDLE t) {
  HANDLE h = openW_(n, a, s, sa, c, f, t); DWORD e = GetLastError();
  char u[700] = "?"; if (n) WideCharToMultiByte(CP_UTF8, 0, n, -1, u, sizeof u, 0, 0); u[699] = 0;
  if (on_) event("file %s %s", h == INVALID_HANDLE_VALUE ? "MISSING" : a & GENERIC_WRITE ? "write" : "read", u);
  SetLastError(e); return h;
}
void swap(void** slot, void* to, void** old) {
  DWORD p; *old = *slot;
  if (!VirtualProtect(slot, 4, PAGE_READWRITE, &p)) return;
  InterlockedExchangePointer(slot, to); VirtualProtect(slot, 4, p, &p);
}
int imports() {
  auto base = (uint8_t*)0x400000; auto nt = (IMAGE_NT_HEADERS32*)(base + ((IMAGE_DOS_HEADER*)base)->e_lfanew);
  int n = 0;
  for (auto d = (IMAGE_IMPORT_DESCRIPTOR*)(base + nt->OptionalHeader.DataDirectory[1].VirtualAddress); d->Name; d++) {
    if (_stricmp((char*)base + d->Name, "kernel32.dll") || !d->OriginalFirstThunk) continue;
    auto o = (IMAGE_THUNK_DATA32*)(base + d->OriginalFirstThunk); auto f = (IMAGE_THUNK_DATA32*)(base + d->FirstThunk);
    for (; o->u1.AddressOfData; o++, f++) {
      if (o->u1.Ordinal & 0x80000000) continue;
      const char* name = ((IMAGE_IMPORT_BY_NAME*)(base + o->u1.AddressOfData))->Name;
      if (!strcmp(name, "CreateFileA")) swap((void**)&f->u1.Function, (void*)hookA, (void**)&openA_), n++;
      if (!strcmp(name, "CreateFileW")) swap((void**)&f->u1.Function, (void*)hookW, (void**)&openW_), n++;
    }
  }
  return n;
}

// The jump is written while the threads are stopped; none of them may stand in the 5 changed bytes.
bool install() {
  if (memcmp((void*)kStep, kStepBytes, sizeof kStepBytes)) return false;
  auto t = (uint8_t*)VirtualAlloc(0, 32, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
  if (!t) return false;
  memcpy(t, (void*)kStep, 5); t[5] = 0xE9; *(int32_t*)(t + 6) = (int32_t)(kStep + 5 - (uint32_t)(t + 10));
  orig_ = (StepFn)t;
  uint8_t j[5] = {0xE9}; *(int32_t*)(j + 1) = (int32_t)((uint32_t)&hook - (kStep + 5));
  DWORD p; if (!VirtualProtect((void*)kStep, 5, PAGE_EXECUTE_READWRITE, &p)) return false;
  static HANDLE th[1024];
  bool done = false;
  for (int k = 0; k < 200 && !done; k++) {
    int n = 0; HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0); THREADENTRY32 e{sizeof e};
    for (BOOL ok = Thread32First(s, &e); ok && n < 1024; ok = Thread32Next(s, &e))
      if (e.th32OwnerProcessID == GetCurrentProcessId() && e.th32ThreadID != GetCurrentThreadId())
        if (HANDLE h = OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT, FALSE, e.th32ThreadID)) th[n++] = h;
    CloseHandle(s);
    bool safe = true;
    for (int i = 0; i < n; i++) {
      if (SuspendThread(th[i]) == (DWORD)-1) { CloseHandle(th[i]); th[i--] = th[--n]; continue; }
      CONTEXT c{}; c.ContextFlags = CONTEXT_CONTROL;
      if (GetThreadContext(th[i], &c) && c.Eip > kStep && c.Eip < kStep + 5) safe = false;
    }
    if (safe) { memcpy((void*)kStep, j, 5); done = true; }
    for (int i = 0; i < n; i++) { ResumeThread(th[i]); CloseHandle(th[i]); }
    if (!done) Sleep(3);
  }
  VirtualProtect((void*)kStep, 5, p, &p); FlushInstructionCache(GetCurrentProcess(), (void*)kStep, 5);
  return done;
}

bool flush() {
  EnterCriticalSection(&lock_);
  uint8_t* b = ring_; uint32_t n = used_; ring_ = spare_; spare_ = b; used_ = 0;
  LeaveCriticalSection(&lock_);
  DWORD w = 0;
  if (n && (!WriteFile(file_, b, n, &w, 0) || w != n)) return false;
  written_ += n; return true;
}
DWORD WINAPI run(void*) {
  wchar_t path[MAX_PATH]; GetModuleFileNameW(self_, path, MAX_PATH);
  for (int i = 0; i < 2; i++) if (wchar_t* c = wcsrchr(path, L'\\')) *c = 0;
  wcscat_s(path, L"\\logs"); CreateDirectoryW(path, 0);
  SYSTEMTIME t; GetLocalTime(&t);
  wchar_t name[64]; swprintf_s(name, L"\\%04d%02d%02d-%02d%02d%02d.dsflog", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
  wcscat_s(path, name);
  file_ = CreateFileW(path, GENERIC_WRITE, FILE_SHARE_READ, 0, CREATE_NEW, 0, 0);
  ring_ = (uint8_t*)VirtualAlloc(0, kRing, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  spare_ = (uint8_t*)VirtualAlloc(0, kRing, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
  if (file_ == INVALID_HANDLE_VALUE || !ring_ || !spare_) { MessageBeep(MB_ICONERROR); return 1; }
  LARGE_INTEGER f; QueryPerformanceFrequency(&f);
  struct { Head h; char s[300]; } st{};
  sprintf_s(st.s, "{\"version\":1,\"qpc_hz\":%lld,\"start\":\"%04d-%02d-%02dT%02d:%02d:%02d\",\"obj\":%u,\"ctl\":%u,\"spec\":%u,\"gv\":%u,\"other\":%u}",
            f.QuadPart, t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, kObj, kCtl, kSpec, kGv, kOther);
  put(&st.h, T_START, sizeof st);
  bool ok = install();
  event(ok ? "physics hook in place" : "ERROR: other bytes at 0x8C0DF0, no hook");
  if (ok) { event("imports of CreateFile: %d", imports()); on_ = true; }
  flush(); MessageBeep(ok ? MB_OK : MB_ICONERROR);
  if (!ok) return 1;
  bool key = false; int marks = 0, tick = 0; uint32_t lastGv = 0; LONG lost = 0;
  while (true) {
    Sleep(20);
    bool k = GetAsyncKeyState(VK_F8) & 0x8000;
    DWORD pid = 0; GetWindowThreadProcessId(GetForegroundWindow(), &pid);
    if (k && !key && pid == GetCurrentProcessId()) { event("mark %d", ++marks); MessageBeep(MB_OK); }
    key = k;
    uint32_t gv = playerGv();
    if (gv != lastGv) { event("player's car: object %08X", gv); lastGv = gv; }
    if (++tick % 5 == 0 && gv) { static GvRec g; g.r = {0, 0, 0, gv}; g.h.match = 1; if (copy(g.gv, gv, kGv)) put(&g.h, T_GV, sizeof g); }
    if (dropped_ != lost) { lost = dropped_; event("LOST records: %ld", lost); }
    if (tick % 5 == 0 && (!flush() || written_ > kMaxFile)) { on_ = false; event("end: the disk is full or the limit of 2 GB"); flush(); MessageBeep(MB_ICONERROR); return 0; }
  }
}
BOOL WINAPI DllMain(HMODULE m, DWORD why, void*) {
  if (why == DLL_PROCESS_ATTACH) {
    self_ = m; DisableThreadLibraryCalls(m); InitializeCriticalSection(&lock_);
    if (HANDLE h = CreateThread(0, 0, run, 0, 0, 0)) CloseHandle(h);
  } else if (why == DLL_PROCESS_DETACH && file_ != INVALID_HANDLE_VALUE && used_) {
    DWORD w; WriteFile(file_, ring_, used_, &w, 0);      // the process ends: only this thread is left
  }
  return TRUE;
}
