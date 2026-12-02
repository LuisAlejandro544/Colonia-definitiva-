#ifndef _WASM_ERRNO_H
#define _WASM_ERRNO_H
extern int wasm_errno;
#define errno wasm_errno
#define ERANGE 34
#define EDOM 33
#define EINVAL 22
#endif
