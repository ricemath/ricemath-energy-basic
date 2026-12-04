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

/** @typedef {{cAir: number, cMass: number, gAirOut: number, gAirMass: number, gMassOut: number}} TwoNode */
/** @typedef {(name: string, args: number[]) => Float64Array} Call */
/** @typedef {{memory: WebAssembly.Memory} & Record<string, (...args: number[]) => number>} ABI */
/** @typedef {(...args: any[]) => any} Member */
/** @typedef {[string, (call: Call) => Member]} Entry */

/** @param {TwoNode} net @returns {number[]} */
function network(net) {
  return [net.cAir, net.cMass, net.gAirOut, net.gAirMass, net.gMassOut];
}

/** @param {number[] | number[][]} values @returns {number[]} */
function list(values) {
  return [values.length, ...values.flat()];
}

// One member table shared by f64 and f32. Call numbers always come from the module.
/** @type {Entry[]} */
const members = [
  ["binEnergy", (call) => (temps, hours, ua, balance, efficiency) => call("bin_energy", [ua, balance, efficiency, ...list(temps), ...list(hours)])[0]],
  ["degreeDaysFromBins", (call) => (temps, hours, base, kind) => call("degree_days_from_bins", [base, kind, ...list(temps), ...list(hours)])[0]],
  ["temperatureBins", (call) => (temps, lowest, width, hours) => {
    const values = Array.from(call("temperature_bins", [lowest, width, ...list(temps), ...list(hours)]));
    hours.splice(0, hours.length, ...values);
    return hours;
  }],
  ["twoNodeSimulate", (call) => (net, dt, state, tOut, qAir, qMass, out) => {
    const values = Array.from(call("two_node_simulate", [...network(net), dt, ...state, ...list(tOut), ...list(qAir), ...list(qMass), ...list(out)]));
    out.splice(0, out.length, ...Array.from({ length: values.length / 2 }, (_, i) => values.slice(i * 2, i * 2 + 2)));
    return out;
  }],
  ["rc1HeatForSetpoints", (call) => (r, c, dt, t0, tOut, tSet, out) => {
    const values = Array.from(call("rc1_heat_for_setpoints", [r, c, dt, t0, ...list(tOut), ...list(tSet), ...list(out)]));
    out.splice(0, out.length, ...values);
    return out;
  }],
  ["rc1Simulate", (call) => (r, c, dt, t0, tOut, q, out) => {
    const values = Array.from(call("rc1_simulate", [r, c, dt, t0, ...list(tOut), ...list(q), ...list(out)]));
    out.splice(0, out.length, ...values);
    return out;
  }],
  ["stackFlows", (call) => (leaks, rhoOut, g, tIn, tOut, out) => {
    const values = Array.from(call("stack_flows", [rhoOut, g, tIn, tOut, ...list(leaks), ...list(out)]));
    const result = values.shift();
    out.splice(0, out.length, ...values);
    return result;
  }],
  ["neutralLevel", (call) => (leaks, rhoOut, g, tIn, tOut) => call("neutral_level", [rhoOut, g, tIn, tOut, ...list(leaks)])[0]],
  ["variableBaseFit", (call) => (temps, energy, kind, baseLo, baseHi, steps) => {
    const values = Array.from(call("variable_base_fit", [kind, baseLo, baseHi, steps, ...list(temps), ...list(energy)]));
    const [base, intercept, slope, rSquared] = values;
    return { base, intercept, slope, rSquared };
  }],
  ["degreeDayRegression", (call) => (temps, energy, base, kind) => {
    const values = Array.from(call("degree_day_regression", [base, kind, ...list(temps), ...list(energy)]));
    const [intercept, slope, rSquared] = values;
    return { intercept, slope, rSquared };
  }],
  ["achFromDecaySeries", (call) => (times, conc, cOut) => call("ach_from_decay_series", [cOut, ...list(times), ...list(conc)])[0]],
  ["degreeDaysHitchinMonths", (call) => (months, base, k, kind) => call("degree_days_hitchin_months", [base, k, kind, ...list(months)])[0]],
  ...[
    "hddSingleTriangle",
    "cddSingleTriangle",
    "hddDoubleTriangle",
    "cddDoubleTriangle",
<<<<<<< HEAD
    "hddMonthlyHitchin",
    "cddMonthlyHitchin",
    "windSpeedPowerLaw",
    "windSpeedLogLaw",
    "windSpeedSite",
    "windPressureAtHeight",
    "achFromDecay",
    "achFromConstantInjection",

=======
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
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
  ].map((name) => /** @type {Entry} */ ([name, (call) => (...args) => call(
    name.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`), args)[0]])),
  ...["neutralLevel", "stackFlows"].map((name) => /** @type {Entry} */ ([name, (call) => (leaks, rho, g, ti, to) => {
    const result = call(name === "neutralLevel" ? "neutral_level" : "stack_flows", [rho, g, ti, to, leaks.flat().length, ...leaks.flat()]);
    return name === "neutralLevel" ? result[0] : Array.from(result);
  }])),
  ...["rc1Simulate", "rc1HeatForSetpoints"].map((name) => /** @type {Entry} */ ([name, (call) => (r, c, dt, t0, temps, heat) => Array.from(call(
    name === "rc1Simulate" ? "rc1_simulate" : "rc1_heat_for_setpoints", [r, c, dt, t0, temps.length, heat.length, ...temps, ...heat]))])),
  ["twoNodeSimulate", (call) => (net, dt, state, temps, air, mass) => {
    const values = call("two_node_simulate", [...network(net), dt, ...state, temps.length, air.length, mass.length, ...temps, ...air, ...mass]);
    return Array.from({ length: values.length / 2 }, (_, i) => [values[2 * i], values[2 * i + 1]]);
  }],
  ["temperatureBins", (call) => (temps, lowest, width, hours) => Array.from(call("temperature_bins", [lowest, width, temps.length, hours.length, ...temps, ...hours]))],
  ["degreeDaysFromBins", (call) => (temps, hours, base, kind) => {
    const k = ["heating", "cooling"].indexOf(kind);
    if (k < 0) throw new EnergyBasicError(STATUS.BAD_CALL, "bad_call", "", "unknown kind");
    return call("degree_days_from_bins", [base, k, temps.length, hours.length, ...temps, ...hours])[0];
  }],
  ["binEnergy", (call) => (temps, hours, ua, balance, efficiency) => call("bin_energy", [ua, balance, efficiency, temps.length, hours.length, ...temps, ...hours])[0]],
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

/**
 * Instantiate supplied bytes or a compiled module, without imports or network access.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} source
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[], f64: Record<string, Member>, f32: Record<string, Member>}>}
 */
export async function load(source) {
  const input = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const instantiated = await WebAssembly.instantiate(input, {});
  const instance = instantiated instanceof WebAssembly.Instance ? instantiated : instantiated.instance;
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
  /** @param {(functionNumber: number) => number} invoke */
  function functions(invoke) {
    /** @type {Call} */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      if (number < 0) throw error(STATUS.BAD_CALL, "", "unknown function name");
      const address = exports.rm_energybasic_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const code = invoke(number);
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
    return { call, ...Object.fromEntries(members.map(([name, bind]) => [name, bind(call)])) };
  }
  return {
    version: text(exports.rm_energybasic_wasm_version()), exports: instance.exports, functionNames,
    f64: functions(exports.rm_energybasic_wasm_call), f32: functions(exports.rm_energybasic_wasm_call_f32),
  };
}
