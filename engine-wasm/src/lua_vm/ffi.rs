// lua_vm/ffi.rs — Declaraciones FFI seguras hacia la API C de Lua 5.5.1 y utilidades de pila.
// Encapsula los símbolos C compilados por `build.rs` y los helpers para leer argumentos
// y poblar tablas de Lua sin mezclar código de bajo nivel con la lógica del juego.

#![allow(non_snake_case)]

use std::ffi::CString;
use std::os::raw::{c_char, c_int};

/// Estructura opaca que representa una instancia `lua_State` de Lua 5.5.1 en C.
#[repr(C)]
pub struct lua_State {
    _private: [u8; 0],
}

pub type LuaCFunction = unsafe extern "C" fn(L: *mut lua_State) -> c_int;

pub const LUA_OK: c_int = 0;
pub const LUA_TFUNCTION: c_int = 6;

unsafe extern "C" {
    pub(super) fn luaL_newstate() -> *mut lua_State;
    pub(super) fn lua_close(L: *mut lua_State);
    pub(super) fn rust_lua_open_safe_libs(L: *mut lua_State);
    pub(super) fn rust_lua_version_string() -> *const c_char;
    pub(super) fn rust_lua_do_pcall(L: *mut lua_State, nargs: c_int, nresults: c_int) -> c_int;
    pub(super) fn rust_lua_pop(L: *mut lua_State, n: c_int);

    pub(super) fn luaL_loadbufferx(
        L: *mut lua_State,
        buff: *const c_char,
        sz: usize,
        name: *const c_char,
        mode: *const c_char,
    ) -> c_int;

    pub(super) fn lua_getglobal(L: *mut lua_State, name: *const c_char) -> c_int;
    pub(super) fn lua_setglobal(L: *mut lua_State, name: *const c_char);
    pub(super) fn lua_createtable(L: *mut lua_State, narr: c_int, nrec: c_int);
    pub(super) fn lua_setfield(L: *mut lua_State, idx: c_int, k: *const c_char);
    pub(super) fn lua_seti(L: *mut lua_State, idx: c_int, n: i64);

    pub(super) fn lua_pushnumber(L: *mut lua_State, n: f64);
    pub(super) fn lua_pushinteger(L: *mut lua_State, n: i64);
    pub(super) fn lua_pushstring(L: *mut lua_State, s: *const c_char) -> *const c_char;
    pub(super) fn lua_pushboolean(L: *mut lua_State, b: c_int);
    pub(super) fn lua_pushcclosure(L: *mut lua_State, f: LuaCFunction, n: c_int);

    pub(super) fn lua_tonumberx(L: *mut lua_State, idx: c_int, isnum: *mut c_int) -> f64;
    pub(super) fn lua_tointegerx(L: *mut lua_State, idx: c_int, isnum: *mut c_int) -> i64;
    pub(super) fn lua_tolstring(L: *mut lua_State, idx: c_int, len: *mut usize) -> *const c_char;
    pub(super) fn lua_type(L: *mut lua_State, idx: c_int) -> c_int;
    pub(super) fn lua_settop(L: *mut lua_State, idx: c_int);
}

/// Extrae una cadena UTF-8 desde el índice `idx` de la pila de Lua.
pub(super) unsafe fn get_str_arg(L: *mut lua_State, idx: c_int) -> String {
    let mut len: usize = 0;
    let p = unsafe { lua_tolstring(L, idx, &mut len) };
    if p.is_null() {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(p as *const u8, len) };
    String::from_utf8_lossy(slice).into_owned()
}

/// Inserta una clave-valor de tipo cadena en la tabla situada en la cima de la pila.
pub(super) unsafe fn set_kv_str(L: *mut lua_State, key: &str, val: &str) {
    let ck = CString::new(key).unwrap();
    let cv = CString::new(val).unwrap_or_else(|_| CString::new("").unwrap());
    unsafe {
        lua_pushstring(L, cv.as_ptr());
        lua_setfield(L, -2, ck.as_ptr());
    }
}

/// Inserta una clave-valor numérica flotante en la tabla situada en la cima de la pila.
pub(super) unsafe fn set_kv_num(L: *mut lua_State, key: &str, val: f64) {
    let ck = CString::new(key).unwrap();
    unsafe {
        lua_pushnumber(L, val);
        lua_setfield(L, -2, ck.as_ptr());
    }
}

/// Inserta una clave-valor entera en la tabla situada en la cima de la pila.
pub(super) unsafe fn set_kv_int(L: *mut lua_State, key: &str, val: i64) {
    let ck = CString::new(key).unwrap();
    unsafe {
        lua_pushinteger(L, val);
        lua_setfield(L, -2, ck.as_ptr());
    }
}

/// Inserta una clave-valor booleana en la tabla situada en la cima de la pila.
pub(super) unsafe fn set_kv_bool(L: *mut lua_State, key: &str, val: bool) {
    let ck = CString::new(key).unwrap();
    unsafe {
        lua_pushboolean(L, if val { 1 } else { 0 });
        lua_setfield(L, -2, ck.as_ptr());
    }
}
