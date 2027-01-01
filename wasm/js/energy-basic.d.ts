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
// BEGIN NUMBER FORMS
/** An exact signed 64-bit input, or a ratio of signed 64-bit integers. */
export interface Ratio { num: bigint; den: bigint; }
export type ExactInput = bigint | Ratio;
export type ExactFields<T> = { [K in keyof T]: T[K] extends number ? ExactInput
  : T[K] extends number[] ? ExactInput[] : T[K] };
export interface Functions {
  balancePointF32(tSet: number, gains: number, ua: number): number;
  balancePointRatio(tSet: ExactInput, gains: ExactInput, ua: ExactInput): Ratio;
  degreeDayEnergyF32(ua: number, degreeDays: number, efficiency: number): number;
  degreeDayEnergyRatio(ua: ExactInput, degreeDays: ExactInput, efficiency: ExactInput): Ratio;
  uaFromEnergyF32(energy: number, degreeDays: number, efficiency: number): number;
  uaFromEnergyRatio(energy: ExactInput, degreeDays: ExactInput, efficiency: ExactInput): Ratio;
  hddSingleTriangleF32(tMin: number, tMax: number, base: number): number;
  hddSingleTriangleRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  cddSingleTriangleF32(tMin: number, tMax: number, base: number): number;
  cddSingleTriangleRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  hddDoubleTriangleF32(tMin: number, tMax: number, tMinNext: number, base: number): number;
  hddDoubleTriangleRatio(tMin: ExactInput, tMax: ExactInput, tMinNext: ExactInput, base: ExactInput): number;
  cddDoubleTriangleF32(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddDoubleTriangleRatio(tMin: ExactInput, tMax: ExactInput, tMinNext: ExactInput, base: ExactInput): number;
  hddMeanF32(tMin: number, tMax: number, base: number): number;
  hddMeanRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  cddMeanF32(tMin: number, tMax: number, base: number): number;
  cddMeanRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  hddMetOfficeF32(tMin: number, tMax: number, base: number): number;
  hddMetOfficeRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  cddMetOfficeF32(tMin: number, tMax: number, base: number): number;
  cddMetOfficeRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  powerLawFitF32(dp: number[], q: number[]): PowerLawFit;
  powerLawFitRatio(dp: ExactInput[], q: ExactInput[]): PowerLawFit;
  degreeDayRegressionF32(temps: number[], energy: number[], base: number, kind: number): DegreeDayRegression;
  degreeDayRegressionRatio(temps: ExactInput[], energy: ExactInput[], base: ExactInput, kind: number): DegreeDayRegression;
  variableBaseFitF32(temps: number[], energy: number[], kind: number, baseLo: number, baseHi: number, steps: number): VariableBaseFit;
  variableBaseFitRatio(temps: ExactInput[], energy: ExactInput[], kind: number, baseLo: ExactInput, baseHi: ExactInput, steps: number): VariableBaseFit;
  shermanGrimsrudFlowF32(ela: number, dt: number, wind: number, cStack: number, cWind: number): number;
  shermanGrimsrudFlowRatio(ela: ExactInput, dt: ExactInput, wind: ExactInput, cStack: ExactInput, cWind: ExactInput): number;
  enhancedFlowF32(c: number, n: number, dt: number, wind: number, cStack: number, cWind: number, shelter: number): number;
  enhancedFlowRatio(c: ExactInput, n: ExactInput, dt: ExactInput, wind: ExactInput, cStack: ExactInput, cWind: ExactInput, shelter: ExactInput): number;
  airChangesPerHourF32(flow: number, volume: number): number;
  airChangesPerHourRatio(flow: ExactInput, volume: ExactInput): Ratio;
  achFromDecayF32(a: number, b: number, c: number, d: number): number;
  achFromDecayRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput): number;
  achFromDecaySeriesF32(times: number[], conc: number[], cOut: number): number;
  achFromDecaySeriesRatio(times: ExactInput[], conc: ExactInput[], cOut: ExactInput): number;
  achFromConstantInjectionF32(a: number, b: number, c: number, d: number): number;
  achFromConstantInjectionRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput): Ratio;
  fiveR1cStepCnF32(b: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput): [number, number, number, number];
  fiveR1cStepCnRatio(b: ExactFields<FiveRoneC>, dt: ExactInput, mass: ExactInput, input: ExactFields<FiveRoneCInput>): [number, number, number, number];
  fiveR1cStepExactF32(b: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput): [number, number, number, number];
  fiveR1cStepExactRatio(b: ExactFields<FiveRoneC>, dt: ExactInput, mass: ExactInput, input: ExactFields<FiveRoneCInput>): [number, number, number, number];
  fiveR1cDemandCnF32(b: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput, setAir: number): number;
  fiveR1cDemandCnRatio(b: ExactFields<FiveRoneC>, dt: ExactInput, mass: ExactInput, input: ExactFields<FiveRoneCInput>, setAir: ExactInput): number;
  iso13790GainSplitF32(phiInt: number, phiSol: number, airFraction: number, aM: number, aT: number, hW: number, hSurface: number): [number, number, number];
  iso13790GainSplitRatio(phiInt: ExactInput, phiSol: ExactInput, airFraction: ExactInput, aM: ExactInput, aT: ExactInput, hW: ExactInput, hSurface: ExactInput): [number, number, number];
  hddMonthlyErbsF32(tMean: number, sigma: number, base: number, days: number): number;
  hddMonthlyErbsRatio(tMean: ExactInput, sigma: ExactInput, base: ExactInput, days: ExactInput): number;
  cddMonthlyErbsF32(tMean: number, sigma: number, base: number, days: number): number;
  cddMonthlyErbsRatio(tMean: ExactInput, sigma: ExactInput, base: ExactInput, days: ExactInput): number;
  hddMonthlyHitchinF32(a: number, b: number, c: number, d: number): number;
  hddMonthlyHitchinRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput): number;
  cddMonthlyHitchinF32(a: number, b: number, c: number, d: number): number;
  cddMonthlyHitchinRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput): number;
  degreeDaysHitchinMonthsF32(months: [number, number][], base: number, k: number, kind: number): number;
  degreeDaysHitchinMonthsRatio(months: [ExactInput, ExactInput][], base: ExactInput, k: ExactInput, kind: number): number;
  stackPressureF32(rhoOut: number, g: number, height: number, tIn: number, tOut: number): number;
  stackPressureRatio(rhoOut: ExactInput, g: ExactInput, height: ExactInput, tIn: ExactInput, tOut: ExactInput): Ratio;
  windPressureF32(rho: number, cp: number, speed: number): number;
  windPressureRatio(rho: ExactInput, cp: ExactInput, speed: ExactInput): Ratio;
  windSpeedPowerLawF32(a: number, b: number, c: number, d: number): number;
  windSpeedPowerLawRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput): number;
  windSpeedLogLawF32(a: number, b: number, c: number, d: number): number;
  windSpeedLogLawRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput): number;
  windSpeedSiteF32(a: number, b: number, c: number, d: number, e: number, f: number, g: number): number;
  windSpeedSiteRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput, e: ExactInput, f: ExactInput, g: ExactInput): number;
  windPressureAtHeightF32(a: number, b: number, c: number, d: number, e: number, f: number): number;
  windPressureAtHeightRatio(a: ExactInput, b: ExactInput, c: ExactInput, d: ExactInput, e: ExactInput, f: ExactInput): number;
  powerLawFlowF32(c: number, n: number, dp: number): number;
  powerLawFlowRatio(c: ExactInput, n: ExactInput, dp: ExactInput): number;
  leakageAreaF32(c: number, n: number, dpRef: number, rho: number, cd: number): number;
  leakageAreaRatio(c: ExactInput, n: ExactInput, dpRef: ExactInput, rho: ExactInput, cd: ExactInput): number;
  superposeFlowsF32(qStack: number, qWind: number, n: number, b: number): number;
  superposeFlowsRatio(qStack: ExactInput, qWind: ExactInput, n: ExactInput, b: ExactInput): number;
  neutralLevelF32(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number): number;
  neutralLevelRatio(leaks: [ExactInput, ExactInput, ExactInput][], rhoOut: ExactInput, g: ExactInput, tIn: ExactInput, tOut: ExactInput): number;
  stackFlowsF32(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number): number[];
  stackFlowsF32(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number, out: number[]): number;
  rc1TimeConstantF32(r: number, c: number): number;
  rc1TimeConstantRatio(r: ExactInput, c: ExactInput): Ratio;
  rc1SteadyF32(r: number, tOut: number, q: number): number;
  rc1SteadyRatio(r: ExactInput, tOut: ExactInput, q: ExactInput): Ratio;
  rc1StepF32(r: number, c: number, dt: number, t0: number, tOut: number, q: number): number;
  rc1StepRatio(r: ExactInput, c: ExactInput, dt: ExactInput, t0: ExactInput, tOut: ExactInput, q: ExactInput): number;
  rc1HeatForSetpointF32(r: number, c: number, dt: number, t0: number, tOut: number, tSet: number): number;
  rc1HeatForSetpointRatio(r: ExactInput, c: ExactInput, dt: ExactInput, t0: ExactInput, tOut: ExactInput, tSet: ExactInput): number;
  rc1SimulateF32(r: number, c: number, dt: number, t0: number, tOut: number[], q: number[], out?: number[]): number[];
  rc1HeatForSetpointsF32(r: number, c: number, dt: number, t0: number, tOut: number[], tSet: number[], out?: number[]): number[];
  twoNodeSteadyF32(net: TwoNode, tOut: number, qAir: number, qMass: number): [number, number];
  twoNodeSteadyRatio(net: ExactFields<TwoNode>, tOut: ExactInput, qAir: ExactInput, qMass: ExactInput): [number, number];
  twoNodeTimeConstantsF32(net: TwoNode): [number, number];
  twoNodeStepF32(net: TwoNode, dt: number, state: [number, number], tOut: number, qAir: number, qMass: number): [number, number];
  twoNodeStepRatio(net: ExactFields<TwoNode>, dt: ExactInput, state: [ExactInput, ExactInput], tOut: ExactInput, qAir: ExactInput, qMass: ExactInput): [number, number];
  twoNodeSimulateF32(net: TwoNode, dt: number, state: [number, number], tOut: number[], qAir: number[], qMass: number[], out?: [number, number][]): [number, number][];
  twoNodeSimulateRatio(net: ExactFields<TwoNode>, dt: ExactInput, state: [ExactInput, ExactInput], tOut: ExactInput[], qAir: ExactInput[], qMass: ExactInput[], out?: [number, number][]): [number, number][];
  rcNetworkSteadyF32(net: RcNetwork, tOut: number, heat: number[]): number[];
  rcNetworkTimeConstantsF32(net: RcNetwork): number[];
  rcNetworkStepExactF32(net: RcNetwork, dt: number, state: number[], tOut: number, heat: number[]): number[];
  rcNetworkStepCnF32(net: RcNetwork, dt: number, state: number[], tOut: number, heat: number[]): number[];
  hddHourlyF32(temps: number[], base: number): number;
  hddHourlyRatio(temps: ExactInput[], base: ExactInput): number;
  cddHourlyF32(temps: number[], base: number): number;
  cddHourlyRatio(temps: ExactInput[], base: ExactInput): number;
  degreeDaySumF32(days: [number, number][], base: number, kind: "heating" | "cooling", method: "mean" | "met_office" | "single_sine"): number;
  degreeDaySumRatio(days: [ExactInput, ExactInput][], base: ExactInput, kind: "heating" | "cooling", method: "mean" | "met_office" | "single_sine"): number;
  temperatureBinsF32(temps: number[], lowest: number, width: number, hours: number[]): number[];
  degreeDaysFromBinsF32(temps: number[], hours: number[], base: number, kind: number | "heating" | "cooling"): number;
  degreeDaysFromBinsRatio(temps: ExactInput[], hours: ExactInput[], base: ExactInput, kind: number | "heating" | "cooling"): number;
  binEnergyF32(temps: number[], hours: number[], ua: number, balance: number, efficiency: number): number;
  binEnergyRatio(temps: ExactInput[], hours: ExactInput[], ua: ExactInput, balance: ExactInput, efficiency: ExactInput): number;
  hddSingleSineF32(tMin: number, tMax: number, base: number): number;
  hddSingleSineRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  cddSingleSineF32(tMin: number, tMax: number, base: number): number;
  cddSingleSineRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput): number;
  hddDoubleSineF32(tMin: number, tMax: number, tMinNext: number, base: number): number;
  hddDoubleSineRatio(tMin: ExactInput, tMax: ExactInput, tMinNext: ExactInput, base: ExactInput): number;
  cddDoubleSineF32(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddDoubleSineRatio(tMin: ExactInput, tMax: ExactInput, tMinNext: ExactInput, base: ExactInput): number;
  cddSingleSineHorizontalF32(tMin: number, tMax: number, base: number, upper: number): number;
  cddSingleSineHorizontalRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput, upper: ExactInput): number;
  cddSingleSineVerticalF32(tMin: number, tMax: number, base: number, upper: number): number;
  cddSingleSineVerticalRatio(tMin: ExactInput, tMax: ExactInput, base: ExactInput, upper: ExactInput): number;
  cddDoubleSineHorizontalF32(tMin: number, tMax: number, tMinNext: number, base: number, upper: number): number;
  cddDoubleSineHorizontalRatio(tMin: ExactInput, tMax: ExactInput, tMinNext: ExactInput, base: ExactInput, upper: ExactInput): number;
  cddDoubleSineVerticalF32(tMin: number, tMax: number, tMinNext: number, base: number, upper: number): number;
  cddDoubleSineVerticalRatio(tMin: ExactInput, tMax: ExactInput, tMinNext: ExactInput, base: ExactInput, upper: ExactInput): number;
  heatingEnergyYearF32(input: HeatingYearInput): HeatingYear;
  heatingEnergyYearRatio(input: ExactFields<HeatingYearInput>): HeatingYear;
  heatingEnergyFromDegreeDaysF32(input: HeatingDegreeDaysInput): HeatingDegreeDays;
  heatingEnergyFromDegreeDaysRatio(input: ExactFields<HeatingDegreeDaysInput>): HeatingDegreeDays;
}
// END NUMBER FORMS
