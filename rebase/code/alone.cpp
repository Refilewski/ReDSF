// The 32-bit program in which alone.py calls functions of Driver.exe. The game does not run: alone.py has put its memory here at its own addresses before this program begins.
// It takes orders from its input and answers on its output, both in whole words:
//   1, function, eax ecx edx ebx esi edi, how many arguments, the arguments, how many pieces to write, each (address, bytes, the bytes), how many to read, each (address, bytes)
//      answer: code of the exception or 0, where it happened, eax, edx, whether there is a number on the x87 stack, that number (8 bytes), the pieces that were read
//   2, the thread's own memory of the game (fs:[0x2C]), its 64 slots, how it counts (control words of x87 and SSE): used during the calls that follow; no answer
// At its start it tells: where the free memory for arguments lies, and its size.
#include <windows.h>
#include <float.h>
#include <intrin.h>
#include <string.h>
#include <vector>
using u32 = unsigned; using u16 = unsigned short; using u8 = unsigned char;

static HANDLE in, out; static std::vector<u8> told;
static void flush() { for (size_t at = 0; at < told.size();) { DWORD n = 0; if (!WriteFile(out, &told[at], DWORD(told.size() - at), &n, 0)) ExitProcess(0); at += n; } told.clear(); }
static void tell(const void* p, size_t n) { told.insert(told.end(), (const u8*)p, (const u8*)p + n); if (told.size() > 1 << 16) flush(); }
static void tell(u32 v) { tell(&v, 4); }

static u8 had[1 << 16]; static DWORD fill, at;
static void take(void* to, u32 n) {
    for (u8* p = (u8*)to; n;) {
        if (at == fill) { DWORD waits = 0; if (!PeekNamedPipe(in, 0, 0, 0, &waits, 0) || !waits) flush(); at = 0; if (!ReadFile(in, had, sizeof had, &fill, 0) || !fill) { flush(); ExitProcess(0); } }
        u32 k = n < fill - at ? n : fill - at; memcpy(p, had + at, k); p += k; at += k; n -= k;
    }
}
static u32 word() { u32 v; take(&v, 4); return v; }

// One call at a time, so all of it lies in fixed places: no register is needed to find it
static struct { u32 eax, ecx, edx, ebx, esi, edi; } first; static u32 function, many, answer, second, kept; static const u32* given;
static struct { u32 control, state, tags, rest[4]; } x87; static double number;
static u32 thread, slots[64], counts[2] = {0x007F, 0x1F80}; static bool threads;   // 0x007F: 24 bits, the way Direct3D 9 leaves the processor

// The arguments on the stack, the registers, the call. The stack is put right from `kept`, so it does not matter who clears it
static __declspec(naked) void go() {
    __asm {
        push ebp
        push ebx
        push esi
        push edi
        mov kept, esp
        mov edx, given
        mov ecx, many
    more:
        test ecx, ecx
        jz ready
        dec ecx
        push dword ptr [edx + ecx * 4]
        jmp more
    ready:
        mov eax, first.eax
        mov ecx, first.ecx
        mov edx, first.edx
        mov ebx, first.ebx
        mov esi, first.esi
        mov edi, first.edi
        call function
        mov answer, eax
        mov second, edx
        mov esp, kept
        pop edi
        pop esi
        pop ebx
        pop ebp
        ret
    }
}

static u32 where;
static int fell(EXCEPTION_POINTERS* e) { where = u32(e->ExceptionRecord->ExceptionAddress); return EXCEPTION_EXECUTE_HANDLER; }
static u32 called() {
    u32 bad = 0; void* own = (void*)__readfsdword(0x2C); u32 mine[64]; u16 set = u16(counts[0]); where = answer = second = 0;
    if (threads) { for (int i = 0; i < 64; i++) mine[i] = __readfsdword(0xE10 + 4 * i), __writefsdword(0xE10 + 4 * i, slots[i]); __writefsdword(0x2C, thread); }
    __asm fninit
    __asm fldcw set
    _mm_setcsr(counts[1]);
    __try { go(); } __except (fell(GetExceptionInformation())) { bad = GetExceptionCode(); }
    __asm fnstenv x87
    u32 top = x87.state >> 11 & 7; bool has = !bad && (x87.tags >> 2 * top & 3) != 3; number = 0;
    if (has) __asm fstp number
    _fpreset(); _mm_setcsr(0x1F80);
    if (threads) { __writefsdword(0x2C, u32(own)); for (int i = 0; i < 64; i++) __writefsdword(0xE10 + 4 * i, mine[i]); }
    tell(bad); tell(where); tell(answer); tell(second); tell(has); tell(&number, 8); return bad;
}

int main() {
    in = GetStdHandle(STD_INPUT_HANDLE); out = GetStdHandle(STD_OUTPUT_HANDLE); SetErrorMode(SEM_NOGPFAULTERRORBOX | SEM_FAILCRITICALERRORS);
    const u32 room = 1 << 20; void* free = VirtualAlloc(0, room, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE); tell(u32(free)); tell(room); flush();
    std::vector<u32> args, parts;
    for (;;) switch (word()) {
        case 1: {
            function = word(); take(&first, sizeof first); args.resize(many = word()); if (many) take(args.data(), 4 * many); given = args.data();
            for (u32 n = word(); n--;) { u32 to = word(), size = word(); take((void*)to, size); }
            parts.resize(2 * word()); if (parts.size()) take(parts.data(), u32(4 * parts.size()));
            called(); for (size_t i = 0; i < parts.size(); i += 2) tell((void*)parts[i], parts[i + 1]);
            break;
        }
        case 2: thread = word(); take(slots, sizeof slots); take(counts, sizeof counts); threads = true; break;
        default: return 1;
    }
}
