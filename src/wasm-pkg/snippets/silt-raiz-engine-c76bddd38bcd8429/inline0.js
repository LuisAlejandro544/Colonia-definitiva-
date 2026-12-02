
export function wasm_lua_try_js(f, l, ud, jmp) {
  try {
    const fn = globalThis.__siltLuaCall;
    if (fn) {
      fn(f, l, ud);
    }
  } catch (e) {
    if (e && e.__luaJmp === jmp) {
      return;
    }
    throw e;
  }
}
export function wasm_lua_throw_js(jmp) {
  throw { __luaJmp: jmp };
}
