// wasm_libc.c — Implementación C99 minimalista y autónoma para compilar Lua 5.5.1 en wasm32-unknown-unknown.
// Delega la memoria dinámica al asignador de Rust y las operaciones matemáticas f64 a libm de Rust.

#include <stddef.h>
#include <stdint.h>
#include <stdarg.h>
#include <limits.h>
#include "include/stdio.h"
#include "include/stdlib.h"
#include "include/string.h"
#include "include/ctype.h"
#include "include/errno.h"
#include "include/locale.h"
#include "include/math.h"
#include "include/time.h"

/* Funciones provistas por Rust */
extern void *rust_alloc(size_t size);
extern void *rust_realloc(void *ptr, size_t new_size);
extern void rust_free(void *ptr);
extern void rust_abort(void) __attribute__((noreturn));
extern void rust_lua_log(const char *s, size_t len);

extern double rust_f64_floor(double x);
extern double rust_f64_ceil(double x);
extern double rust_f64_trunc(double x);
extern double rust_f64_round(double x);
extern double rust_f64_sqrt(double x);
extern double rust_f64_pow(double x, double y);
extern double rust_f64_fmod(double x, double y);
extern double rust_f64_exp(double x);
extern double rust_f64_ln(double x);
extern double rust_f64_log2(double x);
extern double rust_f64_log10(double x);
extern double rust_f64_sin(double x);
extern double rust_f64_cos(double x);
extern double rust_f64_tan(double x);
extern double rust_f64_asin(double x);
extern double rust_f64_acos(double x);
extern double rust_f64_atan(double x);
extern double rust_f64_atan2(double y, double x);

int wasm_errno = 0;

static FILE _stdin_f = {0};
static FILE _stdout_f = {1};
static FILE _stderr_f = {2};
FILE *stdin = &_stdin_f;
FILE *stdout = &_stdout_f;
FILE *stderr = &_stderr_f;

void wasm_lua_write(const char *s, unsigned long l) {
    if (s && l > 0) rust_lua_log(s, (size_t)l);
}
void wasm_lua_write_err(const char *fmt, const char *p) {
    char buf[512];
    int n = snprintf(buf, sizeof(buf), fmt, p ? p : "");
    if (n > 0) rust_lua_log(buf, (size_t)n);
}

/* Memoria */
void *malloc(size_t size) { return rust_alloc(size == 0 ? 1 : size); }
void free(void *ptr) { if (ptr) rust_free(ptr); }
void *realloc(void *ptr, size_t size) {
    if (!ptr) return malloc(size);
    if (size == 0) { free(ptr); return NULL; }
    return rust_realloc(ptr, size);
}
void *calloc(size_t nmemb, size_t size) {
    size_t total = nmemb * size;
    void *p = malloc(total);
    if (p) memset(p, 0, total);
    return p;
}
void abort(void) { rust_abort(); }
void exit(int status) { (void)status; rust_abort(); }

/* Ctype */
int isalnum(int c) { return isalpha(c) || isdigit(c); }
int isalpha(int c) { return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z'); }
int iscntrl(int c) { return (c >= 0 && c < 0x20) || c == 0x7f; }
int isdigit(int c) { return c >= '0' && c <= '9'; }
int isgraph(int c) { return c > 0x20 && c < 0x7f; }
int islower(int c) { return c >= 'a' && c <= 'z'; }
int isprint(int c) { return c >= 0x20 && c < 0x7f; }
int ispunct(int c) { return isgraph(c) && !isalnum(c); }
int isspace(int c) { return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\v' || c == '\f'; }
int isupper(int c) { return c >= 'A' && c <= 'Z'; }
int isxdigit(int c) { return isdigit(c) || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F'); }
int tolower(int c) { return isupper(c) ? c + ('a' - 'A') : c; }
int toupper(int c) { return islower(c) ? c - ('a' - 'A') : c; }

/* String & Mem */
void *memcpy(void *dest, const void *src, size_t n) {
    unsigned char *d = (unsigned char *)dest;
    const unsigned char *s = (const unsigned char *)src;
    for (size_t i = 0; i < n; i++) d[i] = s[i];
    return dest;
}
void *memmove(void *dest, const void *src, size_t n) {
    unsigned char *d = (unsigned char *)dest;
    const unsigned char *s = (const unsigned char *)src;
    if (d < s) {
        for (size_t i = 0; i < n; i++) d[i] = s[i];
    } else if (d > s) {
        for (size_t i = n; i > 0; i--) d[i - 1] = s[i - 1];
    }
    return dest;
}
void *memset(void *s, int c, size_t n) {
    unsigned char *p = (unsigned char *)s;
    for (size_t i = 0; i < n; i++) p[i] = (unsigned char)c;
    return s;
}
int memcmp(const void *s1, const void *s2, size_t n) {
    const unsigned char *a = (const unsigned char *)s1;
    const unsigned char *b = (const unsigned char *)s2;
    for (size_t i = 0; i < n; i++) {
        if (a[i] != b[i]) return (int)a[i] - (int)b[i];
    }
    return 0;
}
void *memchr(const void *s, int c, size_t n) {
    const unsigned char *p = (const unsigned char *)s;
    for (size_t i = 0; i < n; i++) {
        if (p[i] == (unsigned char)c) return (void *)(p + i);
    }
    return NULL;
}
size_t strlen(const char *s) {
    size_t len = 0;
    while (s[len]) len++;
    return len;
}
int strcmp(const char *s1, const char *s2) {
    while (*s1 && (*s1 == *s2)) { s1++; s2++; }
    return *(const unsigned char *)s1 - *(const unsigned char *)s2;
}
int strncmp(const char *s1, const char *s2, size_t n) {
    for (size_t i = 0; i < n; i++) {
        if (s1[i] != s2[i] || s1[i] == 0) return (unsigned char)s1[i] - (unsigned char)s2[i];
    }
    return 0;
}
int strcoll(const char *s1, const char *s2) { return strcmp(s1, s2); }
char *strcpy(char *dest, const char *src) {
    char *d = dest;
    while ((*d++ = *src++));
    return dest;
}
char *strncpy(char *dest, const char *src, size_t n) {
    size_t i = 0;
    for (; i < n && src[i]; i++) dest[i] = src[i];
    for (; i < n; i++) dest[i] = '\0';
    return dest;
}
char *strcat(char *dest, const char *src) {
    char *d = dest + strlen(dest);
    while ((*d++ = *src++));
    return dest;
}
char *strchr(const char *s, int c) {
    while (*s) {
        if (*s == (char)c) return (char *)s;
        s++;
    }
    return (c == 0) ? (char *)s : NULL;
}
char *strrchr(const char *s, int c) {
    const char *last = NULL;
    while (*s) {
        if (*s == (char)c) last = s;
        s++;
    }
    return (c == 0) ? (char *)s : (char *)last;
}
char *strstr(const char *haystack, const char *needle) {
    if (!*needle) return (char *)haystack;
    size_t nlen = strlen(needle);
    while (*haystack) {
        if (*haystack == *needle && strncmp(haystack, needle, nlen) == 0) return (char *)haystack;
        haystack++;
    }
    return NULL;
}
size_t strspn(const char *s, const char *accept) {
    size_t n = 0;
    while (s[n] && strchr(accept, s[n])) n++;
    return n;
}
size_t strcspn(const char *s, const char *reject) {
    size_t n = 0;
    while (s[n] && !strchr(reject, s[n])) n++;
    return n;
}
char *strpbrk(const char *s, const char *accept) {
    while (*s) {
        if (strchr(accept, *s)) return (char *)s;
        s++;
    }
    return NULL;
}
char *strerror(int errnum) { (void)errnum; return (char *)"wasm-error"; }

/* Locale */
static struct lconv _lconv = { (char *)".", (char *)"", (char *)"" };
struct lconv *localeconv(void) { return &_lconv; }
char *setlocale(int category, const char *locale) {
    (void)category; (void)locale;
    return (char *)"C";
}

/* Math */
double fabs(double x) { return x < 0 ? -x : x; }
double floor(double x) { return rust_f64_floor(x); }
double ceil(double x) { return rust_f64_ceil(x); }
double trunc(double x) { return rust_f64_trunc(x); }
double round(double x) { return rust_f64_round(x); }
double sqrt(double x) { return rust_f64_sqrt(x); }
double pow(double x, double y) { return rust_f64_pow(x, y); }
double fmod(double x, double y) { return rust_f64_fmod(x, y); }
double exp(double x) { return rust_f64_exp(x); }
double log(double x) { return rust_f64_ln(x); }
double log2(double x) { return rust_f64_log2(x); }
double log10(double x) { return rust_f64_log10(x); }
double sin(double x) { return rust_f64_sin(x); }
double cos(double x) { return rust_f64_cos(x); }
double tan(double x) { return rust_f64_tan(x); }
double asin(double x) { return rust_f64_asin(x); }
double acos(double x) { return rust_f64_acos(x); }
double atan(double x) { return rust_f64_atan(x); }
double atan2(double y, double x) { return rust_f64_atan2(y, x); }
double frexp(double x, int *e) {
    if (x == 0.0) { *e = 0; return 0.0; }
    int neg = x < 0;
    double ax = neg ? -x : x;
    int exp2 = (int)floor(log2(ax)) + 1;
    double mant = ax / pow(2.0, (double)exp2);
    while (mant >= 1.0) { mant *= 0.5; exp2++; }
    while (mant < 0.5) { mant *= 2.0; exp2--; }
    *e = exp2;
    return neg ? -mant : mant;
}
double ldexp(double x, int e) { return x * pow(2.0, (double)e); }
double modf(double x, double *iptr) {
    double i = trunc(x);
    *iptr = i;
    return x - i;
}

/* Number parsing */
int abs(int j) { return j < 0 ? -j : j; }
long labs(long j) { return j < 0 ? -j : j; }

static int digit_val(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'z') return c - 'a' + 10;
    if (c >= 'A' && c <= 'Z') return c - 'A' + 10;
    return 99;
}

unsigned long long strtoull(const char *nptr, char **endptr, int base) {
    const char *s = nptr;
    while (isspace(*s)) s++;
    int neg = 0;
    if (*s == '-') { neg = 1; s++; }
    else if (*s == '+') s++;
    if ((base == 0 || base == 16) && s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
        base = 16; s += 2;
    } else if (base == 0 && s[0] == '0') {
        base = 8; s++;
    } else if (base == 0) {
        base = 10;
    }
    unsigned long long acc = 0;
    int any = 0;
    while (*s) {
        int d = digit_val(*s);
        if (d >= base) break;
        acc = acc * (unsigned long long)base + (unsigned long long)d;
        any = 1;
        s++;
    }
    if (endptr) *endptr = (char *)(any ? s : nptr);
    return neg ? (unsigned long long)(-(long long)acc) : acc;
}
long long strtoll(const char *nptr, char **endptr, int base) {
    const char *s = nptr;
    while (isspace(*s)) s++;
    int neg = 0;
    if (*s == '-') { neg = 1; s++; }
    else if (*s == '+') s++;
    char *ep = NULL;
    unsigned long long v = strtoull(s, &ep, base);
    if (ep == s) { if (endptr) *endptr = (char *)nptr; return 0; }
    if (endptr) *endptr = ep;
    return neg ? -(long long)v : (long long)v;
}
long strtol(const char *nptr, char **endptr, int base) { return (long)strtoll(nptr, endptr, base); }
unsigned long strtoul(const char *nptr, char **endptr, int base) { return (unsigned long)strtoull(nptr, endptr, base); }

double strtod(const char *nptr, char **endptr) {
    const char *s = nptr;
    while (isspace(*s)) s++;
    int neg = 0;
    if (*s == '-') { neg = 1; s++; }
    else if (*s == '+') s++;

    /* Hex float support (0x1.8p3) */
    if (s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
        const char *p = s + 2;
        double val = 0.0;
        int any = 0;
        while (isxdigit(*p)) { val = val * 16.0 + digit_val(*p); p++; any = 1; }
        if (*p == '.') {
            p++;
            double frac = 1.0 / 16.0;
            while (isxdigit(*p)) { val += digit_val(*p) * frac; frac /= 16.0; p++; any = 1; }
        }
        if (!any) { if (endptr) *endptr = (char *)nptr; return 0.0; }
        if (*p == 'p' || *p == 'P') {
            p++;
            int eneg = 0;
            if (*p == '-') { eneg = 1; p++; }
            else if (*p == '+') p++;
            int e = 0;
            while (isdigit(*p)) { e = e * 10 + (*p - '0'); p++; }
            val *= pow(2.0, (double)(eneg ? -e : e));
        }
        if (endptr) *endptr = (char *)p;
        return neg ? -val : val;
    }

    double val = 0.0;
    int any = 0;
    while (isdigit(*s)) { val = val * 10.0 + (*s - '0'); s++; any = 1; }
    if (*s == '.') {
        s++;
        double scale = 0.1;
        while (isdigit(*s)) { val += (*s - '0') * scale; scale *= 0.1; s++; any = 1; }
    }
    if (!any) {
        if (endptr) *endptr = (char *)nptr;
        return 0.0;
    }
    if (*s == 'e' || *s == 'E') {
        const char *ep = s + 1;
        int eneg = 0;
        if (*ep == '-') { eneg = 1; ep++; }
        else if (*ep == '+') ep++;
        if (isdigit(*ep)) {
            int e = 0;
            while (isdigit(*ep)) { e = e * 10 + (*ep - '0'); ep++; }
            val *= pow(10.0, (double)(eneg ? -e : e));
            s = ep;
        }
    }
    if (endptr) *endptr = (char *)s;
    return neg ? -val : val;
}
float strtof(const char *nptr, char **endptr) { return (float)strtod(nptr, endptr); }

/* QSort */
void qsort(void *base, size_t nmemb, size_t size, int (*compar)(const void *, const void *)) {
    unsigned char *b = (unsigned char *)base;
    if (nmemb < 2 || size == 0) return;
    for (size_t i = 1; i < nmemb; i++) {
        for (size_t j = i; j > 0 && compar(b + (j - 1) * size, b + j * size) > 0; j--) {
            unsigned char *p1 = b + (j - 1) * size;
            unsigned char *p2 = b + j * size;
            for (size_t k = 0; k < size; k++) {
                unsigned char tmp = p1[k]; p1[k] = p2[k]; p2[k] = tmp;
            }
        }
    }
}

/* Minimal vsnprintf / snprintf / sprintf */
struct fmt_buf {
    char *out;
    size_t cap;
    size_t pos;
};
static void fb_putc(struct fmt_buf *b, char c) {
    if (b->pos + 1 < b->cap && b->out) b->out[b->pos] = c;
    b->pos++;
}
static void fb_puts(struct fmt_buf *b, const char *s, int len) {
    for (int i = 0; i < len; i++) fb_putc(b, s[i]);
}
static void fb_uint(struct fmt_buf *b, unsigned long long v, int base, int upper, int width, char pad) {
    char tmp[64];
    int i = 0;
    const char *digits = upper ? "0123456789ABCDEF" : "0123456789abcdef";
    if (v == 0) tmp[i++] = '0';
    else while (v > 0) { tmp[i++] = digits[v % (unsigned)base]; v /= (unsigned)base; }
    for (int p = i; p < width; p++) fb_putc(b, pad);
    while (i > 0) fb_putc(b, tmp[--i]);
}
static void fb_double(struct fmt_buf *b, double v, int prec, int g_mode) {
    if (isnan(v)) { fb_puts(b, "nan", 3); return; }
    if (v < 0) { fb_putc(b, '-'); v = -v; }
    if (isinf(v)) { fb_puts(b, "inf", 3); return; }
    if (prec < 0) prec = 6;
    if (g_mode && v != 0.0 && (v >= 1e10 || v < 1e-4)) {
        int exp10 = (int)floor(log10(v));
        double m = v / pow(10.0, (double)exp10);
        fb_double(b, m, prec > 0 ? prec - 1 : 0, 0);
        fb_putc(b, 'e');
        if (exp10 < 0) { fb_putc(b, '-'); exp10 = -exp10; }
        else fb_putc(b, '+');
        if (exp10 < 10) fb_putc(b, '0');
        fb_uint(b, (unsigned long long)exp10, 10, 0, 0, '0');
        return;
    }
    double round_adj = 0.5;
    for (int i = 0; i < prec; i++) round_adj *= 0.1;
    v += round_adj;
    unsigned long long ipart = (unsigned long long)floor(v);
    double fpart = v - (double)ipart;
    fb_uint(b, ipart, 10, 0, 0, '0');
    if (prec > 0) {
        char fbuf[32];
        int flen = 0;
        for (int i = 0; i < prec && flen < 24; i++) {
            fpart *= 10.0;
            int d = (int)floor(fpart);
            if (d > 9) d = 9;
            fbuf[flen++] = (char)('0' + d);
            fpart -= (double)d;
        }
        if (g_mode) {
            while (flen > 0 && fbuf[flen - 1] == '0') flen--;
        }
        if (flen > 0) {
            fb_putc(b, '.');
            fb_puts(b, fbuf, flen);
        }
    }
}

int vsnprintf(char *str, size_t size, const char *format, va_list ap) {
    struct fmt_buf b = { str, size, 0 };
    const char *p = format;
    while (*p) {
        if (*p != '%') { fb_putc(&b, *p++); continue; }
        p++;
        char pad = ' ';
        int left_align = 0;
        while (*p == '0' || *p == '-' || *p == '+' || *p == ' ' || *p == '#') {
            if (*p == '0') pad = '0';
            if (*p == '-') left_align = 1;
            p++;
        }
        (void)left_align;
        int width = 0;
        if (*p == '*') { width = va_arg(ap, int); p++; }
        else while (isdigit(*p)) { width = width * 10 + (*p - '0'); p++; }
        int prec = -1;
        if (*p == '.') {
            p++;
            prec = 0;
            if (*p == '*') { prec = va_arg(ap, int); p++; }
            else while (isdigit(*p)) { prec = prec * 10 + (*p - '0'); p++; }
        }
        int is_long = 0;
        if (*p == 'l') { is_long = 1; p++; if (*p == 'l') { is_long = 2; p++; } }
        else if (*p == 'z' || *p == 't' || *p == 'j') { is_long = 2; p++; }

        char spec = *p ? *p++ : '\0';
        switch (spec) {
            case '%': fb_putc(&b, '%'); break;
            case 'c': fb_putc(&b, (char)va_arg(ap, int)); break;
            case 's': {
                const char *s = va_arg(ap, const char *);
                if (!s) s = "(null)";
                int len = (int)strlen(s);
                if (prec >= 0 && prec < len) len = prec;
                fb_puts(&b, s, len);
                break;
            }
            case 'd':
            case 'i': {
                long long v = (is_long == 2) ? va_arg(ap, long long) :
                              (is_long == 1) ? (long long)va_arg(ap, long) :
                                               (long long)va_arg(ap, int);
                if (v < 0) { fb_putc(&b, '-'); fb_uint(&b, (unsigned long long)(-v), 10, 0, width > 0 ? width - 1 : 0, pad); }
                else fb_uint(&b, (unsigned long long)v, 10, 0, width, pad);
                break;
            }
            case 'u':
            case 'x':
            case 'X':
            case 'o': {
                unsigned long long v = (is_long == 2) ? va_arg(ap, unsigned long long) :
                                       (is_long == 1) ? (unsigned long long)va_arg(ap, unsigned long) :
                                                        (unsigned long long)va_arg(ap, unsigned int);
                int base = (spec == 'u') ? 10 : (spec == 'o' ? 8 : 16);
                fb_uint(&b, v, base, spec == 'X', width, pad);
                break;
            }
            case 'p': {
                uintptr_t ptr = (uintptr_t)va_arg(ap, void *);
                fb_puts(&b, "0x", 2);
                fb_uint(&b, (unsigned long long)ptr, 16, 0, 0, '0');
                break;
            }
            case 'f':
            case 'F':
                fb_double(&b, va_arg(ap, double), prec, 0);
                break;
            case 'g':
            case 'G':
            case 'e':
            case 'E':
                fb_double(&b, va_arg(ap, double), prec < 0 ? 14 : prec, 1);
                break;
            default:
                fb_putc(&b, spec);
                break;
        }
    }
    if (b.cap > 0 && b.out) {
        size_t end = b.pos < b.cap ? b.pos : b.cap - 1;
        b.out[end] = '\0';
    }
    return (int)b.pos;
}

int snprintf(char *str, size_t size, const char *format, ...) {
    va_list ap;
    va_start(ap, format);
    int n = vsnprintf(str, size, format, ap);
    va_end(ap);
    return n;
}
int sprintf(char *str, const char *format, ...) {
    va_list ap;
    va_start(ap, format);
    int n = vsnprintf(str, 4096, format, ap);
    va_end(ap);
    return n;
}
int fprintf(FILE *stream, const char *format, ...) {
    (void)stream;
    char buf[512];
    va_list ap;
    va_start(ap, format);
    int n = vsnprintf(buf, sizeof(buf), format, ap);
    va_end(ap);
    if (n > 0) rust_lua_log(buf, (size_t)(n < 511 ? n : 511));
    return n;
}
int printf(const char *format, ...) {
    char buf[512];
    va_list ap;
    va_start(ap, format);
    int n = vsnprintf(buf, sizeof(buf), format, ap);
    va_end(ap);
    if (n > 0) rust_lua_log(buf, (size_t)(n < 511 ? n : 511));
    return n;
}

/* Stubs seguros de IO / OS en sandbox WASM */
int fflush(FILE *stream) { (void)stream; return 0; }
FILE *fopen(const char *p, const char *m) { (void)p; (void)m; return NULL; }
FILE *freopen(const char *p, const char *m, FILE *s) { (void)p; (void)m; (void)s; return NULL; }
int fclose(FILE *s) { (void)s; return 0; }
size_t fread(void *ptr, size_t size, size_t nmemb, FILE *s) { (void)ptr; (void)size; (void)nmemb; (void)s; return 0; }
size_t fwrite(const void *ptr, size_t size, size_t nmemb, FILE *s) {
    (void)s;
    if (ptr && size * nmemb > 0) rust_lua_log((const char *)ptr, size * nmemb);
    return nmemb;
}
int ferror(FILE *s) { (void)s; return 0; }
int feof(FILE *s) { (void)s; return 1; }
int getc(FILE *s) { (void)s; return EOF; }
int ungetc(int c, FILE *s) { (void)c; (void)s; return EOF; }
char *fgets(char *s, int size, FILE *st) { (void)s; (void)size; (void)st; return NULL; }
int remove(const char *p) { (void)p; return -1; }
int rename(const char *o, const char *n) { (void)o; (void)n; return -1; }
FILE *tmpfile(void) { return NULL; }
void clearerr(FILE *s) { (void)s; }
int fseek(FILE *s, long o, int w) { (void)s; (void)o; (void)w; return -1; }
long ftell(FILE *s) { (void)s; return -1; }
int setvbuf(FILE *s, char *b, int m, size_t sz) { (void)s; (void)b; (void)m; (void)sz; return 0; }
char *getenv(const char *n) { (void)n; return NULL; }
int system(const char *c) { (void)c; return -1; }

time_t time(time_t *tloc) { if (tloc) *tloc = 0; return 0; }
clock_t clock(void) { return 0; }
double difftime(time_t t1, time_t t0) { return (double)(t1 - t0); }
time_t mktime(struct tm *tm) { (void)tm; return 0; }
static struct tm _tm0 = {0};
struct tm *gmtime(const time_t *t) { (void)t; return &_tm0; }
struct tm *localtime(const time_t *t) { (void)t; return &_tm0; }
size_t strftime(char *s, size_t max, const char *f, const struct tm *tm) {
    (void)f; (void)tm;
    if (max > 0 && s) s[0] = '\0';
    return 0;
}
