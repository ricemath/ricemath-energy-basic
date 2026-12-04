#include "xll_abi.h"
#include "ricemath_energybasic.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>

typedef int (WINAPI *Callback)(int, int, XLOPER12 **, XLOPER12 *);
typedef int32_t (*Scalar3)(double, double, double, double *, rm_energybasic_error_detail *);
static Callback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XCHAR manager[256];
static int Excel12v(int fn, XLOPER12 *value, int count, XLOPER12 **args) {
    return callback(fn, count, args, value);
}
static XLOPER12 *error_result(int32_t error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static XLOPER12 *scalar3(Scalar3 fn, double first, double second, double third) {
    double value = 0;
    int32_t status = fn(first, second, third, &value, NULL);
    if (status != RM_ENERGYBASIC_OK) {
        int32_t kind = rm_energybasic_error_kind(status);
        return error_result(kind == RM_ENERGYBASIC_INVALID_INPUT || kind == RM_ENERGYBASIC_NO_VALUE
                            ? xlerrNum : xlerrValue);
    }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double first, double second, double third); \
    XLOPER12 *xll_##fn(double first, double second, double third) { \
        return shape(rm_energybasic_##fn, first, second, third); \
    }
#include "udf_list.h"
#undef UDF

typedef struct { const char *procedure; const char *name; const char *help; } Registration;
static const Registration registrations[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "ENERGYBASIC." #id, help},
#include "udf_list.h"
#undef UDF
};
static int text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t length = strlen(source);
    if (length > 255) { return 0; }
    buffer[0] = (XCHAR)length;
    for (size_t idx = 0; idx < length; ++idx) { buffer[idx + 1] = (XCHAR)(unsigned char)source[idx]; }
    value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
static int register_row(const Registration *row, XLOPER12 *module) {
    const char *strings[] = {row->procedure, "QBBB$", row->name, "a,b,c", "",
                            "ricemath energybasic", "", "", row->help};
    XLOPER12 values[10] = {0};
    XLOPER12 *args[10];
    XLOPER12 answer = {0};
    XCHAR buffers[9][256];
    args[0] = module;
    for (size_t idx = 0; idx < 9; ++idx) {
        if (!text(&values[idx + 1], buffers[idx], strings[idx])) { return 0; }
        if (idx == 4) { values[idx + 1].xltype = xltypeNum; values[idx + 1].val.num = 1; }
        args[idx + 1] = &values[idx + 1];
    }
    return Excel12v(xlfRegister, &answer, 10, args) == xlretSuccess && answer.xltype == xltypeNum;
}
__declspec(dllexport) int xlAutoOpen(void);
int xlAutoOpen(void) {
    HMODULE host = GetModuleHandleW(NULL);
    FARPROC address = host == NULL ? NULL : GetProcAddress(host, "MdCallBack12");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = (module.xltype & ~(uint32_t)xlbitXLFree) == xltypeStr;
    for (size_t idx = 0; ok && idx < sizeof registrations / sizeof registrations[0]; ++idx) {
        ok = register_row(&registrations[idx], &module);
    }
    XLOPER12 *args[] = {&module};
    if (Excel12v(xlFree, NULL, 1, args) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int xlAutoClose(void);
int xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) {
        return error_result(xlerrValue);
    }
    if (!text(&result, manager, "ricemath energybasic")) { return error_result(xlerrValue); }
    return &result;
}
