/** Status kind constants; full codes also encode the C argument position. */
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3; PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export class EnergyBasicError extends Error {
  name: string;
  code: number;
  status: number;
  statusName: string;
  position: number;
  field: string;
  reason: string;
  constructor(code: number, statusName: string, field?: string, reason?: string);
}
export interface TwoNode {
  cAir: number;
  cMass: number;
  gAirOut: number;
  gAirMass: number;
  gMassOut: number;
}
export interface FiveRoneC { hVe: number; hIs: number; hW: number; hMs: number; hEm: number; cM: number; }
export interface FiveRoneCInput { tSup: number; tExt: number; phiAir: number; phiSurface: number; phiMass: number; }
export interface RcNetwork { capacitance: number[]; gOut: number[]; g: number[][]; }
export interface PowerLawFit { c: number; n: number; rSquared: number; }
export interface DegreeDayRegression { intercept: number; slope: number; rSquared: number; }
export interface VariableBaseFit extends DegreeDayRegression { base: number; }
/** A nominal value with its standard deviation, for the measured call. */
export interface Measure { value: number; stdDev: number; }
/** Result of the measured call: independent inputs, with the gradient in argument order. */
export interface Measured { value: number; stdDev: number; gradient: number[]; warnings: string[]; }
/** Results of a measured call with several outputs; an output with no uncertainty is null. */
export type MeasuredList = (Measured | null)[] & { warnings: string[]; unavailable: { index: number; reason: string }[] };
/** Inputs of `heatingEnergyYear`: arrays start with January; temperatures in degC, gains in W, ua in W/K. */
export interface HeatingYearInput {
  meanTemperatures: number[]; dailySigmas: number[]; leapYear: boolean;
  tSet: number; gains: number; ua: number; efficiency: number;
}
/** Result of `heatingEnergyYear`: degree days in K d, energy and heat in kWh, power in W. */
export interface HeatingYear {
  baseTemperature: number; degreeDays: number[]; degreeDaysYear: number;
  energyKwhMonths: number[]; energyKwhYear: number; heatKwhYear: number; meanPowerW: number;
}
/** Inputs of `heatingEnergyFromDegreeDays`. */
export interface HeatingDegreeDaysInput { degreeDaysYear: number; ua: number; efficiency: number; }
/** Result of `heatingEnergyFromDegreeDays`, in kWh. */
export interface HeatingDegreeDays { heatKwh: number; energyKwh: number; }
export interface Functions {
  hddMonthlyHitchin(a: number, b: number, c: number, d: number): number;
  hddMonthlyHitchin(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure): Measured;
  cddMonthlyHitchin(a: number, b: number, c: number, d: number): number;
  cddMonthlyHitchin(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure): Measured;
  windSpeedPowerLaw(a: number, b: number, c: number, d: number): number;
  windSpeedPowerLaw(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure): Measured;
  windSpeedLogLaw(a: number, b: number, c: number, d: number): number;
  windSpeedLogLaw(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure): Measured;
  windSpeedSite(a: number, b: number, c: number, d: number, e: number, f: number, g: number): number;
  windSpeedSite(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure, e: number | Measure, f: number | Measure, g: number | Measure): Measured;
  windPressureAtHeight(a: number, b: number, c: number, d: number, e: number, f: number): number;
  windPressureAtHeight(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure, e: number | Measure, f: number | Measure): Measured;
  achFromDecay(a: number, b: number, c: number, d: number): number;
  achFromDecay(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure): Measured;
  achFromConstantInjection(a: number, b: number, c: number, d: number): number;
  achFromConstantInjection(a: number | Measure, b: number | Measure, c: number | Measure, d: number | Measure): Measured;
  degreeDaysHitchinMonths(months: [number, number][], base: number, k: number, kind: number): number;
  achFromDecaySeries(times: number[], conc: number[], cOut: number): number;
  degreeDayRegression(temps: number[], energy: number[], base: number, kind: number): DegreeDayRegression;
  variableBaseFit(temps: number[], energy: number[], kind: number, baseLo: number, baseHi: number, steps: number): VariableBaseFit;
  neutralLevel(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number): number;
  stackFlows(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number): number[];
  stackFlows(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number, out: number[]): number;
  rc1Simulate(r: number, c: number, dt: number, t0: number, tOut: number[], q: number[], out?: number[]): number[];
  rc1HeatForSetpoints(r: number, c: number, dt: number, t0: number, tOut: number[], tSet: number[], out?: number[]): number[];
  fiveR1cStepCn(b: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput): [number, number, number, number];
  fiveR1cStepExact(b: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput): [number, number, number, number];
  fiveR1cDemandCn(b: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput, setAir: number): number;
  iso13790GainSplit(phiInt: number, phiSol: number, airFraction: number, aM: number, aT: number, hW: number, hSurface: number): [number, number, number];
  iso13790GainSplit(phiInt: number | Measure, phiSol: number | Measure, airFraction: number | Measure, aM: number | Measure, aT: number | Measure, hW: number | Measure, hSurface: number | Measure): MeasuredList;
  rcNetworkSteady(net: RcNetwork, tOut: number, heat: number[]): number[];
  rcNetworkTimeConstants(net: RcNetwork): number[];
  rcNetworkStepExact(net: RcNetwork, dt: number, state: number[], tOut: number, heat: number[]): number[];
  rcNetworkStepCn(net: RcNetwork, dt: number, state: number[], tOut: number, heat: number[]): number[];
  twoNodeSimulate(net: TwoNode, dt: number, state: [number, number], tOut: number[], qAir: number[], qMass: number[], out?: [number, number][]): [number, number][];
  temperatureBins(temps: number[], lowest: number, width: number, hours: number[]): number[];
  degreeDaysFromBins(temps: number[], hours: number[], base: number, kind: number | "heating" | "cooling"): number;
  binEnergy(temps: number[], hours: number[], ua: number, balance: number, efficiency: number): number;

  call(name: string, args: number[]): Float64Array;
  cddSingleTriangle(tMin: number, tMax: number, base: number): number;
  cddSingleTriangle(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  hddDoubleTriangle(tMin: number, tMax: number, tMinNext: number, base: number): number;
  hddDoubleTriangle(tMin: number | Measure, tMax: number | Measure, tMinNext: number | Measure, base: number | Measure): Measured;
  cddDoubleTriangle(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddDoubleTriangle(tMin: number | Measure, tMax: number | Measure, tMinNext: number | Measure, base: number | Measure): Measured;
  hddSingleTriangle(tMin: number, tMax: number, base: number): number;
  hddSingleTriangle(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  hddMean(tMin: number, tMax: number, base: number): number;
  hddMean(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  cddMean(tMin: number, tMax: number, base: number): number;
  cddMean(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  hddMetOffice(tMin: number, tMax: number, base: number): number;
  hddMetOffice(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  cddMetOffice(tMin: number, tMax: number, base: number): number;
  cddMetOffice(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  hddSingleSine(tMin: number, tMax: number, base: number): number;
  hddSingleSine(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  cddSingleSine(tMin: number, tMax: number, base: number): number;
  cddSingleSine(tMin: number | Measure, tMax: number | Measure, base: number | Measure): Measured;
  hddDoubleSine(tMin: number, tMax: number, tMinNext: number, base: number): number;
  hddDoubleSine(tMin: number | Measure, tMax: number | Measure, tMinNext: number | Measure, base: number | Measure): Measured;
  cddDoubleSine(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddDoubleSine(tMin: number | Measure, tMax: number | Measure, tMinNext: number | Measure, base: number | Measure): Measured;
  cddSingleSineHorizontal(tMin: number, tMax: number, base: number, upper: number): number;
  cddSingleSineHorizontal(tMin: number | Measure, tMax: number | Measure, base: number | Measure, upper: number | Measure): Measured;
  cddSingleSineVertical(tMin: number, tMax: number, base: number, upper: number): number;
  cddSingleSineVertical(tMin: number | Measure, tMax: number | Measure, base: number | Measure, upper: number | Measure): Measured;
  cddDoubleSineHorizontal(tMin: number, tMax: number, tMinNext: number, base: number, upper: number): number;
  cddDoubleSineHorizontal(tMin: number | Measure, tMax: number | Measure, tMinNext: number | Measure, base: number | Measure, upper: number | Measure): Measured;
  cddDoubleSineVertical(tMin: number, tMax: number, tMinNext: number, base: number, upper: number): number;
  cddDoubleSineVertical(tMin: number | Measure, tMax: number | Measure, tMinNext: number | Measure, base: number | Measure, upper: number | Measure): Measured;
  hddMonthlyErbs(tMean: number, sigma: number, base: number, days: number): number;
  hddMonthlyErbs(tMean: number | Measure, sigma: number | Measure, base: number | Measure, days: number | Measure): Measured;
  cddMonthlyErbs(tMean: number, sigma: number, base: number, days: number): number;
  cddMonthlyErbs(tMean: number | Measure, sigma: number | Measure, base: number | Measure, days: number | Measure): Measured;
  balancePoint(tSet: number, gains: number, ua: number): number;
  balancePoint(tSet: number | Measure, gains: number | Measure, ua: number | Measure): Measured;
  degreeDayEnergy(ua: number, degreeDays: number, efficiency: number): number;
  degreeDayEnergy(ua: number | Measure, degreeDays: number | Measure, efficiency: number | Measure): Measured;
  uaFromEnergy(energy: number, degreeDays: number, efficiency: number): number;
  uaFromEnergy(energy: number | Measure, degreeDays: number | Measure, efficiency: number | Measure): Measured;
  rc1TimeConstant(r: number, c: number): number;
  rc1TimeConstant(r: number | Measure, c: number | Measure): Measured;
  rc1Steady(r: number, tOut: number, q: number): number;
  rc1Steady(r: number | Measure, tOut: number | Measure, q: number | Measure): Measured;
  rc1Step(r: number, c: number, dt: number, t0: number, tOut: number, q: number): number;
  rc1Step(r: number | Measure, c: number | Measure, dt: number | Measure, t0: number | Measure, tOut: number | Measure, q: number | Measure): Measured;
  rc1HeatForSetpoint(r: number, c: number, dt: number, t0: number, tOut: number, tSet: number): number;
  rc1HeatForSetpoint(r: number | Measure, c: number | Measure, dt: number | Measure, t0: number | Measure, tOut: number | Measure, tSet: number | Measure): Measured;
  shermanGrimsrudFlow(ela: number, dt: number, wind: number, cStack: number, cWind: number): number;
  shermanGrimsrudFlow(ela: number | Measure, dt: number | Measure, wind: number | Measure, cStack: number | Measure, cWind: number | Measure): Measured;
  enhancedFlow(c: number, n: number, dt: number, wind: number, cStack: number, cWind: number, shelter: number): number;
  enhancedFlow(c: number | Measure, n: number | Measure, dt: number | Measure, wind: number | Measure, cStack: number | Measure, cWind: number | Measure, shelter: number | Measure): Measured;
  airChangesPerHour(flow: number, volume: number): number;
  airChangesPerHour(flow: number | Measure, volume: number | Measure): Measured;
  stackPressure(rhoOut: number, g: number, height: number, tIn: number, tOut: number): number;
  stackPressure(rhoOut: number | Measure, g: number | Measure, height: number | Measure, tIn: number | Measure, tOut: number | Measure): Measured;
  windPressure(rho: number, cp: number, speed: number): number;
  windPressure(rho: number | Measure, cp: number | Measure, speed: number | Measure): Measured;
  powerLawFlow(c: number, n: number, dp: number): number;
  powerLawFlow(c: number | Measure, n: number | Measure, dp: number | Measure): Measured;
  leakageArea(c: number, n: number, dpRef: number, rho: number, cd: number): number;
  leakageArea(c: number | Measure, n: number | Measure, dpRef: number | Measure, rho: number | Measure, cd: number | Measure): Measured;
  superposeFlows(qStack: number, qWind: number, n: number, b: number): number;
  superposeFlows(qStack: number | Measure, qWind: number | Measure, n: number | Measure, b: number | Measure): Measured;
  twoNodeSteady(net: TwoNode, tOut: number, qAir: number, qMass: number): [number, number];
  twoNodeTimeConstants(net: TwoNode): [number, number];
  twoNodeStep(net: TwoNode, dt: number, state: [number, number], tOut: number, qAir: number, qMass: number): [number, number];
  powerLawFit(dp: number[], q: number[]): PowerLawFit;
  hddHourly(temps: number[], base: number): number;
  cddHourly(temps: number[], base: number): number;
  heatingEnergyYear(input: HeatingYearInput): HeatingYear;
  heatingEnergyFromDegreeDays(input: HeatingDegreeDaysInput): HeatingDegreeDays;
  degreeDaySum(days: [number, number][], base: number, kind: "heating" | "cooling", method: "mean" | "met_office" | "single_sine"): number;
}
export interface EnergyBasic {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads energy-basic.wasm packaged next to the .js file. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<EnergyBasic>;
