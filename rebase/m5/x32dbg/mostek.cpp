// Wtyczka x32dbg: wykonuje polecenia z lokalnego potoku \\.\pipe\dsf-x32dbg. Rozmawia z nią mcp_server.py.
// Zapytanie: 4 bajty długości i tekst "rodzaj argumenty". Odpowiedź: 4 bajty długości i tekst, na początku + (dobrze) albo - (błąd).
#include <windows.h>
#include <cstdio>
#include <cstdlib>
#include <string>
#include "_plugins.h"
#include "_dbgfunctions.h"

static const char* PIPE = "\\\\.\\pipe\\dsf-x32dbg";
static volatile bool koniec = false;
static HANDLE watek = nullptr;

static std::string f(const char* wzor, ...) {
  char b[4096]; va_list a; va_start(a, wzor); vsnprintf(b, sizeof b, wzor, a); va_end(a); return b;
}
static duint hex(const std::string& s) { return static_cast<duint>(strtoul(s.c_str(), nullptr, 16)); }

// x32dbg zglasza zatrzymanie takze na chwile przy kazdym trafieniu, ktore tylko loguje. Prawdziwa pauza trwa.
static bool dziala() {
  for (const ULONGLONG t = GetTickCount64(); GetTickCount64() - t < 100; SwitchToThread()) if (DbgIsRunning()) return true;
  return false;
}

static std::string stan() {
  const bool jest = DbgIsDebugging(), jedzie = jest && dziala();
  std::string o = f("+podlaczony=%d\ndziala=%d\npid=%lu\nwatek=%lu\n", jest, jedzie, jest ? DbgGetProcessId() : 0ul, jest ? DbgGetThreadId() : 0ul);
  if (jest && !jedzie) for (const char* r : {"eip", "eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp", "eflags"}) o += f("%s=%08X\n", r, DbgEval(r, nullptr));
  return o;
}

static std::string pamiec(duint adres, duint ile) {
  if (!ile || ile > 0x10000) return "-rozmiar od 1 do 65536";
  std::string b(ile, 0), o = "+";
  if (!DbgMemRead(adres, b.data(), ile)) return "-nie da sie odczytac tej pamieci";
  for (unsigned char c : b) o += f("%02x", c);
  return o;
}

static std::string asembler(duint adres, int ile) {
  std::string o = "+";
  for (int i = 0; i < ile; i++) {
    DISASM_INSTR d = {}; char nazwa[MAX_LABEL_SIZE] = "";
    DbgDisasmAt(adres, &d); if (d.instr_size <= 0) break;
    DbgGetLabelAt(adres, SEG_DEFAULT, nazwa);
    o += f("%08X\t%s\t%s\n", adres, d.instruction, nazwa); adres += d.instr_size;
  }
  return o;
}

static std::string breakpointy() {
  std::string o = "+";
  for (BPXTYPE typ : {bp_normal, bp_hardware, bp_memory}) {
    BPMAP m = {}; DbgGetBpList(typ, &m);
    for (int i = 0; i < m.count; i++) { const BRIDGEBP& b = m.bp[i];
      o += f("%08X\t%s\t%s\ttrafienia %u\tnazwa %s\twarunek %s\tlog %s\n", b.addr, typ == bp_normal ? "wykonanie" : typ == bp_memory ? "pamiec" : b.typeEx == hw_write ? "zapis" : b.typeEx == hw_access ? "odczyt_zapis" : "wykonanie sprzetowy",
             b.enabled ? "wlaczony" : "wylaczony", b.hitCount, b.name, b.breakCondition, b.logText); }
    if (m.count) BridgeFree(m.bp);
  }
  return o;
}

static std::string stos() {
  DBGCALLSTACK s = {}; DbgFunctions()->GetCallStack(&s); std::string o = "+";
  for (int i = 0; i < s.total && i < 64; i++) o += f("%08X\tz %08X\tdo %08X\t%s\n", s.entries[i].addr, s.entries[i].from, s.entries[i].to, s.entries[i].comment);
  if (s.total) BridgeFree(s.entries);
  return o;
}

static std::string odpowiedz(const std::string& q) {
  const size_t p = q.find(' '); const std::string k = q.substr(0, p), a = p == std::string::npos ? "" : q.substr(p + 1), b = a.substr(std::min(a.size(), a.find(' ') + 1));
  if (k == "stan") return stan();
  if (k == "cmd") return DbgCmdExecDirect(a.c_str()) ? "+" : "-x32dbg odrzucil polecenie: " + a;
  // polecenie pause czeka na ostatnio aktywny watek, a po podlaczeniu juz go nie ma
  if (k == "pauza") return DbgIsDebugging() && DebugBreakProcess(DbgGetProcessHandle()) ? "+" : "-nie udalo sie zatrzymac programu";
  if (k == "eval") { bool ok = false; const duint v = DbgEval(a.c_str(), &ok); return ok ? f("+%08X", v) : "-niezrozumiale wyrazenie: " + a; }
  if (k == "mem") return pamiec(hex(a), hex(b));
  if (k == "dis") return asembler(hex(a), static_cast<int>(hex(b)));
  if (k == "bp") return breakpointy();
  if (k == "stos") return stos();
  if (k == "log") { GuiLogRedirect(a.c_str()); return "+"; }
  return "-nieznane zapytanie: " + k;
}

static bool calosc(HANDLE h, void* b, DWORD n, bool pisz) {
  for (DWORD ile, i = 0; i < n; i += ile) if (!(pisz ? WriteFile(h, static_cast<char*>(b) + i, n - i, &ile, nullptr) : ReadFile(h, static_cast<char*>(b) + i, n - i, &ile, nullptr)) || !ile) return false;
  return true;
}

static DWORD WINAPI serwer(void*) {
  // pierwsza instancja i bez polaczen zdalnych: nikt sie pod potok nie podszyje, nic nie wychodzi do sieci
  HANDLE h = CreateNamedPipeA(PIPE, PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 16, 1 << 16, 0, nullptr);
  if (h == INVALID_HANDLE_VALUE) { GuiAddLogMessage("[dsf] potok zajety: drugi x32dbg jest juz otwarty, MCP rozmawia z tamtym\n"); return 1; }
  GuiAddLogMessage("[dsf] mostek MCP gotowy\n");
  while (!koniec) {
    if (!ConnectNamedPipe(h, nullptr) && GetLastError() != ERROR_PIPE_CONNECTED) { Sleep(50); continue; }
    DWORD n = 0;
    if (!koniec && calosc(h, &n, 4, false) && n && n < 65536) {
      std::string q(n, 0);
      if (calosc(h, q.data(), n, false)) { std::string o = odpowiedz(q); n = static_cast<DWORD>(o.size()); if (calosc(h, &n, 4, true) && calosc(h, o.data(), n, true)) FlushFileBuffers(h); }
    }
    DisconnectNamedPipe(h);
  }
  CloseHandle(h); return 0;
}

extern "C" __declspec(dllexport) bool pluginit(PLUG_INITSTRUCT* s) {
  s->sdkVersion = PLUG_SDKVERSION; s->pluginVersion = 1; strcpy(s->pluginName, "dsf_mcp"); return true;
}
extern "C" __declspec(dllexport) void plugsetup(PLUG_SETUPSTRUCT*) { watek = CreateThread(nullptr, 0, serwer, nullptr, 0, nullptr); }
extern "C" __declspec(dllexport) bool plugstop() {
  koniec = true; HANDLE h = CreateFileA(PIPE, GENERIC_READ | GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, 0, nullptr); // budzi ConnectNamedPipe
  if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
  if (watek) { WaitForSingleObject(watek, 2000); CloseHandle(watek); }
  return true;
}
