// build.rs — Compila Lua 5.5.1 en C tanto para wasm32-unknown-unknown (con libc minimalista)
// como para compilación nativa (tests unitarios con cargo test).

use std::env;
use std::path::PathBuf;

fn main() {
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let lua_dir = PathBuf::from("vendor/lua-5.5.1");

    // Todos los módulos centrales de Lua 5.5.1 (sin CLI ni IO de disco inseguro)
    let lua_sources = [
        "lapi.c",
        "lauxlib.c",
        "lbaselib.c",
        "lcode.c",
        "lcorolib.c",
        "lctype.c",
        "ldblib.c",
        "ldebug.c",
        "ldo.c",
        "ldump.c",
        "lfunc.c",
        "lgc.c",
        "linit.c",
        "llex.c",
        "lmathlib.c",
        "lmem.c",
        "lobject.c",
        "lopcodes.c",
        "lparser.c",
        "lstate.c",
        "lstring.c",
        "lstrlib.c",
        "ltable.c",
        "ltablib.c",
        "ltm.c",
        "lundump.c",
        "lutf8lib.c",
        "lvm.c",
        "lzio.c",
    ];

    let mut build = cc::Build::new();
    build.include(&lua_dir);
    build.warnings(false);

    for src in &lua_sources {
        let p = lua_dir.join(src);
        println!("cargo:rerun-if-changed={}", p.display());
        build.file(p);
    }

    // Puente C seguro para abrir librerías seguras de Lua 5.5.1 y registrar constantes
    println!("cargo:rerun-if-changed=wasm_libc/lua_bridge.c");
    build.file("wasm_libc/lua_bridge.c");

    if target_arch == "wasm32" {
        build.compiler("clang");
        build.flag("--target=wasm32-unknown-unknown");
        build.flag("-std=c99");
        build.flag("-O2");
        build.flag("-ffreestanding");
        build.flag("-fno-builtin");
        build.include("wasm_libc/include");
        build.include("wasm_libc");
        build.flag("-include");
        build.flag("wasm_lua_cfg.h");
        build.define("LUA_WASM_SANDBOX", "1");

        println!("cargo:rerun-if-changed=wasm_libc/wasm_libc.c");
        println!("cargo:rerun-if-changed=wasm_libc/wasm_lua_cfg.h");
        build.file("wasm_libc/wasm_libc.c");
    } else {
        build.define("LUA_WASM_SANDBOX", "1");
    }

    build.compile("lua551");
}
