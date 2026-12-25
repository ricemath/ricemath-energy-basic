/* Included by harness.c so the _U functions run in the existing gate. */
static const XLOPER12 *invoke_measured(FARPROC address, const double *a, size_t n) {
    switch (n) {
        case 2: { typedef XLOPER12 *(*Function)(double, double, double, double); Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3]); }
        case 3: { typedef XLOPER12 *(*Function)(double, double, double, double, double, double); Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5]); }
        case 4: { typedef XLOPER12 *(*Function)(double, double, double, double, double, double, double, double); Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]); }
        case 5: { typedef XLOPER12 *(*Function)(double, double, double, double, double, double, double, double, double, double); Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]); }
        case 6: { typedef XLOPER12 *(*Function)(double, double, double, double, double, double, double, double, double, double, double, double); Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11]); }
        case 7: { typedef XLOPER12 *(*Function)(double, double, double, double, double, double, double, double, double, double, double, double, double, double); Function function = NULL; memcpy((void *)&function, (const void *)&address, sizeof function); return function(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11], a[12], a[13]); }
        default: return NULL;
    }
}
typedef struct { const char *fn; size_t n; } MeasuredRow;
static const MeasuredRow measured_rows[] = {
#define UDFU(fn, id, n, k, names, help) {#fn, n},
#include "udf_u_list.h"
#undef UDFU
};
static size_t parse_list(const char *text, double *out) {
    size_t count = 0;
    for (const char *word = text; *word != '\0' && count < 8; ) {
        char *end = NULL; out[count++] = strtod(word, &end);
        word = *end == ',' ? end + 1 : end;
        if (end == word && *end != '\0') { break; }
    }
    return count;
}
static int close_enough(double got, double want) {
    double scale = want < 0 ? -want : want; double limit = 1e-9 * scale > 1e-12 ? 1e-9 * scale : 1e-12;
    double diff = got - want; return (diff < 0 ? -diff : diff) <= limit;
}
static const XLOPER12 *invoke_plain(FARPROC address, const double *a, size_t n) {
    static const Invoker table[] = {NULL, NULL, invoke_scalar2, invoke_scalar3, invoke_scalar4, invoke_scalar5, invoke_scalar6, invoke_scalar7};
    return n >= 2 && n <= 7 ? table[n](address, a, n) : NULL;
}
static void uncertain_cells(HMODULE dll, const MeasuredRow *row, const double *input, double want_sd) {
    char symbol[96];
    size_t n = row->n;
    (void)snprintf(symbol, sizeof symbol, "xll_%s_u", row->fn);
    FARPROC address = GetProcAddress(dll, symbol);
    check(address != NULL, "_U export");
    if (address == NULL) { return; }
    const XLOPER12 *actual = invoke_measured(address, input, n);
    check(actual != NULL && actual->xltype == xltypeMulti && actual->val.array.rows == 1 && actual->val.array.columns == 3, "_U result row");
    if (actual == NULL || actual->xltype != xltypeMulti) { return; }
    const XLOPER12 *cells = actual->val.array.lparray;
    check(cells[0].xltype == xltypeNum && cells[1].xltype == xltypeNum && cells[2].xltype == xltypeStr, "_U cell types");
    check(close_enough(cells[1].val.num, want_sd), "_U std_dev equals the reference");
    (void)snprintf(symbol, sizeof symbol, "xll_%s", row->fn);
    address = GetProcAddress(dll, symbol);
    const XLOPER12 *plain = address == NULL ? NULL : invoke_plain(address, input, n);
    check(plain != NULL && plain->xltype == xltypeNum && bits(plain->val.num) == bits(cells[0].val.num), "_U value has the bits of the plain call");
}
static void uncertain_row(HMODULE dll, const MeasuredRow *row, const char *values_text, const char *sds_text, double want_sd) {
    double input[16] = {0}; double spread[8] = {0};
    size_t n = parse_list(values_text, input);
    int same = n == row->n && parse_list(sds_text, spread) == n;
    check(same, "reference row width");
    if (!same) { return; }
    for (size_t idx = 0; idx < n; ++idx) { input[n + idx] = spread[idx]; }
    uncertain_cells(dll, row, input, want_sd);
}
static void uncertain_refusals(HMODULE dll);
static unsigned uncertain_line(HMODULE dll, char *line) {
    char *fields[5] = {line, NULL, NULL, NULL, NULL}; size_t count = 1; unsigned compared = 0;
    for (char *at = line; *at != '\0'; ++at) {
        if (*at == '\t' && count < 5) { *at = '\0'; fields[count++] = at + 1; }
        else if (*at == '\n') { *at = '\0'; }
    }
    if (count != 5) { return 0; }
    for (size_t idx = 0; idx < sizeof measured_rows / sizeof measured_rows[0]; ++idx) {
        if (strcmp(fields[0], measured_rows[idx].fn) != 0) { continue; }
        uncertain_row(dll, &measured_rows[idx], fields[1], fields[2], strtod(fields[4], NULL)); ++compared;
    }
    return compared;
}
static void uncertain_check(HMODULE dll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    check(file != NULL, "open uncertain_reference.tsv");
    unsigned compared = 0;
    char line[4096];
    while (file != NULL && fgets(line, sizeof line, file) != NULL) {
        if (line[0] != '#') { compared += uncertain_line(dll, line); }
    }
    if (file != NULL) { (void)fclose(file); }
    check(compared > 20, "reference rows compared");
    uncertain_refusals(dll);
}
static void uncertain_refusals(HMODULE dll) {
    FARPROC address = GetProcAddress(dll, "xll_hdd_mean_u");
    const double bad[6] = {5, 15, 18, -1, 0, 0};
    const XLOPER12 *refused = address == NULL ? NULL : invoke_measured(address, bad, 3);
    check(refused != NULL && refused->xltype == xltypeErr && refused->val.err == xlerrNum, "negative std_dev gives #NUM!");
    address = GetProcAddress(dll, "xll_air_changes_per_hour_u");
    const double limit[4] = {0.05, 1, 0, 0.6};
    const XLOPER12 *warned = address == NULL ? NULL : invoke_measured(address, limit, 2);
    check(warned != NULL && warned->xltype == xltypeMulti && equals(&warned->val.array.lparray[2], "near_limit: volume"), "near_limit note names the input");
}
