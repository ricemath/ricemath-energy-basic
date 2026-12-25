# Notes
Plan: C header has 42 functions with _u/_propagate; go/ has 11 (balance 3, infiltration 3, iso13790_gain_split, rc1 4). 31 missing.
First half (16, ASCII): cdd_double_sine, cdd_double_sine_horizontal, cdd_double_sine_vertical, cdd_double_triangle, cdd_mean, cdd_met_office, cdd_monthly_erbs, cdd_monthly_hitchin, cdd_single_sine, cdd_single_sine_horizontal, cdd_single_sine_vertical, cdd_single_triangle, enhanced_flow, hdd_double_sine, hdd_double_triangle, hdd_mean.
Remaining (second half): hdd_met_office, hdd_monthly_erbs, hdd_monthly_hitchin, hdd_single_sine, hdd_single_triangle, leakage_area, power_law_flow, stack_pressure, superpose_flows, wind_pressure, wind_pressure_at_height, wind_speed_log_law, wind_speed_power_law, wind_speed_site, + 1 (check).
Approach: use spec[T] in go/uncertain_run.go; start with daily (mean, triangle), then sine, monthly, enhanced_flow.
daily forms written (cdd_single_triangle, hdd/cdd_double_triangle, hdd/cdd_mean, cdd_met_office); next sine, monthly, enhanced_flow
sine forms written
monthly + enhanced written; next tests (reference replay map, bits, seams)
tests written and pass; running gate
