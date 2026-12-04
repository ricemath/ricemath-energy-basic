/* Included by harness.c so documentation checks run in the existing gate. */
static int docs_example(HMODULE dll, char output[4][160]) {
    static const struct {
        const char *symbol;
        const char *formula;
        double args[3];
        int error;
    } examples[] = {
        {"xll_hdd_met_office", "ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)", {5, 20, 15.5}, 0},
        {"xll_balance_point", "ENERGYBASIC.BALANCE_POINT(20,300,100)", {20, 300, 100}, 0},
        {"xll_wind_pressure", "ENERGYBASIC.WIND_PRESSURE(1.2,0.6,5)", {1.2, 0.6, 5}, 0},
        {"xll_hdd_met_office", "ENERGYBASIC.HDD_MET_OFFICE(20,5,15.5)", {20, 5, 15.5}, 1}
    };
    for (size_t idx = 0; idx < sizeof examples / sizeof examples[0]; ++idx) {
        Udf function = NULL;
        FARPROC address = GetProcAddress(dll, examples[idx].symbol);
        if (address == NULL) { check(0, examples[idx].symbol); return 0; }
        memcpy((void *)&function, (const void *)&address, sizeof function);
        const XLOPER12 *value = function(examples[idx].args[0], examples[idx].args[1], examples[idx].args[2]);
        if (value == NULL) { check(0, "documentation example returned NULL"); return 0; }
        if (examples[idx].error != 0) {
            if (value->xltype != xltypeErr || value->val.err != xlerrNum) {
                check(0, "documentation example requires #NUM!"); return 0;
            }
            (void)snprintf(output[idx], 160, "%s = #NUM!", examples[idx].formula);
        } else {
            if (value->xltype != xltypeNum) { check(0, "documentation example requires number"); return 0; }
            (void)snprintf(output[idx], 160, "%s = %.12g", examples[idx].formula, value->val.num);
        }
        (void)puts(output[idx]);
    }
    return 1;
}
static int docs_line(FILE *file, char *line, size_t capacity, size_t *number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*number;
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int docs_compare(FILE *file, const char output[4][160], size_t *number) {
    char line[2048];
    if (!docs_line(file, line, sizeof line, number) || strcmp(line, "```text") != 0) {
        check(0, "documentation example needs a text block immediately after its marker"); return 0;
    }
    for (size_t idx = 0; idx < 5; ++idx) {
        const char *expected = idx < 4 ? output[idx] : "```";
        int present = docs_line(file, line, sizeof line, number);
        if (!present || strcmp(line, expected) != 0) {
            (void)fprintf(stderr, "docs/excel-xll.md:%llu: first differing example line %llu\nexpected: %s\nactual: %s\n",
                          (unsigned long long)*number, (unsigned long long)(idx + 1), expected,
                          present ? line : "<end of file>");
            check(0, "documentation example differs"); return 0;
        }
    }
    return 1;
}
static void docs_check(HMODULE dll) {
    char output[4][160];
    if (!docs_example(dll, output)) { return; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { check(0, "cannot open docs/excel-xll.md"); return; }
    unsigned documented[sizeof rows / sizeof rows[0]] = {0};
    char line[2048]; size_t number = 0; unsigned blocks = 0;
    while (docs_line(file, line, sizeof line, &number)) {
        for (size_t idx = 0; idx < sizeof rows / sizeof rows[0]; ++idx) {
            char entry[128];
            (void)snprintf(entry, sizeof entry, "| `%s` |", rows[idx].name);
            if (strncmp(line, entry, strlen(entry)) == 0) { ++documented[idx]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (!docs_compare(file, (const char (*)[160])output, &number)) { break; }
        }
    }
    check(ferror(file) == 0, "read docs/excel-xll.md");
    check(fclose(file) == 0, "close docs/excel-xll.md");
    check(blocks == 1, "exactly one documentation example block");
    for (size_t idx = 0; idx < sizeof rows / sizeof rows[0]; ++idx) {
        if (documented[idx] != 1) {
            (void)fprintf(stderr, "docs/excel-xll.md: expected one function table row for %s, got %u\n",
                          rows[idx].name, documented[idx]);
            check(0, "documentation function list differs");
        }
    }
}
