// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathEnergyBasic

/// Reads matching temperature and energy slices; writes intercept, slope and R squared.
/// Calls `rm_energybasic_degree_day_regression`.
public func degreeDayRegression(tMean: [Double], energy: [Double], base: Double, kind: Int32) throws -> (intercept: Double, slope: Double, rSquared: Double) {
    var detail = rm_energybasic_error_detail()
    var intercept: Double = 0
    var slope: Double = 0
    var rSquared: Double = 0
    let status = rm_energybasic_degree_day_regression(tMean, tMean.count, energy, energy.count, base, kind, &intercept, &slope, &rSquared, &detail)
    try checkStatus(status, detail)
    return (intercept: intercept, slope: slope, rSquared: rSquared)
}

/// Calls `rm_energybasic_degree_day_regression_f32`.
public func degreeDayRegression(tMean: [Float], energy: [Float], base: Float, kind: Int32) throws -> (intercept: Float, slope: Float, rSquared: Float) {
    var detail = rm_energybasic_error_detail()
    var intercept: Float = 0
    var slope: Float = 0
    var rSquared: Float = 0
    let status = rm_energybasic_degree_day_regression_f32(tMean, tMean.count, energy, energy.count, base, kind, &intercept, &slope, &rSquared, &detail)
    try checkStatus(status, detail)
    return (intercept: intercept, slope: slope, rSquared: rSquared)
}

/// Reads matching temperature and energy slices; writes base, intercept, slope and R squared.
/// Calls `rm_energybasic_variable_base_fit`.
public func variableBaseFit(tMean: [Double], energy: [Double], kind: Int32, baseLo: Double, baseHi: Double, steps: Int) throws -> (baseOut: Double, intercept: Double, slope: Double, rSquared: Double) {
    var detail = rm_energybasic_error_detail()
    var baseOut: Double = 0
    var intercept: Double = 0
    var slope: Double = 0
    var rSquared: Double = 0
    let status = rm_energybasic_variable_base_fit(tMean, tMean.count, energy, energy.count, kind, baseLo, baseHi, steps, &baseOut, &intercept, &slope, &rSquared, &detail)
    try checkStatus(status, detail)
    return (baseOut: baseOut, intercept: intercept, slope: slope, rSquared: rSquared)
}

/// Calls `rm_energybasic_variable_base_fit_f32`.
public func variableBaseFit(tMean: [Float], energy: [Float], kind: Int32, baseLo: Float, baseHi: Float, steps: Int) throws -> (baseOut: Float, intercept: Float, slope: Float, rSquared: Float) {
    var detail = rm_energybasic_error_detail()
    var baseOut: Float = 0
    var intercept: Float = 0
    var slope: Float = 0
    var rSquared: Float = 0
    let status = rm_energybasic_variable_base_fit_f32(tMean, tMean.count, energy, energy.count, kind, baseLo, baseHi, steps, &baseOut, &intercept, &slope, &rSquared, &detail)
    try checkStatus(status, detail)
    return (baseOut: baseOut, intercept: intercept, slope: slope, rSquared: rSquared)
}

/// Reads matching time and concentration slices; writes the decay rate per time unit.
/// Calls `rm_energybasic_ach_from_decay_series`.
public func achFromDecaySeries(times: [Double], conc: [Double], cOut: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_ach_from_decay_series(times, times.count, conc, conc.count, cOut, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_ach_from_decay_series_f32`.
public func achFromDecaySeries(times: [Float], conc: [Float], cOut: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_ach_from_decay_series_f32(times, times.count, conc, conc.count, cOut, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads n pairs [mean temperature, days]; writes their Hitchin degree-day sum.
/// Calls `rm_energybasic_degree_days_hitchin_months`.
public func degreeDaysHitchinMonths(months: [Double], base: Double, k: Double, kind: Int32) throws -> Double {
    try requireMultiple(months, 2, "months")
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_degree_days_hitchin_months(months, months.count / 2, base, k, kind, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_degree_days_hitchin_months_f32`.
public func degreeDaysHitchinMonths(months: [Float], base: Float, k: Float, kind: Int32) throws -> Float {
    try requireMultiple(months, 2, "months")
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_degree_days_hitchin_months_f32(months, months.count / 2, base, k, kind, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads one network; writes one pair [air, mass] of steady temperatures.
/// Calls `rm_energybasic_two_node_steady`.
public func twoNodeSteady(net: TwoNode, tOut: Double, qAir: Double, qMass: Double) throws -> [Double] {
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: 2)
    let status = rm_energybasic_two_node_steady([net.asC], tOut, qAir, qMass, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_two_node_steady_f32`.
public func twoNodeSteady(net: TwoNodeF32, tOut: Float, qAir: Float, qMass: Float) throws -> [Float] {
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: 2)
    let status = rm_energybasic_two_node_steady_f32([net.asC], tOut, qAir, qMass, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads one network; writes one pair [long, short] of time constants.
/// Calls `rm_energybasic_two_node_time_constants`.
public func twoNodeTimeConstants(net: TwoNode) throws -> [Double] {
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: 2)
    let status = rm_energybasic_two_node_time_constants([net.asC], &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_two_node_time_constants_f32`.
public func twoNodeTimeConstants(net: TwoNodeF32) throws -> [Float] {
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: 2)
    let status = rm_energybasic_two_node_time_constants_f32([net.asC], &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads one network and one state pair [air, mass]; writes one pair [air, mass] after dt.
/// Calls `rm_energybasic_two_node_step`.
public func twoNodeStep(net: TwoNode, dt: Double, state: [Double], tOut: Double, qAir: Double, qMass: Double) throws -> [Double] {
    try requireCount(state, 2, "state")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: 2)
    let status = rm_energybasic_two_node_step([net.asC], dt, state, tOut, qAir, qMass, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_two_node_step_f32`.
public func twoNodeStep(net: TwoNodeF32, dt: Float, state: [Float], tOut: Float, qAir: Float, qMass: Float) throws -> [Float] {
    try requireCount(state, 2, "state")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: 2)
    let status = rm_energybasic_two_node_step_f32([net.asC], dt, state, tOut, qAir, qMass, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads `dp_len` pressures and `q_len` flows in matching order; writes one fit struct.
/// Calls `rm_energybasic_power_law_fit`.
public func powerLawFit(dp: [Double], q: [Double]) throws -> FitResult {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_fit_result()
    let status = rm_energybasic_power_law_fit(dp, dp.count, q, q.count, &out, &detail)
    try checkStatus(status, detail)
    return FitResult(out)
}

/// Calls `rm_energybasic_power_law_fit_f32`.
public func powerLawFit(dp: [Float], q: [Float]) throws -> FitResultF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_fit_result_f32()
    let status = rm_energybasic_power_law_fit_f32(dp, dp.count, q, q.count, &out, &detail)
    try checkStatus(status, detail)
    return FitResultF32(out)
}

/// Reads n hourly temperatures in time order; writes one heating degree-day sum.
/// Calls `rm_energybasic_hdd_hourly`.
public func hddHourly(temps: [Double], base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_hourly(temps, temps.count, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_hourly_f32`.
public func hddHourly(temps: [Float], base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_hourly_f32(temps, temps.count, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads n hourly temperatures in time order; writes one cooling degree-day sum.
/// Calls `rm_energybasic_cdd_hourly`.
public func cddHourly(temps: [Double], base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_hourly(temps, temps.count, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_hourly_f32`.
public func cddHourly(temps: [Float], base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_hourly_f32(temps, temps.count, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Reads n daily pairs `[t_min, t_max]`; writes one degree-day sum selected by kind and method.
/// Calls `rm_energybasic_degree_day_sum`.
public func degreeDaySum(days: [Double], base: Double, kind: Int32, method: Int32) throws -> Double {
    try requireMultiple(days, 2, "days")
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_degree_day_sum(days, days.count / 2, base, kind, method, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_degree_day_sum_f32`.
public func degreeDaySum(days: [Float], base: Float, kind: Int32, method: Int32) throws -> Float {
    try requireMultiple(days, 2, "days")
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_degree_day_sum_f32(days, days.count / 2, base, kind, method, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The heating degree days of one day by the mean method, `max(base - (t_min + t_max) / 2, 0)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_hdd_mean`.
public func hddMean(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_mean(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_mean_f32`.
public func hddMean(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_mean_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The cooling degree days of one day by the mean method, `max((t_min + t_max) / 2 - base, 0)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_mean`.
public func cddMean(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_mean(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_mean_f32`.
public func cddMean(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_mean_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The heating degree days of one day by the four-case method of the UK Met Office. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_hdd_met_office`.
public func hddMetOffice(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_met_office(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_met_office_f32`.
public func hddMetOffice(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_met_office_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The cooling degree days of one day by the four-case method of the UK Met Office. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_met_office`.
public func cddMetOffice(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_met_office(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_met_office_f32`.
public func cddMetOffice(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_met_office_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Heating degree days: the period mean of `max(base - (mean + amp sin(theta)), 0)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_hdd_single_sine`.
public func hddSingleSine(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_single_sine(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_single_sine_f32`.
public func hddSingleSine(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_single_sine_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Cooling degree days: the period mean of `max(mean + amp sin(theta) - base, 0)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_single_sine`.
public func cddSingleSine(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_single_sine(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_single_sine_f32`.
public func cddSingleSine(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_single_sine_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Heating degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_hdd_double_sine`.
public func hddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_double_sine(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_double_sine_f32`.
public func hddDoubleSine(tMin: Float, tMax: Float, tMinNext: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_double_sine_f32(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Cooling degree days by `0.5 * single(t_min, t_max) + 0.5 * single(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_double_sine`.
public func cddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_double_sine(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_double_sine_f32`.
public func cddDoubleSine(tMin: Float, tMax: Float, tMinNext: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_double_sine_f32(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Cooling degree days with the temperature capped at `upper` (horizontal cutoff). One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_single_sine_horizontal`.
public func cddSingleSineHorizontal(tMin: Double, tMax: Double, base: Double, upper: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_single_sine_horizontal(tMin, tMax, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_single_sine_horizontal_f32`.
public func cddSingleSineHorizontal(tMin: Float, tMax: Float, base: Float, upper: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_single_sine_horizontal_f32(tMin, tMax, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Cooling degree days with no contribution while temperature exceeds `upper`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_single_sine_vertical`.
public func cddSingleSineVertical(tMin: Double, tMax: Double, base: Double, upper: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_single_sine_vertical(tMin, tMax, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_single_sine_vertical_f32`.
public func cddSingleSineVertical(tMin: Float, tMax: Float, base: Float, upper: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_single_sine_vertical_f32(tMin, tMax, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Mean of horizontal cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_double_sine_horizontal`.
public func cddDoubleSineHorizontal(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_double_sine_horizontal(tMin, tMax, tMinNext, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_double_sine_horizontal_f32`.
public func cddDoubleSineHorizontal(tMin: Float, tMax: Float, tMinNext: Float, base: Float, upper: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_double_sine_horizontal_f32(tMin, tMax, tMinNext, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Mean of vertical cutoffs for `(t_min, t_max)` and `(t_min_next, t_max)`. One temperature unit throughout; the result is in degree days.
/// Calls `rm_energybasic_cdd_double_sine_vertical`.
public func cddDoubleSineVertical(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_double_sine_vertical(tMin, tMax, tMinNext, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_double_sine_vertical_f32`.
public func cddDoubleSineVertical(tMin: Float, tMax: Float, tMinNext: Float, base: Float, upper: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_double_sine_vertical_f32(tMin, tMax, tMinNext, base, upper, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The monthly heating degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (base - t_mean) / (sigma * sqrt(days))`. One temperature unit throughout; the result is in degree days for the month.
/// Calls `rm_energybasic_hdd_monthly_erbs`.
public func hddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_monthly_erbs(tMean, sigma, base, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_monthly_erbs_f32`.
public func hddMonthlyErbs(tMean: Float, sigma: Float, base: Float, days: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_monthly_erbs_f32(tMean, sigma, base, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The monthly cooling degree days of Erbs, `sigma * N^(3/2) * (h / 2 + ln(exp(-a h) + exp(a h)) / (2 a))` with `a = 1.698`, `N = days` and `h = (t_mean - base) / (sigma * sqrt(days))`. One temperature unit throughout; the result is in degree days for the month.
/// Calls `rm_energybasic_cdd_monthly_erbs`.
public func cddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_monthly_erbs(tMean, sigma, base, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_monthly_erbs_f32`.
public func cddMonthlyErbs(tMean: Float, sigma: Float, base: Float, days: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_monthly_erbs_f32(tMean, sigma, base, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the balance-point temperature, `t_set - gains / ua`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.
/// Calls `rm_energybasic_balance_point`.
public func balancePoint(tSet: Double, gains: Double, ua: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_balance_point(tSet, gains, ua, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_balance_point_f32`.
public func balancePoint(tSet: Float, gains: Float, ua: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_balance_point_f32(tSet, gains, ua, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns degree-day energy, `24 * ua * degree_days / efficiency`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.
/// Calls `rm_energybasic_degree_day_energy`.
public func degreeDayEnergy(ua: Double, degreeDays: Double, efficiency: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_degree_day_energy(ua, degreeDays, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_degree_day_energy_f32`.
public func degreeDayEnergy(ua: Float, degreeDays: Float, efficiency: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_degree_day_energy_f32(ua, degreeDays, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the heat loss coefficient, `energy * efficiency / (24 * degree_days)`. Use consistent temperature, power and energy units; one degree day is 24 degree hours.
/// Calls `rm_energybasic_ua_from_energy`.
public func uaFromEnergy(energy: Double, degreeDays: Double, efficiency: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_ua_from_energy(energy, degreeDays, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_ua_from_energy_f32`.
public func uaFromEnergy(energy: Float, degreeDays: Float, efficiency: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_ua_from_energy_f32(energy, degreeDays, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The time constant `r c` of the node. Use consistent energy, temperature and time units.
/// Calls `rm_energybasic_rc1_time_constant`.
public func rc1TimeConstant(r: Double, c: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_rc1_time_constant(r, c, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc1_time_constant_f32`.
public func rc1TimeConstant(r: Float, c: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_rc1_time_constant_f32(r, c, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The steady temperature `t_out + r q` of the node. Use consistent energy, temperature and time units.
/// Calls `rm_energybasic_rc1_steady`.
public func rc1Steady(r: Double, tOut: Double, q: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_rc1_steady(r, tOut, q, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc1_steady_f32`.
public func rc1Steady(r: Float, tOut: Float, q: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_rc1_steady_f32(r, tOut, q, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The node temperature after one time step `dt` from `t0`, with `t_out` and `q` constant over the step: `t_ss + (t0 - t_ss) exp(-dt / (r c))`. Use consistent energy, temperature and time units.
/// Calls `rm_energybasic_rc1_step`.
public func rc1Step(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, q: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_rc1_step(r, c, dt, t0, tOut, q, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc1_step_f32`.
public func rc1Step(r: Float, c: Float, dt: Float, t0: Float, tOut: Float, q: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_rc1_step_f32(r, c, dt, t0, tOut, q, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The constant heat input over one time step `dt` that takes the node from `t0` to `t_set` at the end of the step. Use consistent energy, temperature and time units.
/// Calls `rm_energybasic_rc1_heat_for_setpoint`.
public func rc1HeatForSetpoint(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, tSet: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_rc1_heat_for_setpoint(r, c, dt, t0, tOut, tSet, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc1_heat_for_setpoint_f32`.
public func rc1HeatForSetpoint(r: Float, c: Float, dt: Float, t0: Float, tOut: Float, tSet: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_rc1_heat_for_setpoint_f32(r, c, dt, t0, tOut, tSet, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the Sherman-Grimsrud flow, `ela * sqrt(c_stack * |dt| + c_wind * wind²)`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.
/// Calls `rm_energybasic_sherman_grimsrud_flow`.
public func shermanGrimsrudFlow(ela: Double, dt: Double, wind: Double, cStack: Double, cWind: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_sherman_grimsrud_flow(ela, dt, wind, cStack, cWind, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_sherman_grimsrud_flow_f32`.
public func shermanGrimsrudFlow(ela: Float, dt: Float, wind: Float, cStack: Float, cWind: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_sherman_grimsrud_flow_f32(ela, dt, wind, cStack, cWind, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the enhanced flow, `sqrt(qs² + qw²)`, where `qs = c * c_stack * |dt|^n` and `qw = c * c_wind * (shelter * wind)^(2n)`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.
/// Calls `rm_energybasic_enhanced_flow`.
public func enhancedFlow(c: Double, n: Double, dt: Double, wind: Double, cStack: Double, cWind: Double, shelter: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_enhanced_flow(c, n, dt, wind, cStack, cWind, shelter, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_enhanced_flow_f32`.
public func enhancedFlow(c: Float, n: Float, dt: Float, wind: Float, cStack: Float, cWind: Float, shelter: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_enhanced_flow_f32(c, n, dt, wind, cStack, cWind, shelter, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns air changes per hour, `3600 * flow / volume`. Units must agree with the coefficients; flow is volume per second and air changes are per hour.
/// Calls `rm_energybasic_air_changes_per_hour`.
public func airChangesPerHour(flow: Double, volume: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_air_changes_per_hour(flow, volume, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_air_changes_per_hour_f32`.
public func airChangesPerHour(flow: Float, volume: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_air_changes_per_hour_f32(flow, volume, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The stack pressure difference `rho_out g height (t_in - t_out) / t_in`. Use consistent units; stack temperatures are absolute.
/// Calls `rm_energybasic_stack_pressure`.
public func stackPressure(rhoOut: Double, g: Double, height: Double, tIn: Double, tOut: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_stack_pressure(rhoOut, g, height, tIn, tOut, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_stack_pressure_f32`.
public func stackPressure(rhoOut: Float, g: Float, height: Float, tIn: Float, tOut: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_stack_pressure_f32(rhoOut, g, height, tIn, tOut, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The wind pressure difference `rho cp speed^2 / 2`. Use consistent units; stack temperatures are absolute.
/// Calls `rm_energybasic_wind_pressure`.
public func windPressure(rho: Double, cp: Double, speed: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_wind_pressure(rho, cp, speed, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_wind_pressure_f32`.
public func windPressure(rho: Float, cp: Float, speed: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_wind_pressure_f32(rho, cp, speed, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The power-law flow `sign(dp) c |dp|^n`. Use consistent units; stack temperatures are absolute.
/// Calls `rm_energybasic_power_law_flow`.
public func powerLawFlow(c: Double, n: Double, dp: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_power_law_flow(c, n, dp, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_power_law_flow_f32`.
public func powerLawFlow(c: Float, n: Float, dp: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_power_law_flow_f32(c, n, dp, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The leakage area `c dp_ref^n sqrt(rho / (2 dp_ref)) / cd` at a reference pressure. Use consistent units; stack temperatures are absolute.
/// Calls `rm_energybasic_leakage_area`.
public func leakageArea(c: Double, n: Double, dpRef: Double, rho: Double, cd: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_leakage_area(c, n, dpRef, rho, cd, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_leakage_area_f32`.
public func leakageArea(c: Float, n: Float, dpRef: Float, rho: Float, cd: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_leakage_area_f32(c, n, dpRef, rho, cd, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// The superposition `(q_stack^(1/n) + q_wind^(1/n) + b (q_stack q_wind)^(1/(2n)))^n`. Use consistent units; stack temperatures are absolute.
/// Calls `rm_energybasic_superpose_flows`.
public func superposeFlows(qStack: Double, qWind: Double, n: Double, b: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_superpose_flows(qStack, qWind, n, b, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_superpose_flows_f32`.
public func superposeFlows(qStack: Float, qWind: Float, n: Float, b: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_superpose_flows_f32(qStack, qWind, n, b, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `hdd_single_triangle` contract.
/// Calls `rm_energybasic_hdd_single_triangle`.
public func hddSingleTriangle(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_single_triangle(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_single_triangle_f32`.
public func hddSingleTriangle(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_single_triangle_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `hdd_double_triangle` contract.
/// Calls `rm_energybasic_hdd_double_triangle`.
public func hddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_double_triangle(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_double_triangle_f32`.
public func hddDoubleTriangle(tMin: Float, tMax: Float, tMinNext: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_double_triangle_f32(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `cdd_single_triangle` contract.
/// Calls `rm_energybasic_cdd_single_triangle`.
public func cddSingleTriangle(tMin: Double, tMax: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_single_triangle(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_single_triangle_f32`.
public func cddSingleTriangle(tMin: Float, tMax: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_single_triangle_f32(tMin, tMax, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `cdd_double_triangle` contract.
/// Calls `rm_energybasic_cdd_double_triangle`.
public func cddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_double_triangle(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_double_triangle_f32`.
public func cddDoubleTriangle(tMin: Float, tMax: Float, tMinNext: Float, base: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_double_triangle_f32(tMin, tMax, tMinNext, base, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `ach_from_decay` contract.
/// Calls `rm_energybasic_ach_from_decay`.
public func achFromDecay(c0: Double, c1: Double, cOut: Double, dt: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_ach_from_decay(c0, c1, cOut, dt, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_ach_from_decay_f32`.
public func achFromDecay(c0: Float, c1: Float, cOut: Float, dt: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_ach_from_decay_f32(c0, c1, cOut, dt, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `ach_from_constant_injection` contract.
/// Calls `rm_energybasic_ach_from_constant_injection`.
public func achFromConstantInjection(rate: Double, conc: Double, cOut: Double, volume: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_ach_from_constant_injection(rate, conc, cOut, volume, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_ach_from_constant_injection_f32`.
public func achFromConstantInjection(rate: Float, conc: Float, cOut: Float, volume: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_ach_from_constant_injection_f32(rate, conc, cOut, volume, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `hdd_monthly_hitchin` contract.
/// Calls `rm_energybasic_hdd_monthly_hitchin`.
public func hddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_hdd_monthly_hitchin(tMean, base, k, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_hdd_monthly_hitchin_f32`.
public func hddMonthlyHitchin(tMean: Float, base: Float, k: Float, days: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_hdd_monthly_hitchin_f32(tMean, base, k, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// See the core `cdd_monthly_hitchin` contract.
/// Calls `rm_energybasic_cdd_monthly_hitchin`.
public func cddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_cdd_monthly_hitchin(tMean, base, k, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_cdd_monthly_hitchin_f32`.
public func cddMonthlyHitchin(tMean: Float, base: Float, k: Float, days: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_cdd_monthly_hitchin_f32(tMean, base, k, days, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Crank-Nicolson step of the 5R1C model; reads one building and one input, writes one state.
/// Calls `rm_energybasic_iso13790_5r1c_step_cn`.
public func iso137905r1cStepCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput) throws -> FiveROneCState {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_five_r_one_c_state()
    let status = rm_energybasic_iso13790_5r1c_step_cn([building.asC], dt, mass, [input.asC], &out, &detail)
    try checkStatus(status, detail)
    return FiveROneCState(out)
}

/// Calls `rm_energybasic_iso13790_5r1c_step_cn_f32`.
public func iso137905r1cStepCn(building: FiveROneCF32, dt: Float, mass: Float, input: FiveROneCInputF32) throws -> FiveROneCStateF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_five_r_one_c_state_f32()
    let status = rm_energybasic_iso13790_5r1c_step_cn_f32([building.asC], dt, mass, [input.asC], &out, &detail)
    try checkStatus(status, detail)
    return FiveROneCStateF32(out)
}

/// Exact step of the 5R1C mass node; reads one building and one input, writes one state.
/// Calls `rm_energybasic_iso13790_5r1c_step_exact`.
public func iso137905r1cStepExact(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput) throws -> FiveROneCState {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_five_r_one_c_state()
    let status = rm_energybasic_iso13790_5r1c_step_exact([building.asC], dt, mass, [input.asC], &out, &detail)
    try checkStatus(status, detail)
    return FiveROneCState(out)
}

/// Calls `rm_energybasic_iso13790_5r1c_step_exact_f32`.
public func iso137905r1cStepExact(building: FiveROneCF32, dt: Float, mass: Float, input: FiveROneCInputF32) throws -> FiveROneCStateF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_five_r_one_c_state_f32()
    let status = rm_energybasic_iso13790_5r1c_step_exact_f32([building.asC], dt, mass, [input.asC], &out, &detail)
    try checkStatus(status, detail)
    return FiveROneCStateF32(out)
}

/// Heat flow that holds the air at set_air over one Crank-Nicolson step of the 5R1C model.
/// Calls `rm_energybasic_iso13790_5r1c_demand_cn`.
public func iso137905r1cDemandCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput, setAir: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_iso13790_5r1c_demand_cn([building.asC], dt, mass, [input.asC], setAir, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_iso13790_5r1c_demand_cn_f32`.
public func iso137905r1cDemandCn(building: FiveROneCF32, dt: Float, mass: Float, input: FiveROneCInputF32, setAir: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_iso13790_5r1c_demand_cn_f32([building.asC], dt, mass, [input.asC], setAir, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Heating energy of a building for a year from 12 monthly means and 12 sigmas; writes one record.
/// Calls `rm_energybasic_heating_energy_year`.
public func heatingEnergyYear(meanTemperatures: [Double], dailySigmas: [Double], leapYear: Bool, tSet: Double, gains: Double, ua: Double, efficiency: Double) throws -> HeatingYear {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_heating_year()
    let status = rm_energybasic_heating_energy_year(meanTemperatures, meanTemperatures.count, dailySigmas, dailySigmas.count, leapYear ? 1 : 0, tSet, gains, ua, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return HeatingYear(out)
}

/// Calls `rm_energybasic_heating_energy_year_f32`.
public func heatingEnergyYear(meanTemperatures: [Float], dailySigmas: [Float], leapYear: Bool, tSet: Float, gains: Float, ua: Float, efficiency: Float) throws -> HeatingYearF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_heating_year_f32()
    let status = rm_energybasic_heating_energy_year_f32(meanTemperatures, meanTemperatures.count, dailySigmas, dailySigmas.count, leapYear ? 1 : 0, tSet, gains, ua, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return HeatingYearF32(out)
}

/// Heat and energy of a year from its degree days; writes one record.
/// Calls `rm_energybasic_heating_energy_from_degree_days`.
public func heatingEnergyFromDegreeDays(degreeDaysYear: Double, ua: Double, efficiency: Double) throws -> HeatingDegreeDays {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_heating_degree_days()
    let status = rm_energybasic_heating_energy_from_degree_days(degreeDaysYear, ua, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return HeatingDegreeDays(out)
}

/// Calls `rm_energybasic_heating_energy_from_degree_days_f32`.
public func heatingEnergyFromDegreeDays(degreeDaysYear: Float, ua: Float, efficiency: Float) throws -> HeatingDegreeDaysF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_energybasic_heating_degree_days_f32()
    let status = rm_energybasic_heating_energy_from_degree_days_f32(degreeDaysYear, ua, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return HeatingDegreeDaysF32(out)
}

/// Splits internal and solar gains into the air, surface and mass shares.
/// Calls `rm_energybasic_iso13790_gain_split`.
public func iso13790GainSplit(phiInt: Double, phiSol: Double, airFraction: Double, aM: Double, aT: Double, hW: Double, hSurface: Double) throws -> [Double] {
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: 3)
    let status = rm_energybasic_iso13790_gain_split(phiInt, phiSol, airFraction, aM, aT, hW, hSurface, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_iso13790_gain_split_f32`.
public func iso13790GainSplit(phiInt: Float, phiSol: Float, airFraction: Float, aM: Float, aT: Float, hW: Float, hSurface: Float) throws -> [Float] {
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: 3)
    let status = rm_energybasic_iso13790_gain_split_f32(phiInt, phiSol, airFraction, aM, aT, hW, hSurface, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Steady node temperatures of an N-node network.
/// Calls `rm_energybasic_rc_network_steady`.
public func rcNetworkSteady(capacitance: [Double], gOut: [Double], g: [Double], tOut: Double, heat: [Double]) throws -> [Double] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    try requireCount(heat, capacitance.count, "heat")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_steady(n, capacitance, gOut, g, tOut, heat, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc_network_steady_f32`.
public func rcNetworkSteady(capacitance: [Float], gOut: [Float], g: [Float], tOut: Float, heat: [Float]) throws -> [Float] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    try requireCount(heat, capacitance.count, "heat")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_steady_f32(n, capacitance, gOut, g, tOut, heat, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Time constants of an N-node network.
/// Calls `rm_energybasic_rc_network_time_constants`.
public func rcNetworkTimeConstants(capacitance: [Double], gOut: [Double], g: [Double]) throws -> [Double] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_time_constants(n, capacitance, gOut, g, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc_network_time_constants_f32`.
public func rcNetworkTimeConstants(capacitance: [Float], gOut: [Float], g: [Float]) throws -> [Float] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_time_constants_f32(n, capacitance, gOut, g, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Exact step of an N-node network.
/// Calls `rm_energybasic_rc_network_step_exact`.
public func rcNetworkStepExact(capacitance: [Double], gOut: [Double], g: [Double], dt: Double, state: [Double], tOut: Double, heat: [Double]) throws -> [Double] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    try requireCount(state, capacitance.count, "state")
    try requireCount(heat, capacitance.count, "heat")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_step_exact(n, capacitance, gOut, g, dt, state, tOut, heat, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc_network_step_exact_f32`.
public func rcNetworkStepExact(capacitance: [Float], gOut: [Float], g: [Float], dt: Float, state: [Float], tOut: Float, heat: [Float]) throws -> [Float] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    try requireCount(state, capacitance.count, "state")
    try requireCount(heat, capacitance.count, "heat")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_step_exact_f32(n, capacitance, gOut, g, dt, state, tOut, heat, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Crank-Nicolson step of an N-node network.
/// Calls `rm_energybasic_rc_network_step_cn`.
public func rcNetworkStepCn(capacitance: [Double], gOut: [Double], g: [Double], dt: Double, state: [Double], tOut: Double, heat: [Double]) throws -> [Double] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    try requireCount(state, capacitance.count, "state")
    try requireCount(heat, capacitance.count, "heat")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_step_cn(n, capacitance, gOut, g, dt, state, tOut, heat, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_rc_network_step_cn_f32`.
public func rcNetworkStepCn(capacitance: [Float], gOut: [Float], g: [Float], dt: Float, state: [Float], tOut: Float, heat: [Float]) throws -> [Float] {
    let n = capacitance.count
    try requireCount(gOut, capacitance.count, "g_out")
    try requireCount(g, capacitance.count * capacitance.count, "g")
    try requireCount(state, capacitance.count, "state")
    try requireCount(heat, capacitance.count, "heat")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: n)
    let status = rm_energybasic_rc_network_step_cn_f32(n, capacitance, gOut, g, dt, state, tOut, heat, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `wind_speed_power_law` result in caller units.
/// Calls `rm_energybasic_wind_speed_power_law`.
public func windSpeedPowerLaw(speedRef: Double, zRef: Double, z: Double, alpha: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_wind_speed_power_law(speedRef, zRef, z, alpha, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_wind_speed_power_law_f32`.
public func windSpeedPowerLaw(speedRef: Float, zRef: Float, z: Float, alpha: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_wind_speed_power_law_f32(speedRef, zRef, z, alpha, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `wind_speed_log_law` result in caller units.
/// Calls `rm_energybasic_wind_speed_log_law`.
public func windSpeedLogLaw(speedRef: Double, zRef: Double, z: Double, z0: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_wind_speed_log_law(speedRef, zRef, z, z0, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_wind_speed_log_law_f32`.
public func windSpeedLogLaw(speedRef: Float, zRef: Float, z: Float, z0: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_wind_speed_log_law_f32(speedRef, zRef, z, z0, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `wind_speed_site` result in caller units.
/// Calls `rm_energybasic_wind_speed_site`.
public func windSpeedSite(speedMet: Double, zMet: Double, alphaMet: Double, deltaMet: Double, z: Double, alpha: Double, delta: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_wind_speed_site(speedMet, zMet, alphaMet, deltaMet, z, alpha, delta, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_wind_speed_site_f32`.
public func windSpeedSite(speedMet: Float, zMet: Float, alphaMet: Float, deltaMet: Float, z: Float, alpha: Float, delta: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_wind_speed_site_f32(speedMet, zMet, alphaMet, deltaMet, z, alpha, delta, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `wind_pressure_at_height` result in caller units.
/// Calls `rm_energybasic_wind_pressure_at_height`.
public func windPressureAtHeight(rho: Double, cp: Double, speedRef: Double, zRef: Double, z: Double, alpha: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_wind_pressure_at_height(rho, cp, speedRef, zRef, z, alpha, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_wind_pressure_at_height_f32`.
public func windPressureAtHeight(rho: Float, cp: Float, speedRef: Float, zRef: Float, z: Float, alpha: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_wind_pressure_at_height_f32(rho, cp, speedRef, zRef, z, alpha, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `neutral_level` result; lengths count records.
/// Calls `rm_energybasic_neutral_level`.
public func neutralLevel(leaks: [Double], rhoOut: Double, g: Double, tIn: Double, tOut: Double) throws -> Double {
    try requireMultiple(leaks, 3, "leaks")
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_neutral_level(leaks, leaks.count / 3, rhoOut, g, tIn, tOut, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_neutral_level_f32`.
public func neutralLevel(leaks: [Float], rhoOut: Float, g: Float, tIn: Float, tOut: Float) throws -> Float {
    try requireMultiple(leaks, 3, "leaks")
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_neutral_level_f32(leaks, leaks.count / 3, rhoOut, g, tIn, tOut, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `degree_days_from_bins` result; lengths count records.
/// Calls `rm_energybasic_degree_days_from_bins`.
public func degreeDaysFromBins(binTemps: [Double], hours: [Double], base: Double, kind: Int32) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_degree_days_from_bins(binTemps, binTemps.count, hours, hours.count, base, kind, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_degree_days_from_bins_f32`.
public func degreeDaysFromBins(binTemps: [Float], hours: [Float], base: Float, kind: Int32) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_degree_days_from_bins_f32(binTemps, binTemps.count, hours, hours.count, base, kind, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Returns the core `bin_energy` result; lengths count records.
/// Calls `rm_energybasic_bin_energy`.
public func binEnergy(binTemps: [Double], hours: [Double], ua: Double, balance: Double, efficiency: Double) throws -> Double {
    var detail = rm_energybasic_error_detail()
    var out: Double = 0
    let status = rm_energybasic_bin_energy(binTemps, binTemps.count, hours, hours.count, ua, balance, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls `rm_energybasic_bin_energy_f32`.
public func binEnergy(binTemps: [Float], hours: [Float], ua: Float, balance: Float, efficiency: Float) throws -> Float {
    var detail = rm_energybasic_error_detail()
    var out: Float = 0
    let status = rm_energybasic_bin_energy_f32(binTemps, binTemps.count, hours, hours.count, ua, balance, efficiency, &out, &detail)
    try checkStatus(status, detail)
    return out
}

/// Calls core `rc1_simulate`; output buffers follow core write semantics; lengths count records.
/// Calls `rm_energybasic_rc1_simulate`.
public func rc1Simulate(r: Double, c: Double, dt: Double, t0: Double, tOut: [Double], q: [Double], out: inout [Double]) throws {
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_rc1_simulate(r, c, dt, t0, tOut, tOut.count, q, q.count, &out, out.count, &detail)
    try checkStatus(status, detail)
}

/// Calls `rm_energybasic_rc1_simulate_f32`.
public func rc1Simulate(r: Float, c: Float, dt: Float, t0: Float, tOut: [Float], q: [Float], out: inout [Float]) throws {
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_rc1_simulate_f32(r, c, dt, t0, tOut, tOut.count, q, q.count, &out, out.count, &detail)
    try checkStatus(status, detail)
}

/// Calls core `rc1_heat_for_setpoints`; output buffers follow core write semantics; lengths count records.
/// Calls `rm_energybasic_rc1_heat_for_setpoints`.
public func rc1HeatForSetpoints(r: Double, c: Double, dt: Double, t0: Double, tOut: [Double], tSet: [Double], out: inout [Double]) throws {
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_rc1_heat_for_setpoints(r, c, dt, t0, tOut, tOut.count, tSet, tSet.count, &out, out.count, &detail)
    try checkStatus(status, detail)
}

/// Calls `rm_energybasic_rc1_heat_for_setpoints_f32`.
public func rc1HeatForSetpoints(r: Float, c: Float, dt: Float, t0: Float, tOut: [Float], tSet: [Float], out: inout [Float]) throws {
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_rc1_heat_for_setpoints_f32(r, c, dt, t0, tOut, tOut.count, tSet, tSet.count, &out, out.count, &detail)
    try checkStatus(status, detail)
}

/// Calls core `temperature_bins`; output buffers follow core write semantics; lengths count records.
/// Calls `rm_energybasic_temperature_bins`.
public func temperatureBins(temps: [Double], lowest: Double, width: Double, out: inout [Double]) throws {
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_temperature_bins(temps, temps.count, lowest, width, &out, out.count, &detail)
    try checkStatus(status, detail)
}

/// Calls `rm_energybasic_temperature_bins_f32`.
public func temperatureBins(temps: [Float], lowest: Float, width: Float, out: inout [Float]) throws {
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_temperature_bins_f32(temps, temps.count, lowest, width, &out, out.count, &detail)
    try checkStatus(status, detail)
}

/// Calls core `stack_flows`; output buffers follow core write semantics; lengths count records.
/// Calls `rm_energybasic_stack_flows`.
public func stackFlows(leaks: [Double], rhoOut: Double, g: Double, tIn: Double, tOut: Double, out: inout [Double]) throws -> Double {
    try requireMultiple(leaks, 3, "leaks")
    var detail = rm_energybasic_error_detail()
    var inflow: Double = 0
    let status = rm_energybasic_stack_flows(leaks, leaks.count / 3, rhoOut, g, tIn, tOut, &out, out.count, &inflow, &detail)
    try checkStatus(status, detail)
    return inflow
}

/// Calls `rm_energybasic_stack_flows_f32`.
public func stackFlows(leaks: [Float], rhoOut: Float, g: Float, tIn: Float, tOut: Float, out: inout [Float]) throws -> Float {
    try requireMultiple(leaks, 3, "leaks")
    var detail = rm_energybasic_error_detail()
    var inflow: Float = 0
    let status = rm_energybasic_stack_flows_f32(leaks, leaks.count / 3, rhoOut, g, tIn, tOut, &out, out.count, &inflow, &detail)
    try checkStatus(status, detail)
    return inflow
}

/// Calls core `two_node_simulate`; output buffers follow core write semantics; lengths count records.
/// Calls `rm_energybasic_two_node_simulate`.
public func twoNodeSimulate(net: TwoNode, dt: Double, state: [Double], tOut: [Double], qAir: [Double], qMass: [Double], out: inout [Double]) throws {
    try requireMultiple(out, 2, "out")
    try requireCount(state, 2, "state")
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_two_node_simulate([net.asC], dt, state, tOut, tOut.count, qAir, qAir.count, qMass, qMass.count, &out, out.count / 2, &detail)
    try checkStatus(status, detail)
}

/// Calls `rm_energybasic_two_node_simulate_f32`.
public func twoNodeSimulate(net: TwoNodeF32, dt: Float, state: [Float], tOut: [Float], qAir: [Float], qMass: [Float], out: inout [Float]) throws {
    try requireMultiple(out, 2, "out")
    try requireCount(state, 2, "state")
    var detail = rm_energybasic_error_detail()
    let status = rm_energybasic_two_node_simulate_f32([net.asC], dt, state, tOut, tOut.count, qAir, qAir.count, qMass, qMass.count, &out, out.count / 2, &detail)
    try checkStatus(status, detail)
}

