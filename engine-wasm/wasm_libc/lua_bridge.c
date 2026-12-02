// lua_bridge.c — Abre únicamente las librerías seguras de Lua 5.5.1 (sin acceso a disco ni OS)
// y provee utilidades C limpias para el puente Rust <-> Lua 5.5.1.

#include "lua.h"
#include "lauxlib.h"
#include "lualib.h"

void rust_lua_open_safe_libs(lua_State *L) {
    static const luaL_Reg safe_libs[] = {
        {LUA_GNAME, luaopen_base},
        {LUA_COLIBNAME, luaopen_coroutine},
        {LUA_TABLIBNAME, luaopen_table},
        {LUA_STRLIBNAME, luaopen_string},
        {LUA_MATHLIBNAME, luaopen_math},
        {LUA_UTF8LIBNAME, luaopen_utf8},
        {NULL, NULL}
    };
    const luaL_Reg *lib;
    for (lib = safe_libs; lib->func; lib++) {
        luaL_requiref(L, lib->name, lib->func, 1);
        lua_pop(L, 1);
    }
}

const char *rust_lua_version_string(void) {
    return LUA_RELEASE;
}

int rust_lua_do_pcall(lua_State *L, int nargs, int nresults) {
    return lua_pcall(L, nargs, nresults, 0);
}

void rust_lua_pop(lua_State *L, int n) {
    lua_pop(L, n);
}
