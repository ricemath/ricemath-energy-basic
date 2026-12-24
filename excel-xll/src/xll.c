#include "xll_abi.h"
#include "ricemath_energybasic.h"
#include "ricemath_energybasic_uncertain.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <minwindef.h>
#include <libloaderapi.h>

typedef int (WINAPI *Callback)(int, int, XLOPER12 **, XLOPER12 *);
static Callback callback;
static _Thread_local XLOPER12 result, result_cells[3];
static _Thread_local XCHAR manager[256];
static int Excel12v(int fn, XLOPER12 *value, int count, XLOPER12 **args) {
    return callback(fn, count, args, value);
}
static XLOPER12 *error_result(int32_t error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static XLOPER12 *finish(int32_t status, const double *values, size_t count) {
    if (status != RM_ENERGYBASIC_OK) {
        int32_t kind = rm_energybasic_error_kind(status);
        return error_result(kind == RM_ENERGYBASIC_INVALID_INPUT || kind == RM_ENERGYBASIC_NO_VALUE ? xlerrNum : xlerrValue);
    }
    if (count == 1) { result.xltype = xltypeNum; result.val.num = values[0]; return &result; }
    for (size_t idx = 0; idx < count; ++idx) { result_cells[idx].xltype = xltypeNum; result_cells[idx].val.num = values[idx]; }
    result.xltype = xltypeMulti; result.val.array.lparray = result_cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
typedef int32_t (*Scalar2)(double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *scalar2(Scalar2 fn, double a, double b) {
    double value = 0; int32_t status = fn(a, b, &value, NULL); return finish(status, &value, 1);
}
#define define_scalar2(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b); \
    XLOPER12 *xll_##fn(double a, double b) { return scalar2(rm_energybasic_##fn, a, b); }
#define type_scalar2 "QBB$"
typedef int32_t (*Scalar3)(double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *scalar3(Scalar3 fn, double a, double b, double c) {
    double value = 0; int32_t status = fn(a, b, c, &value, NULL); return finish(status, &value, 1);
}
#define define_scalar3(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b, double c); \
    XLOPER12 *xll_##fn(double a, double b, double c) { return scalar3(rm_energybasic_##fn, a, b, c); }
#define type_scalar3 "QBBB$"
typedef int32_t (*Scalar4)(double, double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *scalar4(Scalar4 fn, double a, double b, double c, double d) {
    double value = 0; int32_t status = fn(a, b, c, d, &value, NULL); return finish(status, &value, 1);
}
#define define_scalar4(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b, double c, double d); \
    XLOPER12 *xll_##fn(double a, double b, double c, double d) { return scalar4(rm_energybasic_##fn, a, b, c, d); }
#define type_scalar4 "QBBBB$"
typedef int32_t (*Scalar5)(double, double, double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *scalar5(Scalar5 fn, double a, double b, double c, double d, double e) {
    double value = 0; int32_t status = fn(a, b, c, d, e, &value, NULL); return finish(status, &value, 1);
}
#define define_scalar5(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b, double c, double d, double e); \
    XLOPER12 *xll_##fn(double a, double b, double c, double d, double e) { return scalar5(rm_energybasic_##fn, a, b, c, d, e); }
#define type_scalar5 "QBBBBB$"
typedef int32_t (*Scalar6)(double, double, double, double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *scalar6(Scalar6 fn, double a, double b, double c, double d, double e, double f) {
    double value = 0; int32_t status = fn(a, b, c, d, e, f, &value, NULL); return finish(status, &value, 1);
}
#define define_scalar6(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b, double c, double d, double e, double f); \
    XLOPER12 *xll_##fn(double a, double b, double c, double d, double e, double f) { return scalar6(rm_energybasic_##fn, a, b, c, d, e, f); }
#define type_scalar6 "QBBBBBB$"
typedef int32_t (*Scalar7)(double, double, double, double, double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *scalar7(Scalar7 fn, double a, double b, double c, double d, double e, double f, double g) {
    double value = 0; int32_t status = fn(a, b, c, d, e, f, g, &value, NULL); return finish(status, &value, 1);
}
#define define_scalar7(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double a, double b, double c, double d, double e, double f, double g); \
    XLOPER12 *xll_##fn(double a, double b, double c, double d, double e, double f, double g) { return scalar7(rm_energybasic_##fn, a, b, c, d, e, f, g); }
#define type_scalar7 "QBBBBBBB$"

/* Coerced cells are copied in row order before Excel-owned storage is freed. */
typedef struct { double *data; size_t length; int32_t columns; } Slice;
static int slice(const XLOPER12 *input, Slice *out) {
    if (input == NULL) { return 0; }
    XLOPER12 value = {0}; XLOPER12 target = {.val.err = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 source = *input;
    XLOPER12 *args[] = {&source, &target};
    if (Excel12v(xlCoerce, &value, 2, args) != xlretSuccess) { return 0; }
    int ok = (value.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti && value.val.array.rows >= 0 && value.val.array.columns > 0;
    size_t count = ok ? (size_t)value.val.array.rows * (size_t)value.val.array.columns : 0;
    ok = ok && count <= SIZE_MAX / sizeof(double) && (count == 0 || value.val.array.lparray != NULL);
    out->data = ok ? malloc((count == 0 ? 1 : count) * sizeof(double)) : NULL;
    ok = ok && out->data != NULL;
    out->length = count; out->columns = ok ? value.val.array.columns : 0;
    for (size_t idx = 0; ok && idx < count; ++idx) {
        XLOPER12 cell = value.val.array.lparray[idx];
        ok = cell.xltype == xltypeNum || cell.xltype == xltypeInt;
        out->data[idx] = cell.xltype == xltypeInt ? (double)cell.val.err : cell.val.num;
    }
    if ((value.xltype & xlbitXLFree) != 0) { XLOPER12 *owned[] = {&value}; (void)Excel12v(xlFree, NULL, 1, owned); }
    return ok;
}

typedef int32_t (*Core_fit)(const double *, size_t, const double *, size_t, rm_energybasic_fit_result *, rm_energybasic_error_detail *);
static XLOPER12 *fit(Core_fit fn, const XLOPER12 *dp, const XLOPER12 *q) {
    Slice left = {0}; Slice right = {0}; rm_energybasic_fit_result fit = {0};
    int32_t status = RM_ENERGYBASIC_INVALID_INPUT;
    if (slice(dp, &left) && slice(q, &right)) { status = fn(left.data, left.length, right.data, right.length, &fit, NULL); }
    free(left.data); free(right.data); const double values[] = {fit.c, fit.n, fit.r_squared}; return finish(status, values, 3);
}
#define define_fit(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *dp, const XLOPER12 *q); \
    XLOPER12 *xll_##fn(const XLOPER12 *dp, const XLOPER12 *q) { return fit(rm_energybasic_##fn, dp, q); }
#define type_fit "QQQ$"
typedef int32_t (*Core_hourly)(const double *, size_t, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *hourly(Core_hourly fn, const XLOPER12 *temps, double base) {
    Slice values = {0}; double out = 0; int32_t status = RM_ENERGYBASIC_INVALID_INPUT;
    if (slice(temps, &values)) { status = fn(values.data, values.length, base, &out, NULL); }
    free(values.data); return finish(status, &out, 1);
}
#define define_hourly(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *temps, double base); \
    XLOPER12 *xll_##fn(const XLOPER12 *temps, double base) { return hourly(rm_energybasic_##fn, temps, base); }
#define type_hourly "QQB$"
typedef int32_t (*Core_days)(const double *, size_t, double, int32_t, int32_t, double *, rm_energybasic_error_detail *);
static XLOPER12 *daily_sum(Core_days fn, const XLOPER12 *days, double base, double kind, double method) {
    Slice values = {0}; double out = 0; int32_t status = RM_ENERGYBASIC_INVALID_INPUT;
    if (slice(days, &values) && values.columns == 2 && (kind == 0 || kind == 1) && (method == 0 || method == 1 || method == 2)) {
        status = fn(values.data, values.length / 2, base, (int32_t)kind, (int32_t)method, &out, NULL);
    }
    free(values.data); return finish(status, &out, 1);
}
#define define_days(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *days, double base, double kind, double method); \
    XLOPER12 *xll_##fn(const XLOPER12 *days, double base, double kind, double method) { return daily_sum(rm_energybasic_##fn, days, base, kind, method); }
#define type_days "QQBBB$"

static int network(const XLOPER12 *input, Slice *values, rm_energybasic_two_node *net) {
    if (!slice(input, values) || values->length != 5) { return 0; }
    *net = (rm_energybasic_two_node){values->data[0], values->data[1], values->data[2], values->data[3], values->data[4]}; return 1;
}
typedef int32_t (*Core_netsteady)(const rm_energybasic_two_node *, double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *netsteady(Core_netsteady fn, const XLOPER12 *input, double t_out, double q_air, double q_mass) {
    Slice values = {0}; Slice initial = {0}; rm_energybasic_two_node net = {0}; double out[2] = {0};
    int32_t status = RM_ENERGYBASIC_INVALID_INPUT;
    if (network(input, &values, &net)) { status = fn(&net, t_out, q_air, q_mass, out, NULL); }
    free(values.data); free(initial.data); return finish(status, out, 2);
}
#define define_netsteady(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *input, double t_out, double q_air, double q_mass); \
    XLOPER12 *xll_##fn(const XLOPER12 *input, double t_out, double q_air, double q_mass) { return netsteady(rm_energybasic_##fn, input, t_out, q_air, q_mass); }
#define type_netsteady "QQBBB$"
typedef int32_t (*Core_nettimes)(const rm_energybasic_two_node *, double *, rm_energybasic_error_detail *);
static XLOPER12 *nettimes(Core_nettimes fn, const XLOPER12 *input) {
    Slice values = {0}; Slice initial = {0}; rm_energybasic_two_node net = {0}; double out[2] = {0};
    int32_t status = RM_ENERGYBASIC_INVALID_INPUT;
    if (network(input, &values, &net)) { status = fn(&net, out, NULL); }
    free(values.data); free(initial.data); return finish(status, out, 2);
}
#define define_nettimes(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *input); \
    XLOPER12 *xll_##fn(const XLOPER12 *input) { return nettimes(rm_energybasic_##fn, input); }
#define type_nettimes "QQ$"
typedef int32_t (*Core_netstep)(const rm_energybasic_two_node *, double, const double *, double, double, double, double *, rm_energybasic_error_detail *);
static XLOPER12 *netstep(Core_netstep fn, const XLOPER12 *input, double dt, const XLOPER12 *state, double t_out, double q_air, double q_mass) {
    Slice values = {0}; Slice initial = {0}; rm_energybasic_two_node net = {0}; double out[2] = {0};
    int32_t status = RM_ENERGYBASIC_INVALID_INPUT;
    if (network(input, &values, &net) && slice(state, &initial) && initial.length == 2) { status = fn(&net, dt, initial.data, t_out, q_air, q_mass, out, NULL); }
    free(values.data); free(initial.data); return finish(status, out, 2);
}
#define define_netstep(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *input, double dt, const XLOPER12 *state, double t_out, double q_air, double q_mass); \
    XLOPER12 *xll_##fn(const XLOPER12 *input, double dt, const XLOPER12 *state, double t_out, double q_air, double q_mass) { return netstep(rm_energybasic_##fn, input, dt, state, t_out, q_air, q_mass); }
#define type_netstep "QQBQBBB$"
#define UDF(fn, id, shape, help) define_##shape(fn)
#include "udf_list.h"
#undef UDF

/* _U functions: n inputs, then n standard deviations; the result is rows of value, std_dev, note. */
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_energybasic_error_detail *);
static _Thread_local XLOPER12 u_cells[9];
static _Thread_local XCHAR u_text[3][256];
static void note_text(XCHAR *buffer, int32_t note, const char *names) {
    char line[256]; size_t at = 0;
    const char *source = rm_energybasic_note_text(note);
    if ((note & 255) == 1) { source = "near_limit"; }
    at = strlen(source); if (at > 120) { at = 120; }
    memcpy(line, source, at);
    int32_t position = (note >> 8) - 1;
    if ((note & 255) == 1 && position >= 0) {
        const char *name = names;
        for (int32_t skip = 0; skip < position && name != NULL; ++skip) { name = strchr(name, ','); if (name != NULL) { ++name; } }
        if (name != NULL && at + 3 < 200) {
            line[at++] = ':'; line[at++] = ' ';
            for (; *name != '\0' && *name != ',' && at < 250; ++name) { line[at++] = *name; }
        }
    }
    buffer[0] = (XCHAR)at;
    for (size_t idx = 0; idx < at; ++idx) { buffer[idx + 1] = (XCHAR)(unsigned char)line[idx]; }
}
static void fill_row(size_t row, double value, double spread, int32_t note, const char *names) {
    XLOPER12 *cells = &u_cells[row * 3];
    int unavailable = (note & 255) == 2;
    cells[0].xltype = unavailable ? xltypeErr : xltypeNum;
    cells[1].xltype = unavailable ? xltypeErr : xltypeNum;
    if (unavailable) { cells[0].val.err = xlerrNA; cells[1].val.err = xlerrNA; }
    else { cells[0].val.num = value; cells[1].val.num = spread; }
    cells[2].xltype = xltypeStr; cells[2].val.str = u_text[row];
    if (note == 0) { u_text[row][0] = 0; } else { note_text(u_text[row], note, names); }
}
static XLOPER12 *propagated(Propagate fn, size_t n, size_t k, const char *names, const double *input) {
    double value[3] = {0}; double spread[3] = {0}; int32_t note[3] = {0};
    int32_t status = fn(input, input + n, NULL, value, spread, note, NULL, NULL);
    if (status != RM_ENERGYBASIC_OK) {
        int32_t kind = rm_energybasic_error_kind(status);
        return error_result(kind == RM_ENERGYBASIC_INVALID_INPUT || kind == RM_ENERGYBASIC_NO_VALUE ? xlerrNum : xlerrValue);
    }
    for (size_t row = 0; row < k; ++row) { fill_row(row, value[row], spread[row], note[row], names); }
    result.xltype = xltypeMulti; result.val.array.lparray = u_cells;
    result.val.array.rows = (int32_t)k; result.val.array.columns = 3; return &result;
}
#define define_u2(fn, k, names) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3); \
    XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3) { const double input[4] = {a0, a1, a2, a3}; return propagated(rm_energybasic_##fn##_propagate, 2, k, names, input); }
#define type_u2 "QBBBB$"
#define define_u3(fn, k, names) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5); \
    XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5) { const double input[6] = {a0, a1, a2, a3, a4, a5}; return propagated(rm_energybasic_##fn##_propagate, 3, k, names, input); }
#define type_u3 "QBBBBBB$"
#define define_u4(fn, k, names) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7); \
    XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7) { const double input[8] = {a0, a1, a2, a3, a4, a5, a6, a7}; return propagated(rm_energybasic_##fn##_propagate, 4, k, names, input); }
#define type_u4 "QBBBBBBBB$"
#define define_u5(fn, k, names) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9); \
    XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9) { const double input[10] = {a0, a1, a2, a3, a4, a5, a6, a7, a8, a9}; return propagated(rm_energybasic_##fn##_propagate, 5, k, names, input); }
#define type_u5 "QBBBBBBBBBB$"
#define define_u6(fn, k, names) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9, double a10, double a11); \
    XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9, double a10, double a11) { const double input[12] = {a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11}; return propagated(rm_energybasic_##fn##_propagate, 6, k, names, input); }
#define type_u6 "QBBBBBBBBBBBB$"
#define define_u7(fn, k, names) \
    __declspec(dllexport) XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9, double a10, double a11, double a12, double a13); \
    XLOPER12 *xll_##fn##_u(double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8, double a9, double a10, double a11, double a12, double a13) { const double input[14] = {a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13}; return propagated(rm_energybasic_##fn##_propagate, 7, k, names, input); }
#define type_u7 "QBBBBBBBBBBBBBB$"
#define UDFU(fn, id, n, k, names, help) define_u##n(fn, k, names)
#include "udf_u_list.h"
#undef UDFU

typedef struct { const char *procedure; const char *name; const char *help; const char *type; } Registration;
static const Registration registrations[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "ENERGYBASIC." #id, help, type_##shape},
#include "udf_list.h"
#undef UDF
#define UDFU(fn, id, n, k, names, help) {"xll_" #fn "_u", "ENERGYBASIC." #id, help, type_u##n},
#include "udf_u_list.h"
#undef UDFU
};
static int text(XLOPER12 *value, XCHAR *buffer, const char *source) {
    size_t length = strlen(source);
    if (length > 255) { return 0; }
    buffer[0] = (XCHAR)length;
    for (size_t idx = 0; idx < length; ++idx) { buffer[idx + 1] = (XCHAR)(unsigned char)source[idx]; }
    value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
static int register_row(const Registration *row, XLOPER12 *module) {
    const char *strings[] = {row->procedure, row->type, row->name, "", "",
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
