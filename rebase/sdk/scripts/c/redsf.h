/* ReDSF's functions for scripts in C and C++. What there is to read, change and hear of: mod.bat names
   clang --target=wasm32 -Os -nostdlib -Wl,--no-entry -o main.wasm main.c        (C++: clang++ ... -fno-exceptions -fno-rtti main.cpp)
   main.wasm belongs beside mod.txt. With the wasi-sdk the standard library works too, without files */
#ifndef REDSF_H
#define REDSF_H
#ifdef __cplusplus
#define REDSF_C extern "C"
#else
#define REDSF_C
#endif
#define REDSF_IN(name) REDSF_C __attribute__((import_module("redsf"), import_name(#name)))
#define REDSF_OUT(name) REDSF_C __attribute__((export_name(#name)))

REDSF_IN(get_number) double redsf_raw_number(const char *name, int len);                      /* NaN: nothing of that name */
REDSF_IN(get_text) int redsf_raw_text(const char *name, int len, char *to, int room);          /* its length, -1: nothing */
REDSF_IN(set) int redsf_raw_set(const char *name, int len, const char *values, int values_len); /* values: one in a line. 0: good */
REDSF_IN(log) void redsf_raw_log(const char *text, int len);
REDSF_IN(keep) int redsf_raw_keep(const char *name, int len, const char *value, int value_len);
REDSF_IN(kept) int redsf_raw_kept(const char *name, int len, char *to, int room);

static inline int redsf_len(const char *t) { int n = 0; while (t[n]) n++; return n; }
static inline double redsf_number(const char *name) { return redsf_raw_number(name, redsf_len(name)); }
static inline int redsf_text(const char *name, char *to, int room) { int n = redsf_raw_text(name, redsf_len(name), to, room - 1); to[n < 0 ? 0 : n < room - 1 ? n : room - 1] = 0; return n; }
static inline int redsf_set(const char *name, const char *values) { return redsf_raw_set(name, redsf_len(name), values, redsf_len(values)); }
static inline void redsf_log(const char *text) { redsf_raw_log(text, redsf_len(text)); }

/* Write those you need: REDSF_OUT(redsf_start) void redsf_start(void)   REDSF_OUT(redsf_step) void redsf_step(double dt)   REDSF_OUT(redsf_event) void redsf_event(int which) */
enum { REDSF_KEY = 0, REDSF_HIT = 1, REDSF_WRECK = 2, REDSF_REPAIRED = 3, REDSF_CAR = 4, REDSF_UP = 5, REDSF_DOWN = 6, REDSF_CHASE = 7, REDSF_ESCAPE = 8, REDSF_TOKEN = 9, REDSF_MONEY = 10, REDSF_AIR = 11, REDSF_LANDED = 12, REDSF_UI_BUTTON = 13, REDSF_UI_ROW = 14, REDSF_UI_CLOSED = 15, REDSF_UI_OVER = 16 };
#endif
