/* Included by harness.c after replay.h: one invalid input for each function the fixtures do not reject. */
static void expect_num_error(const XLOPER12 *answer, const char *what) {
    check(answer != NULL && answer->xltype == xltypeErr && answer->val.err == xlerrNum, what);
}
static FARPROC symbol_of(HMODULE dll, const char *name) {
    FARPROC address = GetProcAddress(dll, name);
    check(address != NULL, name); return address;
}
static void invalid_check(HMODULE dll) {
    static const double months_cells[2] = {18, 30}; static const double building[6] = {60, 1500, 25, 1100, 90, 16500000};
    static const double drive[5] = {20, -5, 200, 300, 250}; static const double temps[2] = {1, 2}; static const double heat[2] = {1, 1};
    static const double cap[2] = {-1, 5}; static const double conduct[2] = {1, 1}; static const double matrix_cells[4] = {0, 1, 1, 0};
    static const double state[2] = {20, 20};
    FARPROC address = symbol_of(dll, "xll_degree_days_hitchin_months");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(const XLOPER12 *, double, double, double); PICK(Fn, address); expect_num_error(function(range(0, months_cells, 2, 2), 18, -1, 0), "hitchin months invalid k"); }
    address = symbol_of(dll, "xll_rc1_simulate");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(double, double, double, double, const XLOPER12 *, const XLOPER12 *); PICK(Fn, address); expect_num_error(function(-1, 1e6, 60, 20, range(0, temps, 2, 1), range(1, heat, 2, 1)), "rc1 simulate invalid r"); }
    address = symbol_of(dll, "xll_rc1_heat_for_setpoints");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(double, double, double, double, const XLOPER12 *, const XLOPER12 *); PICK(Fn, address); expect_num_error(function(-1, 1e6, 60, 20, range(0, temps, 2, 1), range(1, heat, 2, 1)), "rc1 heat invalid r"); }
    const char *const steps[] = {"xll_iso13790_5r1c_step_cn", "xll_iso13790_5r1c_step_exact"};
    for (size_t idx = 0; idx < 2; ++idx) {
        address = symbol_of(dll, steps[idx]);
        if (address != NULL) { typedef XLOPER12 *(*Fn)(const XLOPER12 *, double, double, const XLOPER12 *); PICK(Fn, address); expect_num_error(function(range(0, building, 6, 6), -1, 20, range(1, drive, 5, 5)), "5R1C step invalid dt"); }
    }
    address = symbol_of(dll, "xll_iso13790_5r1c_demand_cn");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(const XLOPER12 *, double, double, const XLOPER12 *, double); PICK(Fn, address); expect_num_error(function(range(0, building, 6, 6), -1, 20, range(1, drive, 5, 5), 21), "5R1C demand invalid dt"); }
    address = symbol_of(dll, "xll_iso13790_gain_split");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(double, double, double, double, double, double, double); PICK(Fn, address); expect_num_error(function(100, 200, 0.5, 100, -1, 30, 3.45), "gain split invalid area"); }
    address = symbol_of(dll, "xll_rc_network_steady");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, const XLOPER12 *); PICK(Fn, address); expect_num_error(function(range(0, cap, 2, 1), range(1, conduct, 2, 1), range(2, matrix_cells, 4, 2), 0, range(3, heat, 2, 1)), "network steady invalid capacity"); }
    address = symbol_of(dll, "xll_rc_network_time_constants");
    if (address != NULL) { typedef XLOPER12 *(*Fn)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *); PICK(Fn, address); expect_num_error(function(range(0, cap, 2, 1), range(1, conduct, 2, 1), range(2, matrix_cells, 4, 2)), "network time constants invalid capacity"); }
    const char *const network_steps[] = {"xll_rc_network_step_cn", "xll_rc_network_step_exact"};
    for (size_t idx = 0; idx < 2; ++idx) {
        address = symbol_of(dll, network_steps[idx]);
        if (address != NULL) { typedef XLOPER12 *(*Fn)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, const XLOPER12 *, double, const XLOPER12 *); PICK(Fn, address); expect_num_error(function(range(0, cap, 2, 1), range(1, conduct, 2, 1), range(2, matrix_cells, 4, 2), 60, range(3, state, 2, 1), 0, range(4, heat, 2, 1)), "network step invalid capacity"); }
    }
}
