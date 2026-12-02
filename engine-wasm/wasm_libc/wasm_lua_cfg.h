#ifndef WASM_LUA_CFG_H
#define WASM_LUA_CFG_H

/* Trampolín de manejo de errores para Lua 5.5.1 en WebAssembly (sin setjmp/longjmp nativo).
   Permite que lua_pcall y errores de sintaxis Lua se capturen limpiamente sin abortar WASM. */
extern void wasm_lua_throw(void *jmp) __attribute__((noreturn));
extern void wasm_lua_try(void (*f)(void *, void *), void *L, void *ud, void *jmp);

#define LUAI_THROW(L, c) wasm_lua_throw((void *)(c))
#define LUAI_TRY(L, c, f, ud) wasm_lua_try((void (*)(void *, void *))(f), (void *)(L), (void *)(ud), (void *)(c))

/* En sandbox WASM no usamos readline ni señales POSIX */
#define lua_writestring(s, l) wasm_lua_write((s), (l))
#define lua_writeline() wasm_lua_write("\n", 1)
#define lua_writestringerror(s, p) wasm_lua_write_err((s), (p))

extern void wasm_lua_write(const char *s, unsigned long l);
extern void wasm_lua_write_err(const char *fmt, const char *p);

#endif
