#include "xll_abi.h"
#include "ricemath_energybasic.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>

typedef XLOPER12 *(*Udf)(double, double, double);
typedef int32_t (*Core)(double, double, double, double *, rm_energybasic_error_detail *);
typedef struct { const char *symbol; const char *name; const char *help; const char *shape; } Row;
static const Row rows[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "ENERGYBASIC." #id, help, #shape},
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, n, k, names, help) {"xll_" #fn "_u", "ENERGYBASIC." #id, help, "u" #n},
#include "udf_u_list.h"
#undef UDFU
};
static const char *signature(const char *shape) {
    static const char *const measured[] = {"", "", "QBBBB$", "QBBBBBB$", "QBBBBBBBB$", "QBBBBBBBBBB$", "QBBBBBBBBBBBB$", "QBBBBBBBBBBBBBB$"};
    if (shape[0] == 'u' && shape[1] >= '2' && shape[1] <= '7') { return measured[shape[1] - '0']; }
    static const char *const names[] = {"heatingdd", "heatingyear", "version", "scalar2", "scalar3", "scalar4", "scalar5", "scalar6", "scalar7", "fit", "hourly", "days", "netsteady", "nettimes", "netstep", "decayser", "binsen", "bindd", "regress", "vbfit", "months", "neutral", "stackfl", "rcseries", "twosim", "tbins", "fivestep", "fivedemand", "gains", "rcsteady", "rctimes", "rcstep"};
    static const char *const types[] = {"QBBB$", "QQQBBBBB$", "Q$", "QBB$", "QBBB$", "QBBBB$", "QBBBBB$", "QBBBBBB$", "QBBBBBBB$", "QQQ$", "QQB$", "QQBBB$", "QQBBB$", "QQ$", "QQBQBBB$", "QQQB$", "QQQBBB$", "QQQBB$", "QQQBB$", "QQQBBBB$", "QQBBB$", "QQBBBB$", "QQBBBB$", "QBBBBQQ$", "QQBQQQQ$", "QQBBQ$", "QQBBQ$", "QQBBQB$", "QBBBBBBB$", "QQQQBQ$", "QQQQ$", "QQQQBQBQ$"};
    for (size_t idx = 0; idx < sizeof names / sizeof names[0]; ++idx) { if (strcmp(shape, names[idx]) == 0) { return types[idx]; } }
    return "";
}
static unsigned seen[sizeof rows / sizeof rows[0]];
static int failures, freed, reject;
static void check(int ok, const char *what) {
    if (!ok) { (void)fprintf(stderr, "FAIL: %s\n", what); ++failures; }
}
static uint64_t bits(double value) {
    uint64_t result_bits = 0;
    memcpy(&result_bits, &value, sizeof result_bits); return result_bits;
}
static int equals(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != length) { return 0; }
    for (size_t idx = 0; idx < length; ++idx) {
        if (value->val.str[idx + 1] != (XCHAR)(unsigned char)text[idx]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
    if (fn == xlGetName && count == 0) {
        result->xltype = xltypeStr; result->val.str = module; return xlretSuccess;
    }
    if (fn == xlFree && count == 1) { ++freed; return xlretSuccess; }
    if (fn == xlCoerce && count >= 1 && args[0] != NULL) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { check(0, "callback function/count"); return 1; }
    for (size_t idx = 0; idx < sizeof rows / sizeof rows[0]; ++idx) {
        if (!equals(args[1], rows[idx].symbol)) { continue; }
        ++seen[idx];
        check(equals(args[2], signature(rows[idx].shape)) && equals(args[3], rows[idx].name), "registration type/name");
        check(equals(args[4], "") && equals(args[6], "ricemath energybasic"), "registration metadata");
        check(equals(args[9], rows[idx].help), "registration help");
        result->xltype = reject ? xltypeErr : xltypeNum;
        result->val.num = (double)(idx + 1); return xlretSuccess;
    }
    check(0, "unexpected registration"); return 1;
}
#include "replay.h" /* Compiled here so the existing gate checks the replay. */
#include "docs.h" /* Compiled here so the existing gate runs the documentation checks. */
#include "uncertain.h" /* Compiled here so the existing gate checks the _U functions. */
#include "invalid.h" /* Compiled here so the existing gate checks one invalid input per new range function. */
#include "heating.h" /* Heating replay and boundary checks. */
int main(int argc, char **argv) {
    WCHAR path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibraryW failed: %lu\n", GetLastError()); return 1; }
    typedef int (*Lifecycle)(void);
    typedef XLOPER12 *(*Info)(const XLOPER12 *);
    Lifecycle open_fn = NULL;
    Lifecycle close_fn = NULL;
    Info info = NULL;
    FARPROC address = GetProcAddress(dll, "xlAutoOpen");
    memcpy((void *)&open_fn, (const void *)&address, sizeof open_fn);
    address = GetProcAddress(dll, "xlAutoClose"); memcpy((void *)&close_fn, (const void *)&address, sizeof close_fn);
    address = GetProcAddress(dll, "xlAddInManagerInfo12"); memcpy((void *)&info, (const void *)&address, sizeof info);
    check(open_fn != NULL && close_fn != NULL && info != NULL, "lifecycle exports");
    if (open_fn == NULL || close_fn == NULL || info == NULL) { (void)FreeLibrary(dll); return 1; }
    check(open_fn() == 1 && freed == 1, "open and Excel-owned name freed");
    heating_check(dll);
    for (size_t idx = 0; idx < sizeof rows / sizeof rows[0]; ++idx) {
        check(seen[idx] == 1, "registered exactly once");
        if (idx >= 4) { continue; }
        Udf udf = NULL;
        address = GetProcAddress(dll, rows[idx].symbol); memcpy((void *)&udf, (const void *)&address, sizeof udf);
        check(udf != NULL, "UDF export");
        if (udf == NULL) { continue; }
        double expected = 0;
        const Core cores[] = {rm_energybasic_balance_point, rm_energybasic_degree_day_energy, rm_energybasic_ua_from_energy, rm_energybasic_hdd_mean};
        check(cores[idx](10, 20, 30, &expected, NULL) == 0, "core valid input");
        const XLOPER12 *actual = udf(10, 20, 30);
        check(actual != NULL && actual->xltype == xltypeNum &&
              bits(actual->val.num) == bits(expected), "equal C result bits");
        actual = udf(20, 10, -1);
        check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum, "invalid input #NUM!");
    }
    replay(dll, argc > 2 ? argv[2] : NULL);
    docs_check(dll);
    uncertain_check(dll);
    invalid_check(dll);
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(equals(info(&action), "ricemath energybasic"), "manager name");
    action.val.num = 2;
    const XLOPER12 *answer = info(&action);
    check(answer != NULL && answer->xltype == xltypeErr && answer->val.err == xlerrValue, "manager invalid action");
    reject = 1;
    check(open_fn() == 0 && freed == 2, "registration rejection and cleanup");
    check(close_fn() == 1, "close");
    check(FreeLibrary(dll) != 0, "unload");
    (void)printf("XLL: %u UDFs checked, %d failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
