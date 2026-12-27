// A plugin of x32dbg: it does what comes through the local pipe \\.\pipe\dsf-x32dbg. mcp_server.py talks to it.
// Question: 4 bytes of length and a text "kind arguments". Answer: 4 bytes of length and a text that starts with + (good) or - (error).
#include <windows.h>
#include <cstdio>
#include <cstdlib>
#include <algorithm>
#include <string>
#include <vector>
#include <tlhelp32.h>
#include "_plugins.h"
#include "_dbgfunctions.h"

static const char* PIPE = "\\\\.\\pipe\\dsf-x32dbg";
static volatile bool over = false;
static HANDLE thread = nullptr;
static volatile DWORD game = 0;  // the process attached last

static std::string f(const char* form, ...) {
  char b[4096]; va_list a; va_start(a, form); vsnprintf(b, sizeof b, form, a); va_end(a); return b;
}
static duint hex(const std::string& s) { return static_cast<duint>(strtoul(s.c_str(), nullptr, 16)); }

// x32dbg reports a stop also for a moment at every hit that only logs. A real pause lasts.
static bool runs() {
  for (const ULONGLONG t = GetTickCount64(); GetTickCount64() - t < 100; SwitchToThread()) if (DbgIsRunning()) return true;
  return false;
}

static std::string state() {
  const bool is = DbgIsDebugging(), goes = is && runs();
  std::string o = f("+attached=%d\nrunning=%d\npid=%lu\nthread=%lu\n", is, goes, is ? DbgGetProcessId() : 0ul, is ? DbgGetThreadId() : 0ul);
  if (is && !goes) for (const char* r : {"eip", "eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp", "eflags"}) o += f("%s=%08X\n", r, DbgEval(r, nullptr));
  return o;
}

static std::string memory(duint at, duint count) {
  if (!count || count > 0x10000) return "-size from 1 to 65536";
  std::string b(count, 0), o = "+";
  if (!DbgMemRead(at, b.data(), count)) return "-this memory cannot be read";
  for (unsigned char c : b) o += f("%02x", c);
  return o;
}

static std::string disasm(duint at, int count) {
  std::string o = "+";
  for (int i = 0; i < count; i++) {
    DISASM_INSTR d = {}; char name[MAX_LABEL_SIZE] = "";
    DbgDisasmAt(at, &d); if (d.instr_size <= 0) break;
    DbgGetLabelAt(at, SEG_DEFAULT, name);
    o += f("%08X\t%s\t%s\n", at, d.instruction, name); at += d.instr_size;
  }
  return o;
}

static std::string breakpoints() {
  std::string o = "+";
  for (BPXTYPE kind : {bp_normal, bp_hardware, bp_memory}) {
    BPMAP m = {}; DbgGetBpList(kind, &m);
    for (int i = 0; i < m.count; i++) { const BRIDGEBP& b = m.bp[i];
      o += f("%08X\t%s\t%s\thits %u\tname %s\tcondition %s\tlog %s\n", b.addr, kind == bp_normal ? "execute" : kind == bp_memory ? "memory" : b.typeEx == hw_write ? "write" : b.typeEx == hw_access ? "access" : "execute hardware",
             b.enabled ? "enabled" : "disabled", b.hitCount, b.name, b.breakCondition, b.logText); }
    if (m.count) BridgeFree(m.bp);
  }
  return o;
}

static std::string stack() {
  DBGCALLSTACK s = {}; DbgFunctions()->GetCallStack(&s); std::string o = "+";
  for (int i = 0; i < s.total && i < 64; i++) o += f("%08X\tfrom %08X\tto %08X\t%s\n", s.entries[i].addr, s.entries[i].from, s.entries[i].to, s.entries[i].comment);
  if (s.total) BridgeFree(s.entries);
  return o;
}

// x32dbg closed in the middle of a step over a breakpoint leaves all other threads of the game suspended (about 1 time in 4 when it is hit all the time)
// and the game stands still. When most of its threads wait like that, let them go.
static void letGo(DWORD pid) {
  HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0); THREADENTRY32 t = {sizeof t}; std::vector<HANDLE> held; size_t all = 0;
  for (BOOL more = Thread32First(s, &t); more; more = Thread32Next(s, &t)) {
    HANDLE h = t.th32OwnerProcessID == pid ? OpenThread(THREAD_SUSPEND_RESUME, FALSE, t.th32ThreadID) : nullptr; if (!h) continue;
    const DWORD n = SuspendThread(h); if (n != DWORD(-1)) ResumeThread(h);
    all++; if (n && n != DWORD(-1)) held.push_back(h); else CloseHandle(h);
  }
  for (HANDLE h : held) { if (held.size() * 2 > all) ResumeThread(h); CloseHandle(h); }
  CloseHandle(s);
}

static std::string answer(const std::string& q) {
  if (DbgIsDebugging()) game = DbgGetProcessId();
  const size_t p = q.find(' '); const std::string k = q.substr(0, p), a = p == std::string::npos ? "" : q.substr(p + 1), b = a.substr(std::min(a.size(), a.find(' ') + 1));
  if (k == "state") return state();
  if (k == "cmd") return DbgCmdExecDirect(a.c_str()) ? "+" : "-x32dbg refused the command: " + a;
  // the command pause waits for the last active thread, which is gone after attaching
  if (k == "pause") return DbgIsDebugging() && DebugBreakProcess(DbgGetProcessHandle()) ? "+" : "-the program could not be stopped";
  if (k == "eval") { bool ok = false; const duint v = DbgEval(a.c_str(), &ok); return ok ? f("+%08X", v) : "-this expression is not understood: " + a; }
  if (k == "mem") return memory(hex(a), hex(b));
  if (k == "dis") return disasm(hex(a), static_cast<int>(hex(b)));
  if (k == "bp") return breakpoints();
  if (k == "stack") return stack();
  if (k == "log") { GuiLogRedirect(a.c_str()); return "+"; }
  return "-unknown question: " + k;
}

static bool whole(HANDLE h, void* b, DWORD n, bool write) {
  for (DWORD count, i = 0; i < n; i += count) if (!(write ? WriteFile(h, static_cast<char*>(b) + i, n - i, &count, nullptr) : ReadFile(h, static_cast<char*>(b) + i, n - i, &count, nullptr)) || !count) return false;
  return true;
}

static DWORD WINAPI serve(void*) {
  // the first instance and no remote connections: nobody can pretend to be this pipe, nothing goes to the network
  HANDLE h = CreateNamedPipeA(PIPE, PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 16, 1 << 16, 0, nullptr);
  if (h == INVALID_HANDLE_VALUE) { GuiAddLogMessage("[dsf] the pipe is taken: another x32dbg is open, MCP talks to that one\n"); return 1; }
  GuiAddLogMessage("[dsf] the MCP bridge is ready\n");
  while (!over) {
    if (!ConnectNamedPipe(h, nullptr) && GetLastError() != ERROR_PIPE_CONNECTED) { Sleep(50); continue; }
    DWORD n = 0;
    if (!over && whole(h, &n, 4, false) && n && n < 65536) {
      std::string q(n, 0);
      if (whole(h, q.data(), n, false)) { std::string o = answer(q); n = static_cast<DWORD>(o.size()); if (whole(h, &n, 4, true) && whole(h, o.data(), n, true)) FlushFileBuffers(h); }
    }
    DisconnectNamedPipe(h);
  }
  CloseHandle(h); return 0;
}

extern "C" __declspec(dllexport) bool pluginit(PLUG_INITSTRUCT* s) {
  s->sdkVersion = PLUG_SDKVERSION; s->pluginVersion = 1; strcpy(s->pluginName, "dsf_mcp"); return true;
}
extern "C" __declspec(dllexport) void plugsetup(PLUG_SETUPSTRUCT*) { thread = CreateThread(nullptr, 0, serve, nullptr, 0, nullptr); }
extern "C" __declspec(dllexport) bool plugstop() {
  over = true; HANDLE h = CreateFileA(PIPE, GENERIC_READ | GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, 0, nullptr); // wakes ConnectNamedPipe
  if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
  if (thread) { WaitForSingleObject(thread, 2000); CloseHandle(thread); }
  if (game && !DbgIsDebugging()) letGo(game);
  return true;
}
