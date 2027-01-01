/* Replay every plain whole-task field without copying reference values. */
static size_t heating_field(const char *fn, const char *case_name, const char *field, size_t *c) {
    *c = strcmp(case_name, "house_boiler") == 0 ? 0 : 1;
    if (strcmp(fn, "heating_energy_from_degree_days") == 0) {
        *c = 2; return strcmp(field, "heat_kwh") == 0 ? 0 : 1;
    }
    static const char *const fields[] = {"base_temperature", "degree_days_year", "energy_kwh_year", "heat_kwh_year", "mean_power_w"};
    static const size_t indices[] = {0, 13, 26, 27, 28};
    for (size_t i = 0; i < 5; ++i) { if (strcmp(field, fields[i]) == 0) { return indices[i]; } }
    if (strncmp(field, "energy_kwh_months_", 18) == 0) { return 13 + strtoul(field + 18, NULL, 10); }
    if (strncmp(field, "degree_days_", 12) == 0) { return strtoul(field + 12, NULL, 10); }
    return 29;
}
static void heating_close(double actual, double expected, const char *field) {
    double difference = actual - expected;
    double scale = expected < 0 ? -expected : expected;
    if (scale < 1) { scale = 1; }
    check(difference >= -1e-12 * scale && difference <= 1e-12 * scale, field);
}
static void heating_replay(const double *boiler, const double *pump, const double *dd) {
    const double *const values[] = {boiler, pump, dd};
    FILE *file = fopen("tests/data/whole_task.tsv", "r");
    check(file != NULL, "whole-task reference file"); if (file == NULL) { return; }
    char line[1024]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue; }
        char fn[80]; char case_name[80]; char field[80]; char number[80];
        if (sscanf(line, "%79s %79s %79s %79s", fn, case_name, field, number) != 4) { check(0, "heating reference row"); break; }
        double expected = strtod(number, NULL);
        if (strcmp(fn, "heating_energy_from_degree_days_u") == 0) { continue; }
        size_t c = 0; size_t index = heating_field(fn, case_name, field, &c);
        if (index >= 29) { break; }
        heating_close(values[c][index], expected, field); ++count;
    }
    (void)fclose(file); check(count == 60, "all 60 heating reference fields");
}
typedef XLOPER12 *(*HeatingYearFn)(const XLOPER12 *, const XLOPER12 *, double, double, double, double, double);
static void heating_copy(const XLOPER12 *out, double *values, size_t count) {
    check(out != NULL && out->xltype == xltypeMulti, "heating result is a row");
    if (out == NULL || out->xltype != xltypeMulti) { return; }
    check(out->val.array.rows == 1 && out->val.array.columns == (int32_t)count, "heating result shape");
    if (out->val.array.columns != (int32_t)count) { return; }
    for (size_t i = 0; i < count; ++i) { values[i] = out->val.array.lparray[i].val.num; }
}
static void heating_values(HeatingYearFn year, Udf dd, double values[3][29]) {
    const double means[] = {0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5};
    const double sigmas[] = {3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3};
    const double pump_means[] = {5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5};
    const double pump_sigmas[] = {2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2};
    heating_copy(year(range(0, means, 12, 1), range(1, sigmas, 12, 1), 0, 20, 500, 200, 0.9), values[0], 29);
    heating_copy(year(range(0, pump_means, 12, 1), range(1, pump_sigmas, 12, 1), 1, 20, 0, 150, 3), values[1], 29);
    heating_copy(dd(2000, 200, 0.8), values[2], 2);
}
static void heating_invalid(HeatingYearFn year, Udf dd) {
    const double months[12] = {0};
    const XLOPER12 *bad = dd(-1, 200, 1); check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "negative degree days");
    bad = year(range(0, months, 11, 1), range(1, months, 12, 1), 0, 20, 0, 200, 1);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "short monthly range");
    bad = year(range(0, months, 12, 1), range(1, months, 12, 1), 0.5, 20, 0, 200, 1);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "fractional leap flag");
    bad = dd(0, 200, 1); check(bad->xltype == xltypeMulti && bad->val.array.lparray[1].val.num == 0, "zero degree days");
}
static void heating_check(HMODULE dll) {
    typedef XLOPER12 *(*Year)(const XLOPER12 *, const XLOPER12 *, double, double, double, double, double);
    typedef XLOPER12 *(*Version)(void);
    FARPROC address = GetProcAddress(dll, "xll_heating_energy_year"); PICK(Year, address);
    Year year = function;
    address = GetProcAddress(dll, "xll_version");
    Version version = NULL; memcpy((void *)&version, (const void *)&address, sizeof version);
    Udf dd = NULL; address = GetProcAddress(dll, "xll_heating_energy_from_degree_days");
    memcpy((void *)&dd, (const void *)&address, sizeof dd);
    check(year != NULL && version != NULL && dd != NULL, "heating/version exports");
    if (year == NULL || version == NULL || dd == NULL) { return; }
    check(equals(version(), rm_energybasic_version()), "version text equals C library");
    double values[3][29] = {{0}};
    heating_values(year, dd, values);
    heating_replay(values[0], values[1], values[2]);
    heating_invalid(year, dd);
}
