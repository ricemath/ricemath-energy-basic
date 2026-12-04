import { call, engine } from "./engine.ts";

/**
 * Returns the balance-point temperature from set point and gains.
 * @customfunction BALANCE_POINT
 * @param t_set Set temperature, finite, in the chosen temperature unit.
 * @param gains Mean gains, finite, in power units (for example W).
 * @param ua Heat loss coefficient, finite and greater than zero, in power per degree.
 * @returns Balance temperature in the same temperature unit.
 */
export function balance_point(t_set: number, gains: number, ua: number): number {
  return call(() => engine().f64.balancePoint(t_set, gains, ua));
}

/**
 * Estimates energy from degree days and a heat loss coefficient.
 * @customfunction DEGREE_DAY_ENERGY
 * @param ua Heat loss coefficient, finite and at least zero, in power per degree.
 * @param degree_days Degree days, finite and at least zero, in the temperature unit of ua.
 * @param efficiency Dimensionless efficiency, finite and greater than zero; may exceed one.
 * @returns Energy in the power unit times hours (Wh for W/K and kelvin days).
 */
export function degree_day_energy(ua: number, degree_days: number, efficiency: number): number {
  return call(() => engine().f64.degreeDayEnergy(ua, degree_days, efficiency));
}

/**
 * Returns the heat loss coefficient from metered energy and degree days.
 * @customfunction UA_FROM_ENERGY
 * @param energy Energy, finite and at least zero, in power units times hours (for example Wh).
 * @param degree_days Degree days, finite and greater than zero, for the same period as energy.
 * @param efficiency Dimensionless efficiency, finite and greater than zero; may exceed one.
 * @returns Heat loss coefficient in power per degree (W/K for Wh and kelvin days).
 */
export function ua_from_energy(energy: number, degree_days: number, efficiency: number): number {
  return call(() => engine().f64.uaFromEnergy(energy, degree_days, efficiency));
}

/**
 * Returns heating degree days for a linear daily temperature profile.
 * @customfunction HDD_SINGLE_TRIANGLE
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same temperature unit.
 * @param base Heating base, finite, in the same temperature unit.
 * @returns Heating degree days in temperature-days.
 */
export function hdd_single_triangle(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.hddSingleTriangle(t_min, t_max, base));
}

/**
 * Returns cooling degree days for a linear daily profile.
 * @customfunction CDD_SINGLE_TRIANGLE
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function cdd_single_triangle(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.cddSingleTriangle(t_min, t_max, base));
}

/**
 * Returns heating degree days for two linear half days.
 * @customfunction HDD_DOUBLE_TRIANGLE
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param t_min_next Next minimum, finite and at most t_max, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function hdd_double_triangle(
  t_min: number,
  t_max: number,
  t_min_next: number,
  base: number,
): number {
  return call(() => engine().f64.hddDoubleTriangle(t_min, t_max, t_min_next, base));
}

/**
 * Returns cooling degree days for two linear half days.
 * @customfunction CDD_DOUBLE_TRIANGLE
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param t_min_next Next minimum, finite and at most t_max, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function cdd_double_triangle(
  t_min: number,
  t_max: number,
  t_min_next: number,
  base: number,
): number {
  return call(() => engine().f64.cddDoubleTriangle(t_min, t_max, t_min_next, base));
}

/**
 * Returns heating degree days from the daily mean.
 * @customfunction HDD_MEAN
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function hdd_mean(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.hddMean(t_min, t_max, base));
}

/**
 * Returns cooling degree days from the daily mean.
 * @customfunction CDD_MEAN
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function cdd_mean(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.cddMean(t_min, t_max, base));
}

/**
 * Returns heating degree days by the Met Office method.
 * @customfunction HDD_MET_OFFICE
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function hdd_met_office(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.hddMetOffice(t_min, t_max, base));
}

/**
 * Returns cooling degree days by the Met Office method.
 * @customfunction CDD_MET_OFFICE
 * @param t_min Daily minimum, finite, in the chosen temperature unit.
 * @param t_max Daily maximum, finite and at least t_min, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @returns Degree days in temperature-days.
 */
export function cdd_met_office(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.cddMetOffice(t_min, t_max, base));
}

/**
 * Returns monthly heating degree days by Erbs.
 * @customfunction HDD_MONTHLY_ERBS
 * @param t_mean Monthly mean, finite, in the chosen temperature unit.
 * @param sigma Daily-mean standard deviation, finite and positive, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @param days Month length in days, finite and positive; a real number.
 * @returns Monthly degree days in temperature-days.
 */
export function hdd_monthly_erbs(
  t_mean: number,
  sigma: number,
  base: number,
  days: number,
): number {
  return call(() => engine().f64.hddMonthlyErbs(t_mean, sigma, base, days));
}

/**
 * Returns monthly cooling degree days by Erbs.
 * @customfunction CDD_MONTHLY_ERBS
 * @param t_mean Monthly mean, finite, in the chosen temperature unit.
 * @param sigma Daily-mean standard deviation, finite and positive, in the same unit.
 * @param base Base temperature, finite, in the same unit.
 * @param days Month length in days, finite and positive; a real number.
 * @returns Monthly degree days in temperature-days.
 */
export function cdd_monthly_erbs(
  t_mean: number,
  sigma: number,
  base: number,
  days: number,
): number {
  return call(() => engine().f64.cddMonthlyErbs(t_mean, sigma, base, days));
}

/**
 * Returns infiltration flow from effective leakage area.
 * @customfunction SHERMAN_GRIMSRUD_FLOW
 * @param ela Leakage area, finite and nonnegative; units match the coefficients.
 * @param dt Temperature difference, finite, either sign; units match the coefficients.
 * @param wind Wind speed, finite and nonnegative; units match the coefficients.
 * @param c_stack Stack coefficient, finite and nonnegative; caller supplies consistent units.
 * @param c_wind Wind coefficient, finite and nonnegative; caller supplies consistent units.
 * @returns Flow in the volume/time unit of the coefficients.
 */
export function sherman_grimsrud_flow(
  ela: number,
  dt: number,
  wind: number,
  c_stack: number,
  c_wind: number,
): number {
  return call(() => engine().f64.shermanGrimsrudFlow(ela, dt, wind, c_stack, c_wind));
}

/**
 * Returns infiltration flow with a shelter factor.
 * @customfunction ENHANCED_FLOW
 * @param c Flow coefficient, finite and nonnegative; units match the coefficients.
 * @param n Dimensionless exponent, finite, greater than zero and at most one.
 * @param dt Temperature difference, finite, either sign; units match the coefficients.
 * @param wind Wind speed, finite and nonnegative; units match the coefficients.
 * @param c_stack Stack coefficient, finite and nonnegative; caller supplies consistent units.
 * @param c_wind Wind coefficient, finite and nonnegative; caller supplies consistent units.
 * @param shelter Dimensionless shelter factor, finite and nonnegative.
 * @returns Flow in the volume/time unit of the coefficients.
 */
export function enhanced_flow(
  c: number,
  n: number,
  dt: number,
  wind: number,
  c_stack: number,
  c_wind: number,
  shelter: number,
): number {
  return call(() => engine().f64.enhancedFlow(c, n, dt, wind, c_stack, c_wind, shelter));
}

/**
 * Converts volume flow per second to air changes per hour.
 * @customfunction AIR_CHANGES_PER_HOUR
 * @param flow Volume flow per second, finite and nonnegative.
 * @param volume Volume in the same volume unit, finite and positive.
 * @returns Air changes per hour.
 */
export function air_changes_per_hour(flow: number, volume: number): number {
  return call(() => engine().f64.airChangesPerHour(flow, volume));
}

/**
 * Returns pressure from the stack effect.
 * @customfunction STACK_PRESSURE
 * @param rho_out Outside density, finite and positive (for example kg/m^3).
 * @param g Gravity, finite and positive (for example m/s^2).
 * @param height Height from the neutral plane, finite, either sign (for example m).
 * @param t_in Inside absolute temperature, finite and positive (for example K).
 * @param t_out Outside absolute temperature, finite and positive, in the same unit.
 * @returns Pressure in consistent units (Pa for SI inputs).
 */
export function stack_pressure(
  rho_out: number,
  g: number,
  height: number,
  t_in: number,
  t_out: number,
): number {
  return call(() => engine().f64.stackPressure(rho_out, g, height, t_in, t_out));
}

/**
 * Returns pressure from wind.
 * @customfunction WIND_PRESSURE
 * @param rho Density, finite and positive (for example kg/m^3).
 * @param cp Dimensionless pressure coefficient, finite, either sign.
 * @param speed Wind speed, finite and nonnegative (for example m/s).
 * @returns Pressure in consistent units (Pa for SI inputs).
 */
export function wind_pressure(rho: number, cp: number, speed: number): number {
  return call(() => engine().f64.windPressure(rho, cp, speed));
}

/**
 * Returns signed flow at a pressure difference.
 * @customfunction POWER_LAW_FLOW
 * @param c Flow coefficient, finite and nonnegative; volume/time per pressure^n.
 * @param n Dimensionless exponent, finite, greater than zero and at most one.
 * @param dp Pressure difference, finite, either sign; units match c.
 * @returns Signed volume flow per time, in the units of c.
 */
export function power_law_flow(c: number, n: number, dp: number): number {
  return call(() => engine().f64.powerLawFlow(c, n, dp));
}

/**
 * Fits flow against pressure by least squares in logarithms.
 * @customfunction POWER_LAW_FIT
 * @param dp Pressure range, read row by row; at least two finite positive values (for example Pa).
 * @param q Flow range, read row by row; same length, finite positive values (for example m^3/s).
 * @returns One row: c (flow at unit pressure), n (dimensionless), r_squared (dimensionless).
 */
export function power_law_fit(dp: number[][], q: number[][]): number[][] {
  return call(() => {
    const fit = engine().f64.powerLawFit(dp.flat(), q.flat());
    return [[fit.c, fit.n, fit.rSquared]];
  });
}
