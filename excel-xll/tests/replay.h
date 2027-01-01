/* Included by harness.c so the existing gate checks the replay too. */
#include <stdlib.h>
#include <inttypes.h>
#include <errno.h>

typedef struct { double *data; size_t length; } Values;
static XLOPER12 matrix(const double *data, size_t count, int32_t columns, XLOPER12 *cells) {
    for (size_t idx = 0; idx < count; ++idx) { cells[idx].xltype = xltypeNum; cells[idx].val.num = data[idx]; }
    XLOPER12 value = {.val.array = {cells, (int32_t)(count / (size_t)columns), columns}, .xltype = xltypeMulti};
    return value;
}
static const XLOPER12 *invoke_scalar2(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double); Function function = NULL;
    if (length != 2) { return NULL; }
    memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1]);
}
static const XLOPER12 *invoke_scalar3(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double); Function function = NULL;
    if (length != 3) { return NULL; }
    memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2]);
}
static const XLOPER12 *invoke_scalar4(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double, double); Function function = NULL;
    if (length != 4) { return NULL; }
    memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3]);
}
static const XLOPER12 *invoke_scalar5(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double, double, double); Function function = NULL;
    if (length != 5) { return NULL; }
    memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4]);
}
static const XLOPER12 *invoke_scalar6(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double, double, double, double); Function function = NULL;
    if (length != 6) { return NULL; }
    memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5]);
}
static const XLOPER12 *invoke_scalar7(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double, double, double, double, double); Function function = NULL;
    if (length != 7) { return NULL; }
    memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
}
static const XLOPER12 *invoke_fit(FARPROC address, const double *a, size_t length) {
    static _Thread_local XLOPER12 cells[2048]; static _Thread_local XLOPER12 more[2048]; (void)length;
    size_t first = (size_t)a[0];
    static _Thread_local XLOPER12 left; left = matrix(a + 2, first, 1, cells);
    static _Thread_local XLOPER12 right; right = matrix(a + 2 + first, (size_t)a[1], 1, more);
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *);
    Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(&left, &right);
}
static const XLOPER12 *invoke_hourly(FARPROC address, const double *a, size_t length) {
    static _Thread_local XLOPER12 cells[2048]; static _Thread_local XLOPER12 left; left = matrix(a + 1, length - 1, 1, cells);
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double);
    Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(&left, a[0]);
}
static const XLOPER12 *invoke_days(FARPROC address, const double *a, size_t length) {
    static _Thread_local XLOPER12 cells[2048]; static _Thread_local XLOPER12 left; left = matrix(a + 3, length - 3, 2, cells);
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, double);
    Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(&left, a[0], a[1], a[2]);
}
static const XLOPER12 *invoke_network(FARPROC address, const double *a, size_t length) {
    static _Thread_local XLOPER12 cells[5]; static _Thread_local XLOPER12 state_cells[2]; static _Thread_local XLOPER12 net; net = matrix(a, 5, 5, cells);
    if (length == 5) {
        typedef XLOPER12 *(*Function)(const XLOPER12 *);
        Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(&net);
    }
    if (length == 8) {
        typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, double);
        Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(&net, a[5], a[6], a[7]);
    }
    static _Thread_local XLOPER12 state; state = matrix(a + 6, 2, 2, state_cells);
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, const XLOPER12 *, double, double, double);
    Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(&net, a[5], &state, a[8], a[9], a[10]);
}
#define invoke_netsteady invoke_network
#define invoke_nettimes invoke_network
#define invoke_netstep invoke_network
/* Flat replay layouts of the range functions: scalars, then each range as a count and its cells. */
#define PICK(T, address) T function = NULL; memcpy((void *)&function, (const void *)&(address), sizeof function)
static _Thread_local XLOPER12 pool[6][2048]; static _Thread_local XLOPER12 holder[6];
static const XLOPER12 *range(size_t slot, const double *data, size_t count, int32_t columns) {
    holder[slot] = matrix(data, count, columns, pool[slot]); return &holder[slot];
}
static int next_list(const double *a, size_t length, size_t *at, const double **data, size_t *count, size_t width) {
    if (*at >= length || !(a[*at] >= 0 && a[*at] <= 2048)) { return 0; }
    *count = (size_t)a[*at] * width; ++*at;
    if (*count > length - *at) { return 0; }
    *data = a + *at; *at += *count; return 1;
}
static const XLOPER12 *invoke_decayser(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, double); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0; size_t at = 1;
    if (length < 1 || !next_list(a, length, &at, &x, &nx, 1) || !next_list(a, length, &at, &y, &ny, 1)) { return NULL; }
    return function(range(0, x, nx, 1), range(1, y, ny, 1), a[0]);
}
/* Two ranges after k leading scalars: binsen (3), bindd and regress (2), vbfit (4). */
static int two_lists(const double *a, size_t length, size_t lead, const double **x, size_t *nx, const double **y, size_t *ny) {
    size_t at = lead;
    return length >= lead && next_list(a, length, &at, x, nx, 1) && next_list(a, length, &at, y, ny, 1);
}
static const XLOPER12 *invoke_binsen(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, double, double, double); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0;
    if (!two_lists(a, length, 3, &x, &nx, &y, &ny)) { return NULL; }
    return function(range(0, x, nx, 1), range(1, y, ny, 1), a[0], a[1], a[2]);
}
static const XLOPER12 *invoke_bindd(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, double, double); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0;
    if (!two_lists(a, length, 2, &x, &nx, &y, &ny)) { return NULL; }
    return function(range(0, x, nx, 1), range(1, y, ny, 1), a[0], a[1]);
}
#define invoke_regress invoke_bindd
static const XLOPER12 *invoke_vbfit(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, double, double, double, double); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0;
    if (!two_lists(a, length, 4, &x, &nx, &y, &ny)) { return NULL; }
    return function(range(0, x, nx, 1), range(1, y, ny, 1), a[0], a[1], a[2], a[3]);
}
static const XLOPER12 *invoke_months(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, double); PICK(Function, address);
    const double *x = NULL; size_t nx = 0; size_t at = 3;
    if (length < 3 || !next_list(a, length, &at, &x, &nx, 2)) { return NULL; }
    return function(range(0, x, nx, 2), a[0], a[1], a[2]);
}
static const XLOPER12 *invoke_neutral(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, double, double); PICK(Function, address);
    const double *x = NULL; size_t nx = 0; size_t at = 4;
    if (length < 4 || !next_list(a, length, &at, &x, &nx, 3)) { return NULL; }
    return function(range(0, x, nx, 3), a[0], a[1], a[2], a[3]);
}
#define invoke_stackfl invoke_neutral
static const XLOPER12 *invoke_rcseries(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double, double, const XLOPER12 *, const XLOPER12 *); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0;
    if (!two_lists(a, length, 4, &x, &nx, &y, &ny)) { return NULL; }
    return function(a[0], a[1], a[2], a[3], range(0, x, nx, 1), range(1, y, ny, 1));
}
static const XLOPER12 *invoke_twosim(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; const double *z = NULL; size_t nx = 0; size_t ny = 0; size_t nz = 0; size_t at = 8;
    if (length < 8 || !next_list(a, length, &at, &x, &nx, 1) || !next_list(a, length, &at, &y, &ny, 1) || !next_list(a, length, &at, &z, &nz, 1)) { return NULL; }
    return function(range(0, a, 5, 5), a[5], range(1, a + 6, 2, 2), range(2, x, nx, 1), range(3, y, ny, 1), range(4, z, nz, 1));
}
static const XLOPER12 *invoke_tbins(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, const XLOPER12 *); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0;
    if (!two_lists(a, length, 2, &x, &nx, &y, &ny)) { return NULL; }
    return function(range(0, x, nx, 1), a[0], a[1], range(1, y, ny, 1));
}
static const XLOPER12 *invoke_fivestep(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, const XLOPER12 *); PICK(Function, address);
    if (length != 13) { return NULL; }
    return function(range(0, a, 6, 6), a[6], a[7], range(1, a + 8, 5, 5));
}
static const XLOPER12 *invoke_fivedemand(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, double, double, const XLOPER12 *, double); PICK(Function, address);
    if (length != 14) { return NULL; }
    return function(range(0, a, 6, 6), a[6], a[7], range(1, a + 8, 5, 5), a[13]);
}
static const XLOPER12 *invoke_gains(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double, double, double, double, double); PICK(Function, address);
    if (length != 7) { return NULL; }
    return function(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
}
/* Network layout: n, capacitance, outside conductance, n by n matrix, then the rest per function. */
static int rc_layout(const double *a, size_t length, size_t extra, size_t *n) {
    if (length < 1 || !(a[0] >= 1 && a[0] <= 8)) { return 0; }
    *n = (size_t)a[0]; return length == 1 + *n * (*n + 2) + extra;
}
static const XLOPER12 *invoke_rcsteady(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, const XLOPER12 *); PICK(Function, address);
    size_t n = 0; if (length < 1 || !(a[0] >= 1 && a[0] <= 8)) { return NULL; } n = (size_t)a[0];
    if (length != 1 + n * n + 3 * n + 1) { return NULL; }
    return function(range(0, a + 1, n, 1), range(1, a + 1 + n, n, 1), range(2, a + 1 + 2 * n, n * n, (int32_t)n), a[1 + 2 * n + n * n], range(3, a + 2 + 2 * n + n * n, n, 1));
}
static const XLOPER12 *invoke_rctimes(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *); PICK(Function, address);
    size_t n = 0; if (!rc_layout(a, length, 0, &n)) { return NULL; }
    return function(range(0, a + 1, n, 1), range(1, a + 1 + n, n, 1), range(2, a + 1 + 2 * n, n * n, (int32_t)n));
}
static const XLOPER12 *invoke_rcstep(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, const XLOPER12 *, double, const XLOPER12 *); PICK(Function, address);
    size_t n = 0; if (length < 1 || !(a[0] >= 1 && a[0] <= 8)) { return NULL; } n = (size_t)a[0];
    if (length != 1 + n * n + 4 * n + 2) { return NULL; }
    const double *tail = a + 1 + 2 * n + n * n;
    return function(range(0, a + 1, n, 1), range(1, a + 1 + n, n, 1), range(2, a + 1 + 2 * n, n * n, (int32_t)n), tail[0], range(3, tail + 1, n, 1), tail[1 + n], range(4, tail + 2 + n, n, 1));
}
typedef const XLOPER12 *(*Invoker)(FARPROC, const double *, size_t);
static const XLOPER12 *invoke_heatingdd(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(double, double, double); PICK(Function, address);
    if (length != 3) { return NULL; }
    return function(a[0], a[1], a[2]);
}
static const XLOPER12 *invoke_heatingyear(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(const XLOPER12 *, const XLOPER12 *, double, double, double, double, double); PICK(Function, address);
    const double *x = NULL; const double *y = NULL; size_t nx = 0; size_t ny = 0;
    if (!two_lists(a, length, 5, &x, &nx, &y, &ny)) { return NULL; }
    return function(range(0, x, nx, 1), range(1, y, ny, 1), a[0], a[1], a[2], a[3], a[4]);
}
static const XLOPER12 *invoke_version(FARPROC address, const double *a, size_t length) {
    typedef XLOPER12 *(*Function)(void); PICK(Function, address);
    (void)a; if (length != 0) { return NULL; }
    return function();
}
typedef struct { const char *name; const char *symbol; Invoker call; } ReplayRow;
static const ReplayRow replay_rows[] = {
#define UDF(fn, id, shape, help) {#fn, "xll_" #fn, invoke_##shape},
#include "udf_list.h"
#undef UDF
};
static const XLOPER12 *invoke(HMODULE dll, size_t row, Values args) {
    FARPROC address = GetProcAddress(dll, replay_rows[row].symbol);
    return address == NULL ? NULL : replay_rows[row].call(address, args.data, args.length);
}
static int decode(const char *text, Values *values) {
    values->length = 0;
    if (*text == '\0' || strcmp(text, "-") == 0) { return 1; }
    const char *word = text;
    while (word != NULL) {
        char *end = NULL; errno = 0; uint64_t raw = strtoull(word, &end, 16);
        if (end - word != 16 || (*end != '\0' && *end != ',') || errno != 0 || values->length == 6000) { return 0; }
        memcpy(&values->data[values->length++], &raw, sizeof raw);
        word = *end == '\0' ? NULL : end + 1;
    }
    return 1;
}
static int same_result(const XLOPER12 *actual, int status, Values expected) {
    if (actual == NULL) { return 0; }
    if (status != 0) {
        int kind = status & 255;
        return actual->xltype == xltypeErr && actual->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (expected.length == 1) { return actual->xltype == xltypeNum && bits(actual->val.num) == bits(expected.data[0]); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows < 1 || actual->val.array.columns < 1 ||
        (size_t)actual->val.array.rows * (size_t)actual->val.array.columns != expected.length) { return 0; }
    for (size_t idx = 0; idx < expected.length; ++idx) {
        const XLOPER12 *cell = &actual->val.array.lparray[idx];
        if (cell->xltype != xltypeNum || bits(cell->val.num) != bits(expected.data[idx])) { return 0; }
    }
    return 1;
}
static const char *const required[] = {
        "balance_point", "degree_day_energy", "ua_from_energy", "hdd_mean",
        "cdd_mean", "hdd_met_office", "cdd_met_office", "power_law_fit",
        "sherman_grimsrud_flow", "enhanced_flow", "air_changes_per_hour", "hdd_monthly_erbs", "cdd_monthly_erbs",
        "stack_pressure", "wind_pressure", "power_law_flow", "leakage_area", "superpose_flows",
        "rc1_time_constant", "rc1_steady", "rc1_step", "rc1_heat_for_setpoint",
        "two_node_steady", "two_node_time_constants", "two_node_step", "hdd_single_sine", "cdd_single_sine",
        "hdd_double_sine", "cdd_double_sine", "cdd_single_sine_horizontal", "cdd_single_sine_vertical",
        "cdd_double_sine_horizontal", "cdd_double_sine_vertical", "hdd_hourly", "cdd_hourly", "degree_day_sum",
        "ach_from_constant_injection", "ach_from_decay", "hdd_single_triangle", "cdd_single_triangle",
        "hdd_double_triangle", "cdd_double_triangle", "hdd_monthly_hitchin", "cdd_monthly_hitchin",
        "wind_speed_power_law", "wind_speed_log_law", "wind_pressure_at_height", "wind_speed_site",
        "ach_from_decay_series", "bin_energy", "degree_days_from_bins", "degree_day_regression", "variable_base_fit",
        "degree_days_hitchin_months", "neutral_level", "stack_flows", "rc1_simulate", "rc1_heat_for_setpoints",
        "two_node_simulate", "temperature_bins", "iso13790_5r1c_step_cn", "iso13790_5r1c_step_exact",
        "iso13790_5r1c_demand_cn", "iso13790_gain_split", "rc_network_steady", "rc_network_time_constants",
        "rc_network_step_cn", "rc_network_step_exact"
    };
typedef struct { unsigned total; unsigned replayed; unsigned skipped; unsigned differences; unsigned end_count; unsigned valid[sizeof replay_rows / sizeof replay_rows[0]]; } Replay;
static int record(HMODULE dll, char *line, Replay *state) {
    if (strncmp(line, "END ", 4) == 0) { state->end_count = (unsigned)strtoul(line + 4, NULL, 10); return 1; }
    char *fields[8]; fields[0] = line; size_t count = 1;
    for (char *at = line; *at != '\0'; ++at) { if (*at == '\t' && count < 8) { *at = '\0'; fields[count++] = at + 1; } }
    if (count != 8 || strcmp(fields[0], "R") != 0) { check(0, "result record"); return 0; }
    ++state->total;
    if (strcmp(fields[1], "f64") != 0) { return 1; }
    size_t row = 0;
    while (row < sizeof replay_rows / sizeof replay_rows[0] && strcmp(fields[2], replay_rows[row].name) != 0) { ++row; }
    if (row == sizeof replay_rows / sizeof replay_rows[0]) { ++state->skipped; return 1; }
    double inputs[6000]; double outputs[6000]; Values args = {inputs, 0}; Values expected = {outputs, 0};
    if (!decode(fields[4], &args) || !decode(fields[6], &expected)) { check(0, "hex results"); return 0; }
    int status = (int)strtol(fields[5], NULL, 10); const XLOPER12 *actual = invoke(dll, row, args);
    if (!same_result(actual, status, expected)) {
        ++state->differences;
        if (state->differences <= 10) { (void)fprintf(stderr, "DIFF %s %s status %d\n", fields[2], fields[3], status); }
    } else if (status == 0) { ++state->valid[row]; }
    ++state->replayed; return 1;
}
static void coverage(const Replay *state) {
    for (size_t idx = 0; idx < sizeof required / sizeof required[0]; ++idx) {
        size_t row = 0;
        while (row < sizeof replay_rows / sizeof replay_rows[0] && strcmp(required[idx], replay_rows[row].name) != 0) { ++row; }
        if (row == sizeof replay_rows / sizeof replay_rows[0] || state->valid[row] == 0) {
            (void)fprintf(stderr, "FAIL: missing UDF or valid replay rm_energybasic_%s\n", required[idx]); ++failures;
        }
    }
}
static void replay(HMODULE dll, const char *path) {
    FILE *file = path == NULL ? NULL : fopen(path, "r");
    check(file != NULL, "results file required"); if (file == NULL) { return; }
    char line[131072]; Replay state = {0};
    while (fgets(line, sizeof line, file) != NULL) { if (!record(dll, line, &state)) { break; } }
    check(!ferror(file), "read results"); check(fclose(file) == 0, "close results");
    check(state.total == state.end_count && state.total > 0, "END count"); coverage(&state);
    check(state.differences == 0, "fixture result bits/errors");
    (void)printf("XLL replay: %u f64 lines, %u unregistered, %u differences\n", state.replayed, state.skipped, state.differences);
}
