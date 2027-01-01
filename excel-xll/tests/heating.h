/* Replay every plain whole-task field without copying reference values. */
static size_t heating_field(const char *fn, const char *case_name, const char *field, size_t *c) {
    *c = strcmp(fn, "heating_energy_from_degree_days") == 0 ? 2 :
            (strcmp(case_name, "house_boiler") == 0 ? 0 : 1);
    unsigned month = 0; size_t index = 0;
        if (*c == 2) { index = strcmp(field, "heat_kwh") == 0 ? 0 : 1; }
        else if (strcmp(field, "degree_days_year") == 0) { index = 13; }
        else if (strcmp(field, "energy_kwh_year") == 0) { index = 26; }
        else if (strcmp(field, "heat_kwh_year") == 0) { index = 27; }
        else if (strcmp(field, "mean_power_w") == 0) { index = 28; }
        else if (sscanf(field, "energy_kwh_months_%u", &month) == 1) { index = 13 + month; }
        else if (sscanf(field, "degree_days_%u", &month) == 1) { index = month; }
        check(index < 29, "heating field index");
    return index;
}
static void heating_close(double actual, double expected, const char *field) {
    double difference = actual - expected;
    double scale = expected < 0 ? -expected : expected;
    if (scale < 1) { scale = 1; }
    check(difference >= -1e-12 * scale && difference <= 1e-12 * scale, field);
}
static void heating_replay(const double values[3][29]) {
    FILE *file = fopen("tests/data/whole_task.tsv", "r");
    check(file != NULL, "whole-task reference file"); if (file == NULL) { return; }
    char line[1024]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue; }
        char fn[80], case_name[80], field[80]; double expected = 0;
        if (sscanf(line, "%79s %79s %79s %lf", fn, case_name, field, &expected) != 4) { check(0, "heating reference row"); break; }
        if (strcmp(fn, "heating_energy_from_degree_days_u") == 0) { continue; }
        size_t c = 0; size_t index = heating_field(fn, case_name, field, &c);
        if (index >= 29) { break; }
        heating_close(values[c][index], expected, field); ++count;
    }
    (void)fclose(file); check(count == 60, "all 60 heating reference fields");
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
    const double means[] = {0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5};
    const double sigmas[] = {3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3};
    const double pump_means[] = {5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5};
    const double pump_sigmas[] = {2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2};
    double values[3][29] = {{0}};
    for (size_t c = 0; c < 3; ++c) {
        const XLOPER12 *out = c == 2 ? dd(2000, 200, 0.8) :
            year(range(0, c == 0 ? means : pump_means, 12, 1),
                 range(1, c == 0 ? sigmas : pump_sigmas, 12, 1),
                 (double)c, 20, c == 0 ? 500 : 0, c == 0 ? 200 : 150, c == 0 ? 0.9 : 3);
        size_t count = c == 2 ? 2 : 29;
        check(out != NULL && out->xltype == xltypeMulti && out->val.array.rows == 1 &&
              out->val.array.columns == (int32_t)count, "heating result shape");
        if (out == NULL || out->xltype != xltypeMulti) { return; }
        for (size_t i = 0; i < count; ++i) { values[c][i] = out->val.array.lparray[i].val.num; }
    }
    heating_replay(values);
    const XLOPER12 *bad = dd(-1, 200, 1); check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "negative degree days");
    bad = year(range(0, means, 11, 1), range(1, sigmas, 12, 1), 0, 20, 0, 200, 1);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "short monthly range");
    bad = year(range(0, means, 12, 1), range(1, sigmas, 12, 1), 0.5, 20, 0, 200, 1);
    check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "fractional leap flag");
    bad = dd(0, 200, 1); check(bad->xltype == xltypeMulti && bad->val.array.lparray[1].val.num == 0, "zero degree days");
}
