/* Compound heating results are returned as one numeric row. */
#define type_heatingdd "QBBB$"
#define define_heatingdd(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(double dd, double ua, double efficiency); \
    XLOPER12 *xll_##fn(double dd, double ua, double efficiency) { \
        rm_energybasic_heating_degree_days out = {0}; \
        int32_t status = rm_energybasic_##fn(dd, ua, efficiency, &out, NULL); \
        const double values[] = {out.heat_kwh, out.energy_kwh}; return finish(status, values, 2); \
    }
#define type_heatingyear "QQQBBBBB$"
#define define_heatingyear(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(const XLOPER12 *means, const XLOPER12 *sigmas, double leap, double set, double gains, double ua, double efficiency); \
    XLOPER12 *xll_##fn(const XLOPER12 *means, const XLOPER12 *sigmas, double leap, double set, double gains, double ua, double efficiency) { \
        Slice m = {0}; Slice s = {0}; rm_energybasic_heating_year out = {0}; \
        int32_t status = UNDER_INVALID; double values[29] = {0}; \
        if ((leap == 0 || leap == 1) && slice(means, &m) && slice(sigmas, &s)) { \
            status = rm_energybasic_##fn(m.data, m.length, s.data, s.length, (int32_t)leap, set, gains, ua, efficiency, &out, NULL); \
        } \
        free(m.data); free(s.data); values[0] = out.base_temperature; \
        for (size_t i = 0; i < 12; ++i) { values[i + 1] = out.degree_days[i]; values[i + 14] = out.energy_kwh_months[i]; } \
        values[13] = out.degree_days_year; values[26] = out.energy_kwh_year; \
        values[27] = out.heat_kwh_year; values[28] = out.mean_power_w; return finish(status, values, 29); \
    }
#define type_version "Q$"
#define define_version(fn) \
    __declspec(dllexport) XLOPER12 *xll_##fn(void); \
    XLOPER12 *xll_##fn(void) { \
        const char *text = rm_energybasic_##fn(); size_t length = strlen(text); \
        if (length > 255) { return error_result(xlerrValue); } \
        manager[0] = (XCHAR)length; \
        for (size_t i = 0; i < length; ++i) { manager[i + 1] = (XCHAR)(unsigned char)text[i]; } \
        result.xltype = xltypeStr; result.val.str = manager; return &result; \
    }
