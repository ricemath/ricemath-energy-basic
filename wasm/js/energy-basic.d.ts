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
export interface PowerLawFit { c: number; n: number; rSquared: number; }
export interface DegreeDayRegression { intercept: number; slope: number; rSquared: number; }
export interface VariableBaseFit extends DegreeDayRegression { base: number; }
export interface Functions {
  hddMonthlyHitchin(a: number, b: number, c: number, d: number): number;
  cddMonthlyHitchin(a: number, b: number, c: number, d: number): number;
  windSpeedPowerLaw(a: number, b: number, c: number, d: number): number;
  windSpeedLogLaw(a: number, b: number, c: number, d: number): number;
  windSpeedSite(a: number, b: number, c: number, d: number, e: number, f: number, g: number): number;
  windPressureAtHeight(a: number, b: number, c: number, d: number, e: number, f: number): number;
  achFromDecay(a: number, b: number, c: number, d: number): number;
  achFromConstantInjection(a: number, b: number, c: number, d: number): number;
  degreeDaysHitchinMonths(months: [number, number][], base: number, k: number, kind: number): number;
  achFromDecaySeries(times: number[], conc: number[], cOut: number): number;
  degreeDayRegression(temps: number[], energy: number[], base: number, kind: number): DegreeDayRegression;
  variableBaseFit(temps: number[], energy: number[], kind: number, baseLo: number, baseHi: number, steps: number): VariableBaseFit;
  neutralLevel(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number): number;
  stackFlows(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number): number[];
  stackFlows(leaks: [number, number, number][], rhoOut: number, g: number, tIn: number, tOut: number, out: number[]): number;
  rc1Simulate(r: number, c: number, dt: number, t0: number, tOut: number[], q: number[], out?: number[]): number[];
  rc1HeatForSetpoints(r: number, c: number, dt: number, t0: number, tOut: number[], tSet: number[], out?: number[]): number[];
  twoNodeSimulate(net: TwoNode, dt: number, state: [number, number], tOut: number[], qAir: number[], qMass: number[], out?: [number, number][]): [number, number][];
  temperatureBins(temps: number[], lowest: number, width: number, hours: number[]): number[];
  degreeDaysFromBins(temps: number[], hours: number[], base: number, kind: number | "heating" | "cooling"): number;
  binEnergy(temps: number[], hours: number[], ua: number, balance: number, efficiency: number): number;

  call(name: string, args: number[]): Float64Array;
  cddSingleTriangle(tMin: number, tMax: number, base: number): number;
  hddDoubleTriangle(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddDoubleTriangle(tMin: number, tMax: number, tMinNext: number, base: number): number;
  hddSingleTriangle(tMin: number, tMax: number, base: number): number;
  hddMean(tMin: number, tMax: number, base: number): number;
  cddMean(tMin: number, tMax: number, base: number): number;
  hddMetOffice(tMin: number, tMax: number, base: number): number;
  cddMetOffice(tMin: number, tMax: number, base: number): number;
  hddSingleSine(tMin: number, tMax: number, base: number): number;
  cddSingleSine(tMin: number, tMax: number, base: number): number;
  hddDoubleSine(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddDoubleSine(tMin: number, tMax: number, tMinNext: number, base: number): number;
  cddSingleSineHorizontal(tMin: number, tMax: number, base: number, upper: number): number;
  cddSingleSineVertical(tMin: number, tMax: number, base: number, upper: number): number;
  cddDoubleSineHorizontal(tMin: number, tMax: number, tMinNext: number, base: number, upper: number): number;
  cddDoubleSineVertical(tMin: number, tMax: number, tMinNext: number, base: number, upper: number): number;
  hddMonthlyErbs(tMean: number, sigma: number, base: number, days: number): number;
  cddMonthlyErbs(tMean: number, sigma: number, base: number, days: number): number;
  balancePoint(tSet: number, gains: number, ua: number): number;
  degreeDayEnergy(ua: number, degreeDays: number, efficiency: number): number;
  uaFromEnergy(energy: number, degreeDays: number, efficiency: number): number;
  rc1TimeConstant(r: number, c: number): number;
  rc1Steady(r: number, tOut: number, q: number): number;
  rc1Step(r: number, c: number, dt: number, t0: number, tOut: number, q: number): number;
  rc1HeatForSetpoint(r: number, c: number, dt: number, t0: number, tOut: number, tSet: number): number;
  shermanGrimsrudFlow(ela: number, dt: number, wind: number, cStack: number, cWind: number): number;
  enhancedFlow(c: number, n: number, dt: number, wind: number, cStack: number, cWind: number, shelter: number): number;
  airChangesPerHour(flow: number, volume: number): number;
  stackPressure(rhoOut: number, g: number, height: number, tIn: number, tOut: number): number;
  windPressure(rho: number, cp: number, speed: number): number;
  powerLawFlow(c: number, n: number, dp: number): number;
  leakageArea(c: number, n: number, dpRef: number, rho: number, cd: number): number;
  superposeFlows(qStack: number, qWind: number, n: number, b: number): number;
  twoNodeSteady(net: TwoNode, tOut: number, qAir: number, qMass: number): [number, number];
  twoNodeTimeConstants(net: TwoNode): [number, number];
  twoNodeStep(net: TwoNode, dt: number, state: [number, number], tOut: number, qAir: number, qMass: number): [number, number];
  powerLawFit(dp: number[], q: number[]): PowerLawFit;
  hddHourly(temps: number[], base: number): number;
  cddHourly(temps: number[], base: number): number;
  degreeDaySum(days: [number, number][], base: number, kind: "heating" | "cooling", method: "mean" | "met_office" | "single_sine"): number;
}
export interface FiveRoneC { hVe: number; hIs: number; hW: number; hMs: number; hEm: number; cM: number; }
export interface FiveRoneCInput { tSup: number; tExt: number; phiAir: number; phiSurface: number; phiMass: number; }
export interface FiveRoneCState { massEnd: number; massMean: number; surface: number; air: number; }
/** 1 to 16 nodes; g is symmetric with a zero diagonal. */
export interface RcNetwork { capacitance: number[]; gOut: number[]; g: number[][]; }
export interface NetworkFunctions {
  iso13790StepCn(building: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput): FiveRoneCState;
  iso13790StepExact(building: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput): FiveRoneCState;
  iso13790DemandCn(building: FiveRoneC, dt: number, mass: number, input: FiveRoneCInput, setAir: number): number;
  /** Returns [air, surface, mass]. */
  iso13790GainSplit(phiInt: number, phiSol: number, airFraction: number, aM: number, aT: number, hW: number, hSurface: number): number[];
  rcNetworkSteady(net: RcNetwork, tOut: number, heat: number[]): number[];
  rcNetworkTimeConstants(net: RcNetwork): number[];
  rcNetworkStepExact(net: RcNetwork, dt: number, state: number[], tOut: number, heat: number[]): number[];
  rcNetworkStepCn(net: RcNetwork, dt: number, state: number[], tOut: number, heat: number[]): number[];
}
export interface Networks { f64: NetworkFunctions; f32: NetworkFunctions; }
export interface EnergyBasic {
  networks: Networks;
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads energy-basic.wasm packaged next to the .js file. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<EnergyBasic>;
