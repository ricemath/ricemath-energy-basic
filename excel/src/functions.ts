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
