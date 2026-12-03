// wasm_runtime.rs — Soporte de bajo nivel para Lua 5.5.1 en wasm32-unknown-unknown.
// Provee el asignador de memoria C -> Rust, el trampolín de excepciones JS (`LUAI_TRY`/`LUAI_THROW`),
// el puente de logs y las funciones matemáticas `libm` sin dependencias del sistema operativo.

use std::alloc::{alloc, dealloc, realloc, Layout};
use std::os::raw::c_void;
use wasm_bindgen::prelude::*;

use crate::lua_vm::push_lua_log;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = "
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
")]
extern "C" {
    fn wasm_lua_try_js(f: usize, l: usize, ud: usize, jmp: usize);
    fn wasm_lua_throw_js(jmp: usize);
}

/// Ejecuta una función protegida de Lua capturando saltos largos vía JavaScript en wasm32.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_lua_try(
    f: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    l: *mut c_void,
    ud: *mut c_void,
    jmp: *mut c_void,
) {
    if let Some(func) = f {
        wasm_lua_try_js(func as usize, l as usize, ud as usize, jmp as usize);
    }
}

/// Lanza un salto largo protegido de Lua mediante excepción JS controlada.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_lua_throw(jmp: *mut c_void) -> ! {
    wasm_lua_throw_js(jmp as usize);
    unreachable!()
}

/// Invoca el puntero de función protegido pasado desde JS por `__siltLuaCall`.
#[wasm_bindgen]
pub fn wasm_call_lua_pfunc(f: usize, l: usize, ud: usize) {
    if f != 0 {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            unsafe { std::mem::transmute(f) };
        unsafe { func(l as *mut c_void, ud as *mut c_void) };
    }
}

const ALLOC_HEADER: usize = 16;

/// Asignador de memoria C para Lua 5.5.1 respaldado por el asignador global de Rust.
///
/// # Safety
/// El llamador debe respetar las invariantes de asignación C estándar y liberar el puntero devuelto mediante `rust_free` o `rust_realloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_alloc(size: usize) -> *mut u8 {
    let total = size.max(1) + ALLOC_HEADER;
    let layout = Layout::from_size_align(total, 16).unwrap();
    let ptr = unsafe { alloc(layout) };
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        *(ptr as *mut usize) = total;
        ptr.add(ALLOC_HEADER)
    }
}

/// Libera un bloque asignado previamente con `rust_alloc` o `rust_realloc`.
///
/// # Safety
/// Si `ptr` no es nulo, debe haber sido devuelto por `rust_alloc` o `rust_realloc` y no haberse liberado antes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let base = ptr.sub(ALLOC_HEADER);
        let total = *(base as *const usize);
        let layout = Layout::from_size_align(total, 16).unwrap();
        dealloc(base, layout);
    }
}

/// Redimensiona un bloque de memoria C conservando la cabecera de tamaño.
///
/// # Safety
/// Si `ptr` no es nulo, debe provenir de `rust_alloc` o `rust_realloc` y seguir siendo válido.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    if ptr.is_null() {
        return unsafe { rust_alloc(new_size) };
    }
    unsafe {
        let base = ptr.sub(ALLOC_HEADER);
        let old_total = *(base as *const usize);
        let new_total = new_size.max(1) + ALLOC_HEADER;
        let old_layout = Layout::from_size_align(old_total, 16).unwrap();
        let new_base = realloc(base, old_layout, new_total);
        if new_base.is_null() {
            return std::ptr::null_mut();
        }
        *(new_base as *mut usize) = new_total;
        new_base.add(ALLOC_HEADER)
    }
}

/// Aborta de forma controlada si Lua C dispara una condición irrecuperable.
///
/// # Safety
/// Solo debe invocarse desde código C de Lua cuando no es posible continuar la ejecución.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_abort() -> ! {
    panic!("Lua abort en sandbox WASM");
}

/// Recibe cadenas impresas desde C/Lua y las reenvía a la consola del editor Lua.
///
/// # Safety
/// Si `s` no es nulo y `len > 0`, `s` debe apuntar a al menos `len` bytes válidos y legibles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_lua_log(s: *const u8, len: usize) {
    if s.is_null() || len == 0 {
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts(s, len) };
    let txt = String::from_utf8_lossy(slice).trim().to_string();
    if !txt.is_empty() {
        push_lua_log(txt);
    }
}

// Funciones matemáticas puras vía `libm` (evita recursión con `wasm_libc.c`).
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_floor(x: f64) -> f64 { libm::floor(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_ceil(x: f64) -> f64 { libm::ceil(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_trunc(x: f64) -> f64 { libm::trunc(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_round(x: f64) -> f64 { libm::round(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_sqrt(x: f64) -> f64 { libm::sqrt(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_pow(x: f64, y: f64) -> f64 { libm::pow(x, y) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_fmod(x: f64, y: f64) -> f64 { libm::fmod(x, y) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_exp(x: f64) -> f64 { libm::exp(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_ln(x: f64) -> f64 { libm::log(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_log2(x: f64) -> f64 { libm::log2(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_log10(x: f64) -> f64 { libm::log10(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_sin(x: f64) -> f64 { libm::sin(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_cos(x: f64) -> f64 { libm::cos(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_tan(x: f64) -> f64 { libm::tan(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_asin(x: f64) -> f64 { libm::asin(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_acos(x: f64) -> f64 { libm::acos(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_atan(x: f64) -> f64 { libm::atan(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_atan2(y: f64, x: f64) -> f64 { libm::atan2(y, x) }
