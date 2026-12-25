#ifndef ENERGYBASIC_XLL_ABI_H
#define ENERGYBASIC_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
/* 64-bit Windows only: the static assertions below reject any other layout. */
/* Own interface declarations; no Microsoft SDK header is used.
 * The value union occupies 24 bytes (including unused reference storage).
 * xltype follows at byte 24; 8-byte alignment rounds 28 bytes up to 32. */
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t boolean;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
} XLOPER12;
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256, xltypeInt = 2048,
       xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrNA = 7, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
#endif
