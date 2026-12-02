#ifndef _WASM_SETJMP_H
#define _WASM_SETJMP_H
typedef int jmp_buf[4];
#define setjmp(env) (0)
#define longjmp(env, val) ((void)0)
#endif
