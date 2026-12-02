#ifndef _WASM_SIGNAL_H
#define _WASM_SIGNAL_H
typedef int sig_atomic_t;
#define SIGINT 2
#define SIG_DFL ((void (*)(int))0)
static inline void (*signal(int sig, void (*func)(int)))(int) { (void)sig; (void)func; return SIG_DFL; }
#endif
