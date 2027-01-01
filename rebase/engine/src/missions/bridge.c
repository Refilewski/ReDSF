/* The only place where Lua 5.1 and Rust meet. Two rules keep it safe:
 *   Lua reports an error with longjmp, which must not cross a Rust frame: everything that can fail
 *   runs here, under lua_cpcall, and Rust gets a number back.
 *   A panic must not cross a C frame: the two functions that Rust gives (redsf51_take, redsf51_query)
 *   catch their own, and never call Lua. */
#include <string.h>
#include "lua.h"
#include "lauxlib.h"
#include "lualib.h"

typedef char number_must_be_float[sizeof(lua_Number) == sizeof(float) ? 1 : -1];

/* The same numbers as Kind in lua.rs */
enum { NIL, BOOLEAN, NUMBER, STRING, OPEN, CLOSE, ERROR };
struct Arg { int kind; float number; const char *bytes; size_t length; };
/* One piece of an answer. Returns 0, or anything else when Rust could not take it */
extern int redsf51_take(void *out, int kind, float number, const char *bytes, size_t length);
/* The same order as Ask in world.rs. Numbers in, numbers out; returns how many, or -1 */
enum { CLOSEST, AT, INFO, EXITS, RAY };
extern int redsf51_query(const void *world, int ask, const float *in, float *out, int room);

static int query(lua_State *L) {
    const void *world = lua_touserdata(L, lua_upvalueindex(1));
    int ask = (int)lua_tonumber(L, lua_upvalueindex(2));
    float in[7], out[6] = {0};
    int i, n;
    for (i = 0; i < 7; ++i) in[i] = (float)lua_tonumber(L, i + 1);
    /* a road that is not a number is no road, not road 0 */
    if (ask != CLOSEST && ask != RAY && lua_type(L, 1) != LUA_TNUMBER) in[0] = -1;
    n = redsf51_query(world, ask, in, out, 6);
    if (n < 0) return luaL_error(L, "the world could not answer");
    if (ask == EXITS) {
        /* the number of them first; the buffer belongs to Lua, so it is freed also after an error */
        float *links = (float *)lua_newuserdata(L, (size_t)n * sizeof(float) + 1);
        memset(links, 0, (size_t)n * sizeof(float));
        if (n && redsf51_query(world, ask, in, links, n) != n) return luaL_error(L, "the exits of the road changed");
        lua_createtable(L, n / 2, 0);
        for (i = 0; i < n; i += 2) {
            lua_createtable(L, 0, 2);
            lua_pushnumber(L, links[i]);
            lua_setfield(L, -2, "roadIndex");
            lua_pushstring(L, links[i + 1] == 0 ? "Start" : "End");
            lua_setfield(L, -2, "roadEnd");
            lua_rawseti(L, -2, i / 2 + 1);
        }
        return 1;
    }
    for (i = 0; i < n; ++i) {
        if (ask == RAY && i == 0) lua_pushboolean(L, out[i] != 0);
        else lua_pushnumber(L, out[i]);
    }
    return n;
}

static int open(lua_State *L) {
    static const luaL_Reg libs[] = {{"", luaopen_base}, {"package", luaopen_package}, {"table", luaopen_table},
        {"string", luaopen_string}, {"math", luaopen_math}, {"debug", luaopen_debug}, {NULL, NULL}};
    static const char *const names[] = {"missionRoadClosest", "missionRoadAt", "missionRoadInfo", "missionRoadExits", "missionLineCheck"};
    /* nothing that reads files or loads libraries; module and package.seeall stay, the game's scripts need them */
    static const char *const shut[] = {"loadlib", "loadfile", "dofile", "require", NULL};
    void *world = lua_touserdata(L, 1);
    int i;
    for (i = 0; libs[i].name; ++i) {
        lua_pushcfunction(L, libs[i].func);
        lua_pushstring(L, libs[i].name);
        lua_call(L, 1, 0);
    }
    lua_getglobal(L, "package");
    lua_pushnil(L); lua_setfield(L, -2, "loadlib");
    lua_pushnil(L); lua_setfield(L, -2, "loaders");
    lua_pop(L, 1);
    for (i = 0; shut[i]; ++i) { lua_pushnil(L); lua_setglobal(L, shut[i]); }
    lua_newtable(L); lua_setglobal(L, "missionChunks");
    for (i = CLOSEST; i <= RAY; ++i) {
        lua_pushlightuserdata(L, world);
        lua_pushnumber(L, (float)i);
        lua_pushcclosure(L, query, 2);
        lua_setglobal(L, names[i]);
    }
    return 0;
}

static void give(lua_State *L, void *out, int kind, float number, const char *bytes, size_t length) {
    if (redsf51_take(out, kind, number, bytes, length)) luaL_error(L, "the answer could not be taken");
}

/* Lists only: 1..n. Anything else in an answer is a mistake of our own scripts and is said */
static void tell(lua_State *L, void *out, int i, int depth) {
    size_t n; int k; const char *s;
    switch (lua_type(L, i)) {
    case LUA_TNIL: give(L, out, NIL, 0, NULL, 0); break;
    case LUA_TBOOLEAN: give(L, out, BOOLEAN, (float)lua_toboolean(L, i), NULL, 0); break;
    case LUA_TNUMBER: give(L, out, NUMBER, (float)lua_tonumber(L, i), NULL, 0); break;
    case LUA_TSTRING: s = lua_tolstring(L, i, &n); give(L, out, STRING, 0, s, n); break;
    case LUA_TTABLE:
        if (depth > 8) luaL_error(L, "an answer nested too deeply");
        luaL_checkstack(L, 4, "answer");
        give(L, out, OPEN, 0, NULL, 0);
        n = lua_objlen(L, i);
        for (k = 1; k <= (int)n; ++k) { lua_rawgeti(L, i, k); tell(L, out, lua_gettop(L), depth + 1); lua_pop(L, 1); }
        give(L, out, CLOSE, 0, NULL, 0);
        break;
    default: luaL_error(L, "a %s in an answer", lua_typename(L, lua_type(L, i)));
    }
}

/* code: run it; otherwise call the global `name`. Its first result goes to Rust */
struct Job { const char *name; const char *code; size_t length; const struct Arg *args; int count; void *out; };
static int job(lua_State *L) {
    const struct Job *j = (const struct Job *)lua_touserdata(L, 1);
    int i;
    lua_settop(L, 0);
    if (j->code) {
        if (luaL_loadbuffer(L, j->code, j->length, j->name)) return lua_error(L);
    } else {
        lua_getglobal(L, j->name);
        if (!lua_isfunction(L, -1)) return luaL_error(L, "no function %s", j->name);
    }
    luaL_checkstack(L, j->count, "arguments");
    for (i = 0; i < j->count; ++i) {
        const struct Arg *a = j->args + i;
        switch (a->kind) {
        case BOOLEAN: lua_pushboolean(L, a->number != 0); break;
        case NUMBER: lua_pushnumber(L, a->number); break;
        case STRING: lua_pushlstring(L, a->bytes, a->length); break;
        default: lua_pushnil(L);
        }
    }
    lua_call(L, j->count, 1);
    tell(L, j->out, 1, 0);
    return 0;
}

struct Chunk { const char *key, *bytes; size_t length; };
static int keep(lua_State *L) {
    const struct Chunk *c = (const struct Chunk *)lua_touserdata(L, 1);
    lua_getglobal(L, "missionChunks");
    lua_pushlstring(L, c->bytes, c->length);
    lua_setfield(L, -2, c->key);
    return 0;
}

/* lua_cpcall leaves the message of an error on the stack; a string is read without allocating */
static int guarded(lua_State *L, lua_CFunction f, void *arg, void *out) {
    size_t n = 0; const char *s = NULL;
    int bad = lua_cpcall(L, f, arg);
    if (bad && out) {
        if (lua_type(L, -1) == LUA_TSTRING) s = lua_tolstring(L, -1, &n);
        redsf51_take(out, ERROR, 0, s, n);
    }
    lua_settop(L, 0);
    return bad;
}

lua_State *redsf51_open(void *world) {
    lua_State *L = luaL_newstate();
    if (L && guarded(L, open, world, NULL)) { lua_close(L); return NULL; }
    return L;
}
void redsf51_close(lua_State *L) { lua_close(L); }
int redsf51_keep(lua_State *L, const char *key, const char *bytes, size_t length, void *out) {
    struct Chunk c; c.key = key; c.bytes = bytes; c.length = length;
    return guarded(L, keep, &c, out);
}
int redsf51_run(lua_State *L, const char *name, const char *code, size_t length, const struct Arg *args, int count, void *out) {
    struct Job j; j.name = name; j.code = code; j.length = length; j.args = args; j.count = count; j.out = out;
    return guarded(L, job, &j, out);
}
