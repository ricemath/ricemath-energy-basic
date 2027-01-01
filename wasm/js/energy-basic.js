import { installNumberForms } from "./number-forms.js";

/** Numeric statuses; full error codes may also encode an argument position. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });

/** A copied WebAssembly error detail, independent of subsequent calls. */
export class EnergyBasicError extends Error {
  /** @override */
  name = "EnergyBasicError";
  /** @param {number} code @param {string} statusName @param {string} [field] @param {string} [reason] */
  constructor(code, statusName, field = "", reason = "") {
    const detail = [field, reason].filter(Boolean).join(": ");
    super(`${statusName} (code ${code})${detail ? `: ${detail}` : ""}`);
    this.code = code;
    this.status = code & 255;
    this.statusName = statusName;
    this.position = code < 256 ? -1 : (code >> 8) - 1;
    this.field = field;
    this.reason = reason;
  }
}

/** @typedef {{value: number, stdDev: number}} Measure */

/**
 * True for an uncertain-number object of another library, which carries correlations.
 * @param {any} x @returns {boolean}
 */
function isUncertainObject(x) {
  return x.constructor?.name === "Uncertain" || x.isUncertain === true || typeof x.stdDev === "function";
}

/** @typedef {{cAir: number, cMass: number, gAirOut: number, gAirMass: number, gMassOut: number}} TwoNode */
/** @typedef {(name: string, args: number[]) => Float64Array} Call */
/** @typedef {{memory: WebAssembly.Memory} & Record<string, (...args: number[]) => number>} ABI */
/** @typedef {(...args: any[]) => any} Member */
/** @typedef {[string, (call: Call) => Member]} Entry */

/** @param {TwoNode} net @returns {number[]} */
function network(net) {
  return [net.cAir, net.cMass, net.gAirOut, net.gAirMass, net.gMassOut];
}

/** @typedef {{hVe: number, hIs: number, hW: number, hMs: number, hEm: number, cM: number}} FiveRoneC */
/** @typedef {{tSup: number, tExt: number, phiAir: number, phiSurface: number, phiMass: number}} FiveRoneCInput */
/** @typedef {{capacitance: number[], gOut: number[], g: number[][]}} RcNet */

/** @param {FiveRoneC} b @param {FiveRoneCInput} i @param {number} dt @param {number} mass @returns {number[]} */
function five(b, dt, mass, i) {
  return [b.hVe, b.hIs, b.hW, b.hMs, b.hEm, b.cM, dt, mass, i.tSup, i.tExt, i.phiAir, i.phiSurface, i.phiMass];
}

/** @param {RcNet} net @returns {number[]} */
function rcNet(net) {
  return [net.capacitance.length, ...net.capacitance, ...net.gOut, ...net.g.flat()];
}

/**
 * Check that a list has 12 values; the error names the argument.
 * @param {string} name @param {number[]} values @returns {number[]}
 */
function months(name, values) {
  if (!Array.isArray(values) || values.length !== 12) {
    throw new EnergyBasicError(1, "invalid_input", name, "must have 12 values");
  }
  return values;
}

/** @param {number[] | number[][]} values @returns {number[]} */
function list(values) {
  return [values.length, ...values.flat()];
}

/** Names of the functions that take real numbers and return one number. */
const SCALAR_NAMES = [
    "hddSingleTriangle",
    "cddSingleTriangle",
    "hddDoubleTriangle",
    "cddDoubleTriangle",
    "hddMonthlyHitchin",
    "cddMonthlyHitchin",
    "windSpeedPowerLaw",
    "windSpeedLogLaw",
    "windSpeedSite",
    "windPressureAtHeight",
    "achFromDecay",
    "achFromConstantInjection",
    "hddMean",
    "cddMean",
    "hddMetOffice",
    "cddMetOffice",
    "hddSingleSine",
    "cddSingleSine",
    "hddDoubleSine",
    "cddDoubleSine",
    "cddSingleSineHorizontal",
    "cddSingleSineVertical",
    "cddDoubleSineHorizontal",
    "cddDoubleSineVertical",
    "hddMonthlyErbs",
    "cddMonthlyErbs",
    "balancePoint",
    "degreeDayEnergy",
    "uaFromEnergy",
    "rc1TimeConstant",
    "rc1Steady",
    "rc1Step",
    "rc1HeatForSetpoint",
    "shermanGrimsrudFlow",
    "enhancedFlow",
    "airChangesPerHour",
    "stackPressure",
    "windPressure",
    "powerLawFlow",
    "leakageArea",
    "superposeFlows",
];

/** Names that also accept { value, stdDev } records: the scalar functions and the gain split. */
const MEASURED = new Set([...SCALAR_NAMES, "iso13790GainSplit"]);

// One member table shared by f64 and f32. Call numbers always come from the module.
/** @type {Entry[]} */
const members = [
  ["heatingEnergyYear", (call) => ({ meanTemperatures, dailySigmas, leapYear, tSet, gains, ua, efficiency }) => {
    const v = Array.from(call("heating_energy_year", [
      ...months("mean_temperatures", meanTemperatures), ...months("daily_sigmas", dailySigmas),
      leapYear ? 1 : 0, tSet, gains, ua, efficiency]));
    return {
      baseTemperature: v[0], degreeDays: v.slice(1, 13), degreeDaysYear: v[13],
      energyKwhMonths: v.slice(14, 26), energyKwhYear: v[26], heatKwhYear: v[27], meanPowerW: v[28],
    };
  }],
  ["heatingEnergyFromDegreeDays", (call) => ({ degreeDaysYear, ua, efficiency }) => {
    const [heatKwh, energyKwh] = call("heating_energy_from_degree_days", [degreeDaysYear, ua, efficiency]);
    return { heatKwh, energyKwh };
  }],
  ["binEnergy", (call) => (temps, hours, ua, balance, efficiency) => call("bin_energy", [ua, balance, efficiency, ...list(temps), ...list(hours)])[0]],
  ["degreeDaysFromBins", (call) => (temps, hours, base, kind) => call("degree_days_from_bins", [base, (typeof kind === "string" ? ["heating", "cooling"].indexOf(kind) : kind), ...list(temps), ...list(hours)])[0]],
  ["temperatureBins", (call) => (temps, lowest, width, hours) => {
    const values = Array.from(call("temperature_bins", [lowest, width, ...list(temps), ...list(hours)]));
    hours.splice(0, hours.length, ...values);
    return hours;
  }],
  ["fiveR1cStepCn", (call) => (b, dt, mass, i) => Array.from(call("iso13790_5r1c_step_cn", five(b, dt, mass, i)))],
  ["fiveR1cStepExact", (call) => (b, dt, mass, i) => Array.from(call("iso13790_5r1c_step_exact", five(b, dt, mass, i)))],
  ["fiveR1cDemandCn", (call) => (b, dt, mass, i, setAir) => call("iso13790_5r1c_demand_cn", [...five(b, dt, mass, i), setAir])[0]],
  ["iso13790GainSplit", (call) => (...args) => Array.from(call("iso13790_gain_split", args))],
  ["rcNetworkSteady", (call) => (net, tOut, heat) => Array.from(call("rc_network_steady", [...rcNet(net), tOut, ...heat]))],
  ["rcNetworkTimeConstants", (call) => (net) => Array.from(call("rc_network_time_constants", rcNet(net)))],
  ["rcNetworkStepExact", (call) => (net, dt, state, tOut, heat) => Array.from(call("rc_network_step_exact", [...rcNet(net), dt, ...state, tOut, ...heat]))],
  ["rcNetworkStepCn", (call) => (net, dt, state, tOut, heat) => Array.from(call("rc_network_step_cn", [...rcNet(net), dt, ...state, tOut, ...heat]))],
  ["twoNodeSimulate", (call) => (net, dt, state, tOut, qAir, qMass, out = tOut.map(() => [0, 0])) => {
    const values = Array.from(call("two_node_simulate", [...network(net), dt, ...state, ...list(tOut), ...list(qAir), ...list(qMass), ...list(out)]));
    out.splice(0, out.length, ...Array.from({ length: values.length / 2 }, (_, i) => values.slice(i * 2, i * 2 + 2)));
    return out;
  }],
  ["rc1HeatForSetpoints", (call) => (r, c, dt, t0, tOut, tSet, out = tOut.map(() => 0)) => {
    const values = Array.from(call("rc1_heat_for_setpoints", [r, c, dt, t0, ...list(tOut), ...list(tSet), ...list(out)]));
    out.splice(0, out.length, ...values);
    return out;
  }],
  ["rc1Simulate", (call) => (r, c, dt, t0, tOut, q, out = tOut.map(() => 0)) => {
    const values = Array.from(call("rc1_simulate", [r, c, dt, t0, ...list(tOut), ...list(q), ...list(out)]));
    out.splice(0, out.length, ...values);
    return out;
  }],
  ["stackFlows", (call) => (leaks, rhoOut, g, tIn, tOut, out) => {
    const supplied = out !== undefined;
    out ??= leaks.map(() => 0);
    const values = Array.from(call("stack_flows", [rhoOut, g, tIn, tOut, ...list(leaks), ...list(out)]));
    const result = values.shift();
    out.splice(0, out.length, ...values);
    return supplied ? result : [result, ...out];
  }],
  ["neutralLevel", (call) => (leaks, rhoOut, g, tIn, tOut) => call("neutral_level", [rhoOut, g, tIn, tOut, ...list(leaks)])[0]],
  ["variableBaseFit", (call) => (temps, energy, kind, baseLo, baseHi, steps) => {
    const values = Array.from(call("variable_base_fit", [kind, baseLo, baseHi, steps, ...list(temps), ...list(energy)]));
    const [base, intercept, slope, rSquared] = values;
    return { base, intercept, slope, rSquared };
  }],
  ["degreeDayRegression", (call) => (temps, energy, base, kind) => {
    const values = Array.from(call("degree_day_regression", [base, (typeof kind === "string" ? ["heating", "cooling"].indexOf(kind) : kind), ...list(temps), ...list(energy)]));
    const [intercept, slope, rSquared] = values;
    return { intercept, slope, rSquared };
  }],
  ["achFromDecaySeries", (call) => (times, conc, cOut) => call("ach_from_decay_series", [cOut, ...list(times), ...list(conc)])[0]],
  ["degreeDaysHitchinMonths", (call) => (months, base, k, kind) => call("degree_days_hitchin_months", [base, k, kind, ...list(months)])[0]],
  ...SCALAR_NAMES.map((name) => /** @type {Entry} */ ([name, (call) => (...args) => call(
    name.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`), args)[0]])),
  ["twoNodeSteady", (call) => (net, tOut, qAir, qMass) =>
    Array.from(call("two_node_steady", [...network(net), tOut, qAir, qMass]))],
  ["twoNodeTimeConstants", (call) => (net) => Array.from(call("two_node_time_constants", network(net)))],
  ["twoNodeStep", (call) => (net, dt, state, tOut, qAir, qMass) =>
    Array.from(call("two_node_step", [...network(net), dt, ...state, tOut, qAir, qMass]))],
  ["powerLawFit", (call) => (dp, q) => {
    const [c, n, rSquared] = call("power_law_fit", [dp.length, q.length, ...dp, ...q]);
    return { c, n, rSquared };
  }],
  ["hddHourly", (call) => (temps, base) => call("hdd_hourly", [base, ...temps])[0]],
  ["cddHourly", (call) => (temps, base) => call("cdd_hourly", [base, ...temps])[0]],
  ["degreeDaySum", (call) => (days, base, kind, method) => {
    const k = ["heating", "cooling"].indexOf(kind);
    const m = ["mean", "met_office", "single_sine"].indexOf(method);
    if (k < 0 || m < 0) throw new EnergyBasicError(STATUS.BAD_CALL, "bad_call", "", "unknown kind or method");
    return call("degree_day_sum", [base, k, m, ...days.flat()])[0];
  }],
];

/** File name of the module that the npm package ships next to this file. */
const PACKAGED_MODULE = "energy-basic.wasm";

/**
 * Read the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_MODULE, import.meta.url);
  const proc = /** @type {{process?: {versions?: {node?: string}}}} */ (globalThis).process;
  if (url.protocol === "file:" && proc?.versions?.node) {
    // Specifiers held in variables keep the lint configuration free of Node types.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate supplied bytes or a compiled module, without imports. With no argument,
 * load the module file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Record<string, Member>, f32: Record<string, Member>}>}
 */
export async function load(source) {
  source ??= await packagedBytes();
  const input = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const instantiated = await WebAssembly.instantiate(input, {});
  const instance = instantiated instanceof WebAssembly.Instance
    ? instantiated
    : /** @type {WebAssembly.WebAssemblyInstantiatedSource} */ (instantiated).instance;
  const exports = /** @type {ABI} */ (/** @type {unknown} */ (instance.exports));
  const decoder = new TextDecoder();
  /** @param {number} address @param {number} [limit] @returns {string} */
  function text(address, limit) {
    const bytes = new Uint8Array(exports.memory.buffer, address, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  const functionNames = Object.freeze(Array.from(
    { length: exports.rm_energybasic_wasm_function_count() },
    (_, i) => text(exports.rm_energybasic_wasm_function_name(i))));
  /** @param {number} code @param {string} [field] @param {string} [reason] */
  function error(code, field = "", reason = "") {
    return new EnergyBasicError(code, text(exports.rm_energybasic_wasm_status_name(code)), field, reason);
  }
  /** @param {(functionNumber: number) => number} invoke @param {(functionNumber: number) => number} propagate */
  function functions(invoke, propagate) {
    /** @param {string} name @param {number[]} args @param {(functionNumber: number) => number} run @returns {Float64Array} */
    const invoked = (name, args, run) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw error(STATUS.BAD_CALL, "", "unknown function name");
      const address = exports.rm_energybasic_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const code = run(number);
      if (code !== STATUS.OK) {
        const ptr = exports.rm_energybasic_wasm_error_ptr();
        const detailCode = new DataView(exports.memory.buffer).getInt32(ptr, true);
        const field = text(ptr + 48, 32);
        const reason = text(ptr + 80, 128);
        throw error(detailCode, field, reason);
      }
      const ptr = exports.rm_energybasic_wasm_result_ptr();
      const length = exports.rm_energybasic_wasm_result_len();
      return new Float64Array(new Float64Array(exports.memory.buffer, ptr, length));
    };
    /** @type {Call} */
    const call = (name, args) => invoked(name, args, invoke);
    /**
     * Measured call: records are read only here, after a non-number was found.
     * @param {string} name @param {any[]} args
     */
    const measured = (name, args) => {
      /** @type {number[]} */
      const values = [];
      /** @type {number[]} */
      const spread = [];
      for (const arg of args) {
        if (typeof arg === "object" && arg !== null) {
          if (isUncertainObject(arg)) {
            throw new EnergyBasicError(STATUS.INVALID_INPUT, "invalid_input", "",
              "an Uncertain object would lose its correlations; pass { value, stdDev } records and use the gradient");
          }
          values.push(arg.value);
          spread.push(arg.stdDev);
        } else {
          values.push(arg);
          spread.push(0);
        }
      }
      const raw = invoked(name, [...values, ...spread], propagate);
      const width = 3 + values.length;
      const count = raw.length / width;
      /** @type {string[]} */
      const warnings = [];
      /** @type {{index: number, reason: string}[]} */
      const unavailable = [];
      const results = Array.from({ length: count }, (_, k) => {
        const at = k * width;
        const note = raw[at + 2];
        if ((note & 255) === 2) {
          unavailable.push({ index: k, reason: "no finite uncertainty" });
          return null;
        }
        if ((note & 255) === 1) {
          const position = (note >> 8) - 1;
          const address = exports.rm_energybasic_wasm_propagate_input_name(functionNames.indexOf(name), position);
          warnings.push(`near_limit${address ? `: ${text(address)}` : ""}`);
        }
        return { value: raw[at], stdDev: raw[at + 1], gradient: Array.from(raw.subarray(at + 3, at + width)), warnings: /** @type {string[]} */ ([]) };
      });
      for (const warning of warnings) globalThis.console?.warn(warning);
      if (count === 1) {
        const [only] = results;
        if (only) only.warnings = warnings;
        return only;
      }
      return Object.assign(results, { warnings, unavailable });
    };
    /** @param {string} member @param {Member} plain @returns {Member} */
    const withRecords = (member, plain) => {
      if (!MEASURED.has(member)) return plain;
      const snake = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
      return (...args) => {
        for (let i = 0; i < args.length; i += 1) {
          if (typeof args[i] !== "number") return measured(snake, args);
        }
        return plain(...args);
      };
    };
    return { call, ...Object.fromEntries(members.map(([name, bind]) => [name, withRecords(name, bind(call))])) };
  }
  const f64 = functions(exports.rm_energybasic_wasm_call, exports.rm_energybasic_wasm_propagate);
  const f32 = functions(exports.rm_energybasic_wasm_call_f32, exports.rm_energybasic_wasm_propagate_f32);
  installNumberForms(f64, f32, EnergyBasicError);
  return { version: text(exports.rm_energybasic_wasm_version()), exports: instance.exports, functionNames, f64, f32 };
}
