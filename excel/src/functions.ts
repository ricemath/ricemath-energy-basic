import { EnergyBasicError } from "../../wasm/js/energy-basic.js";
import type { TwoNode } from "../../wasm/js/energy-basic.js";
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

function pairs(values: number[][]): [number, number][] {
  if (values.some((row): boolean => row.length !== 2))
    throw new EnergyBasicError(100, "bad_call", "", "expected pairs");
  return values.map((row): [number, number] => [row[0]!, row[1]!]);
}
function triples(values: number[][]): [number, number, number][] {
  if (values.some((row): boolean => row.length !== 3))
    throw new EnergyBasicError(100, "bad_call", "", "expected triples");
  return values.map((row): [number, number, number] => [row[0]!, row[1]!, row[2]!]);
}
function network(values: number[][]): TwoNode {
  const v = values.flat();
  if (v.length !== 5)
    throw new EnergyBasicError(100, "bad_call", "", "expected five network fields");
  return { cAir: v[0]!, cMass: v[1]!, gAirOut: v[2]!, gAirMass: v[3]!, gMassOut: v[4]! };
}
function selector<T>(value: number, table: readonly T[]): T {
  if (!Number.isInteger(value) || value < 0 || value >= table.length)
    throw new EnergyBasicError(100, "bad_call", "", "invalid selector");
  return table[value]!;
}
const kinds = Object.freeze(["heating", "cooling"] as const);
const methods = Object.freeze(["mean", "met_office", "single_sine"] as const);

/** Returns effective leakage area.
 * @customfunction LEAKAGE_AREA
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @param n Dimensionless exponent, finite, greater than zero and at most one.
 * @param dp_ref Reference pressure, finite and positive, in Pa.
 * @param rho Density, finite and positive, in kg/m^3.
 * @param cd Discharge coefficient, finite and positive, dimensionless.
 * @returns Area in m^2 for SI inputs.
 */
export function leakage_area(
  c: number,
  n: number,
  dp_ref: number,
  rho: number,
  cd: number,
): number {
  return call(() => engine().f64.leakageArea(c, n, dp_ref, rho, cd));
}

/** Combines stack and wind flows.
 * @customfunction SUPERPOSE_FLOWS
 * @param q_stack Stack flow magnitude, finite and nonnegative, in volume/time.
 * @param q_wind Wind flow magnitude, finite and nonnegative, in volume/time.
 * @param n Dimensionless exponent, finite, greater than zero and at most one.
 * @param b Interaction factor, finite, dimensionless.
 * @returns Volume flow per time.
 */
export function superpose_flows(q_stack: number, q_wind: number, n: number, b: number): number {
  return call(() => engine().f64.superposeFlows(q_stack, q_wind, n, b));
}

/** Returns the neutral height.
 * @customfunction NEUTRAL_LEVEL
 * @param leaks Nonempty rows [z, c, n]: finite height, nonnegative coefficient, exponent in (0,1].
 * @param rho_out Outside density, finite and positive, in kg/m^3.
 * @param g Gravity, finite and positive, in m/s^2.
 * @param t_in Inside absolute temperature, finite and positive, in K.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @returns Height in m.
 */
export function neutral_level(
  leaks: number[][],
  rho_out: number,
  g: number,
  t_in: number,
  t_out: number,
): number {
  return call(() => engine().f64.neutralLevel(triples(leaks), rho_out, g, t_in, t_out));
}

/** Returns inflow followed by per-opening outward flows.
 * @customfunction STACK_FLOWS
 * @param leaks Nonempty rows [z, c, n]: finite height, nonnegative coefficient, exponent in (0,1].
 * @param rho_out Outside density, finite and positive, in kg/m^3.
 * @param g Gravity, finite and positive, in m/s^2.
 * @param t_in Inside absolute temperature, finite and positive, in K.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @returns Column: total inflow, then signed opening flows in volume/time.
 */
export function stack_flows(
  leaks: number[][],
  rho_out: number,
  g: number,
  t_in: number,
  t_out: number,
): number[][] {
  return call(() =>
    engine()
      .f64.stackFlows(triples(leaks), rho_out, g, t_in, t_out)
      .map((v): number[] => [v]),
  );
}

/** Returns the one-node time constant.
 * @customfunction RC1_TIME_CONSTANT
 * @param r Resistance, finite and positive, in K/W.
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @returns Time in s.
 */
export function rc1_time_constant(r: number, c: number): number {
  return call(() => engine().f64.rc1TimeConstant(r, c));
}

/** Returns the steady node temperature.
 * @customfunction RC1_STEADY
 * @param r Resistance, finite and positive, in K/W.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @param q Heat input, finite, in W.
 * @returns Temperature in degrees.
 */
export function rc1_steady(r: number, t_out: number, q: number): number {
  return call(() => engine().f64.rc1Steady(r, t_out, q));
}

/** Advances one thermal step.
 * @customfunction RC1_STEP
 * @param r Resistance, finite and positive, in K/W.
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param t0 Initial temperature, finite, in degrees.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @param q Heat input, finite, in W.
 * @returns Temperature in degrees.
 */
export function rc1_step(
  r: number,
  c: number,
  dt: number,
  t0: number,
  t_out: number,
  q: number,
): number {
  return call(() => engine().f64.rc1Step(r, c, dt, t0, t_out, q));
}

/** Returns heat to reach a setpoint.
 * @customfunction RC1_HEAT_FOR_SETPOINT
 * @param r Resistance, finite and positive, in K/W.
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param t0 Initial temperature, finite, in degrees.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @param t_set Set temperature, finite, in degrees.
 * @returns Heat input in W.
 */
export function rc1_heat_for_setpoint(
  r: number,
  c: number,
  dt: number,
  t0: number,
  t_out: number,
  t_set: number,
): number {
  return call(() => engine().f64.rc1HeatForSetpoint(r, c, dt, t0, t_out, t_set));
}

/** Runs the one-node series; input ranges must have equal nonzero lengths.
 * @customfunction RC1_SIMULATE
 * @param r Resistance, finite and positive, in K/W.
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param t0 Initial temperature, finite, in degrees.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack. Range read row by row.
 * @param q Heat input, finite, in W. Range read row by row.
 * @returns Column of temperatures in degrees.
 */
export function rc1_simulate(
  r: number,
  c: number,
  dt: number,
  t0: number,
  t_out: number[][],
  q: number[][],
): number[][] {
  return call(() =>
    engine()
      .f64.rc1Simulate(r, c, dt, t0, t_out.flat(), q.flat())
      .map((v): number[] => [v]),
  );
}

/** Runs the one-node series; input ranges must have equal nonzero lengths.
 * @customfunction RC1_HEAT_FOR_SETPOINTS
 * @param r Resistance, finite and positive, in K/W.
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param t0 Initial temperature, finite, in degrees.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack. Range read row by row.
 * @param t_set Set temperature, finite, in degrees. Range read row by row.
 * @returns Column of heat inputs in W.
 */
export function rc1_heat_for_setpoints(
  r: number,
  c: number,
  dt: number,
  t0: number,
  t_out: number[][],
  t_set: number[][],
): number[][] {
  return call(() =>
    engine()
      .f64.rc1HeatForSetpoints(r, c, dt, t0, t_out.flat(), t_set.flat())
      .map((v): number[] => [v]),
  );
}

/** Evaluates the two-node thermal network.
 * @customfunction TWO_NODE_STEADY
 * @param net Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @param q_air Air heat input, finite, in W.
 * @param q_mass Mass heat input, finite, in W.
 * @returns One row: air, mass temperatures in degrees.
 */
export function two_node_steady(
  net: number[][],
  t_out: number,
  q_air: number,
  q_mass: number,
): number[][] {
  return call(() => [engine().f64.twoNodeSteady(network(net), t_out, q_air, q_mass)]);
}

/** Evaluates the two-node thermal network.
 * @customfunction TWO_NODE_TIME_CONSTANTS
 * @param net Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.
 * @returns One row: long, short time constants in s.
 */
export function two_node_time_constants(net: number[][]): number[][] {
  return call(() => [engine().f64.twoNodeTimeConstants(network(net))]);
}

/** Evaluates the two-node thermal network.
 * @customfunction TWO_NODE_STEP
 * @param net Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param state One pair [air, mass], finite temperatures in degrees.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @param q_air Air heat input, finite, in W.
 * @param q_mass Mass heat input, finite, in W.
 * @returns One row: air, mass temperatures in degrees.
 */
export function two_node_step(
  net: number[][],
  dt: number,
  state: number[][],
  t_out: number,
  q_air: number,
  q_mass: number,
): number[][] {
  return call(() => [
    engine().f64.twoNodeStep(network(net), dt, pairs([state.flat()])[0]!, t_out, q_air, q_mass),
  ]);
}

/** Evaluates the two-node thermal network.
 * @customfunction TWO_NODE_SIMULATE
 * @param net Five fields: c_air, c_mass (positive J/K), g_air_out, g_air_mass, g_mass_out (nonnegative W/K), all finite.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param state One pair [air, mass], finite temperatures in degrees.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack. Range read row by row.
 * @param q_air Air heat input, finite, in W. Range read row by row.
 * @param q_mass Mass heat input, finite, in W. Range read row by row.
 * @returns Rows: air, mass temperatures in degrees for each step; equal nonempty input lengths.
 */
export function two_node_simulate(
  net: number[][],
  dt: number,
  state: number[][],
  t_out: number[][],
  q_air: number[][],
  q_mass: number[][],
): number[][] {
  return call(() =>
    engine().f64.twoNodeSimulate(
      network(net),
      dt,
      pairs([state.flat()])[0]!,
      t_out.flat(),
      q_air.flat(),
      q_mass.flat(),
    ),
  );
}

/** Returns heating degree days by the single sine method.
 * @customfunction HDD_SINGLE_SINE
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @returns Degree days in temperature-days.
 */
export function hdd_single_sine(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.hddSingleSine(t_min, t_max, base));
}

/** Returns cooling degree days by the single sine method.
 * @customfunction CDD_SINGLE_SINE
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_single_sine(t_min: number, t_max: number, base: number): number {
  return call(() => engine().f64.cddSingleSine(t_min, t_max, base));
}

/** Returns heating degree days by the double sine method.
 * @customfunction HDD_DOUBLE_SINE
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param t_min_next Next minimum, finite and at most t_max, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @returns Degree days in temperature-days.
 */
export function hdd_double_sine(
  t_min: number,
  t_max: number,
  t_min_next: number,
  base: number,
): number {
  return call(() => engine().f64.hddDoubleSine(t_min, t_max, t_min_next, base));
}

/** Returns cooling degree days by the double sine method.
 * @customfunction CDD_DOUBLE_SINE
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param t_min_next Next minimum, finite and at most t_max, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_double_sine(
  t_min: number,
  t_max: number,
  t_min_next: number,
  base: number,
): number {
  return call(() => engine().f64.cddDoubleSine(t_min, t_max, t_min_next, base));
}

/** Returns cooling degree days by the single sine method with horizontal cutoff.
 * @customfunction CDD_SINGLE_SINE_HORIZONTAL
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @param upper Upper cutoff, finite and greater than base, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_single_sine_horizontal(
  t_min: number,
  t_max: number,
  base: number,
  upper: number,
): number {
  return call(() => engine().f64.cddSingleSineHorizontal(t_min, t_max, base, upper));
}

/** Returns cooling degree days by the single sine method with vertical cutoff.
 * @customfunction CDD_SINGLE_SINE_VERTICAL
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @param upper Upper cutoff, finite and greater than base, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_single_sine_vertical(
  t_min: number,
  t_max: number,
  base: number,
  upper: number,
): number {
  return call(() => engine().f64.cddSingleSineVertical(t_min, t_max, base, upper));
}

/** Returns cooling degree days by the double sine method with horizontal cutoff.
 * @customfunction CDD_DOUBLE_SINE_HORIZONTAL
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param t_min_next Next minimum, finite and at most t_max, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @param upper Upper cutoff, finite and greater than base, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_double_sine_horizontal(
  t_min: number,
  t_max: number,
  t_min_next: number,
  base: number,
  upper: number,
): number {
  return call(() => engine().f64.cddDoubleSineHorizontal(t_min, t_max, t_min_next, base, upper));
}

/** Returns cooling degree days by the double sine method with vertical cutoff.
 * @customfunction CDD_DOUBLE_SINE_VERTICAL
 * @param t_min Minimum, finite, in degrees.
 * @param t_max Maximum, finite and at least t_min, in degrees.
 * @param t_min_next Next minimum, finite and at most t_max, in degrees.
 * @param base Base temperature, finite, in degrees.
 * @param upper Upper cutoff, finite and greater than base, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_double_sine_vertical(
  t_min: number,
  t_max: number,
  t_min_next: number,
  base: number,
  upper: number,
): number {
  return call(() => engine().f64.cddDoubleSineVertical(t_min, t_max, t_min_next, base, upper));
}

/** Sums hourly degree days.
 * @customfunction HDD_HOURLY
 * @param temps Nonempty finite hourly temperature range in degrees, read row by row.
 * @param base Base temperature, finite, in degrees.
 * @returns Degree days in temperature-days.
 */
export function hdd_hourly(temps: number[][], base: number): number {
  return call(() => engine().f64.hddHourly(temps.flat(), base));
}

/** Sums hourly degree days.
 * @customfunction CDD_HOURLY
 * @param temps Nonempty finite hourly temperature range in degrees, read row by row.
 * @param base Base temperature, finite, in degrees.
 * @returns Degree days in temperature-days.
 */
export function cdd_hourly(temps: number[][], base: number): number {
  return call(() => engine().f64.cddHourly(temps.flat(), base));
}

/** Sums daily degree days.
 * @customfunction DEGREE_DAY_SUM
 * @param days Nonempty rows [minimum, maximum], finite degrees with maximum at least minimum.
 * @param base Base temperature, finite, in degrees.
 * @param kind Kind code: 0 heating, 1 cooling; finite whole number.
 * @param method Method code: 0 mean, 1 Met Office, 2 single sine; finite whole number.
 * @returns Degree days in temperature-days.
 */
export function degree_day_sum(
  days: number[][],
  base: number,
  kind: number,
  method: number,
): number {
  return call(() =>
    engine().f64.degreeDaySum(pairs(days), base, selector(kind, kinds), selector(method, methods)),
  );
}

/** Adds samples to existing bin hours.
 * @customfunction TEMPERATURE_BINS
 * @param temps Nonempty finite hourly temperature range in degrees, read row by row.
 * @param lowest Lowest bin edge, finite, in degrees.
 * @param width Bin width, finite and positive, in degrees.
 * @param hours Nonempty finite nonnegative hour range, read row by row; bins retain existing counts.
 * @returns Column of updated hours.
 */
export function temperature_bins(
  temps: number[][],
  lowest: number,
  width: number,
  hours: number[][],
): number[][] {
  return call(() =>
    engine()
      .f64.temperatureBins(temps.flat(), lowest, width, hours.flat())
      .map((v): number[] => [v]),
  );
}

/** Computes degree days from bins.
 * @customfunction DEGREE_DAYS_FROM_BINS
 * @param bin_temps Nonempty finite representative bin temperatures in degrees, same length as hours.
 * @param hours Nonempty finite nonnegative hour range, read row by row; bins retain existing counts.
 * @param base Base temperature, finite, in degrees.
 * @param kind Kind code: 0 heating, 1 cooling; finite whole number.
 * @returns Degree days in temperature-days.
 */
export function degree_days_from_bins(
  bin_temps: number[][],
  hours: number[][],
  base: number,
  kind: number,
): number {
  return call(() =>
    engine().f64.degreeDaysFromBins(bin_temps.flat(), hours.flat(), base, selector(kind, kinds)),
  );
}

/** Computes heating energy from bins.
 * @customfunction BIN_ENERGY
 * @param bin_temps Nonempty finite representative bin temperatures in degrees, same length as hours.
 * @param hours Nonempty finite nonnegative hour range, read row by row; bins retain existing counts.
 * @param ua Heat loss coefficient, finite and nonnegative, in W/K.
 * @param balance Balance temperature, finite, in degrees.
 * @param efficiency Efficiency, finite and positive, dimensionless.
 * @returns Energy in Wh for SI inputs.
 */
export function bin_energy(
  bin_temps: number[][],
  hours: number[][],
  ua: number,
  balance: number,
  efficiency: number,
): number {
  return call(() =>
    engine().f64.binEnergy(bin_temps.flat(), hours.flat(), ua, balance, efficiency),
  );
}

/** Returns enhanced infiltration flow.
 * @customfunction ENHANCED_FLOW
 * @param c Capacity (J/K) or flow coefficient (volume/time/pressure^n), finite and positive for RC; nonnegative for leakage.
 * @param n Dimensionless exponent, finite, greater than zero and at most one.
 * @param dt Time step, finite and nonnegative (positive for setpoints), in s.
 * @param wind Wind speed, finite and nonnegative, in coefficient units.
 * @param c_stack Stack coefficient, finite and nonnegative, in consistent units.
 * @param c_wind Wind coefficient, finite and nonnegative, in consistent units.
 * @param shelter Shelter factor, finite and nonnegative, dimensionless.
 * @returns Volume flow per time.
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

/** Returns stack pressure.
 * @customfunction STACK_PRESSURE
 * @param rho_out Outside density, finite and positive, in kg/m^3.
 * @param g Gravity, finite and positive, in m/s^2.
 * @param height Height above neutral level, finite, in m.
 * @param t_in Inside absolute temperature, finite and positive, in K.
 * @param t_out Outside temperature, finite, in degrees; absolute positive K for stack.
 * @returns Pressure in Pa for SI inputs.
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
