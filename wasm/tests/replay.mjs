import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { EnergyBasicError, load } from '../js/energy-basic.js';

const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module has no imports');
const m = await load(module);
const e = m.exports;
const hex = (values) => Array.from(new BigUint64Array(values.buffer, values.byteOffset, values.length),
  (v) => v.toString(16).padStart(16, '0')).join(',');
function decode(text) {
  if (text === '') return new Float64Array();
  assert.match(text, /^[0-9a-f]{16}(,[0-9a-f]{16})*$/);
  const words = BigUint64Array.from(text.split(','), (v) => BigInt(`0x${v}`));
  return new Float64Array(words.buffer);
}
function raw(type, name, args) {
  const number = m.functionNames.indexOf(name);
  assert.ok(number >= 0, `unknown function ${name}`);
  const ptr = e.rm_energybasic_wasm_args(args.length);
  new Float64Array(e.memory.buffer, ptr, args.length).set(args);
  const code = (type === 'f64' ? e.rm_energybasic_wasm_call : e.rm_energybasic_wasm_call_f32)(number);
  if (code === 0) {
    const resultPtr = e.rm_energybasic_wasm_result_ptr();
    const length = e.rm_energybasic_wasm_result_len();
    return { code, values: new Float64Array(new Float64Array(e.memory.buffer, resultPtr, length)) };
  }
  const fieldPtr = e.rm_energybasic_wasm_error_ptr() + 48;
  const bytes = new Uint8Array(e.memory.buffer, fieldPtr, 32);
  return { code, field: new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0))) || '-' };
}
// Rebuild public wrapper arguments from the same ABI shapes used by the producer.
const shapes = {
  degree_days_hitchin_months: [3, [2], [3, 0, 1, 2]],
  ach_from_decay_series: [1, [1, 1], [1, 2, 0]],
  degree_day_regression: [2, [1, 1], [2, 3, 0, 1]],
  variable_base_fit: [4, [1, 1], [4, 5, 0, 1, 2, 3]],
  neutral_level: [4, [3], [4, 0, 1, 2, 3]],
  stack_flows: [4, [3, 1], [4, 0, 1, 2, 3, 5]],
  rc1_simulate: [4, [1, 1, 1], [0, 1, 2, 3, 4, 5, 6]],
  rc1_heat_for_setpoints: [4, [1, 1, 1], [0, 1, 2, 3, 4, 5, 6]],
  two_node_simulate: [8, [1, 1, 1, 2], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]],
  temperature_bins: [2, [1, 1], [2, 0, 1, 3]],
  degree_days_from_bins: [2, [1, 1], [2, 3, 0, 1]],
  bin_energy: [3, [1, 1], [3, 4, 0, 1, 2]],
};
function publicCall(type, name, values) {
  let args = Array.from(values);
  if (shapes[name]) {
    const [count, widths, order] = shapes[name];
    const parts = args.splice(0, count);
    for (const width of widths) {
      const count = args.shift();
      const list = args.splice(0, count * width);
      parts.push(width === 1 ? list : Array.from({ length: count }, () => list.splice(0, width)));
    }
    assert.equal(args.length, 0);
    args = order.map((i) => parts[i]);
  }
  if (name.startsWith('two_node_')) {
    const [cAir, cMass, gAirOut, gAirMass, gMassOut] = args.splice(0, 5);
    if (name === 'two_node_step' || name === 'two_node_simulate') {
      const state = args.splice(1, 2);
      args.splice(1, 0, state);
    }
    args.unshift({ cAir, cMass, gAirOut, gAirMass, gMassOut });
  } else if (name === 'power_law_fit') {
    const [dpLen, qLen] = args.splice(0, 2);
    args = [args.splice(0, dpLen), args.splice(0, qLen)];
  } else if (name === 'hdd_hourly' || name === 'cdd_hourly') {
    const base = args.shift();
    args = [args, base];
  } else if (name === 'degree_day_sum') {
    const [base, kind, method] = args.splice(0, 3);
    const days = Array.from({ length: args.length / 2 }, () => args.splice(0, 2));
    args = [days, base, ['heating', 'cooling'][kind], ['mean', 'met_office', 'single_sine'][method]];
  }
  try {
    const member = name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
    const value = m[type][member](...args);
    const result = typeof value === 'number' ? [value] : Array.isArray(value) ? value.flat()
      : name === 'power_law_fit' ? [value.c, value.n, value.rSquared]
      : name === 'variable_base_fit' ? [value.base, value.intercept, value.slope, value.rSquared]
      : [value.intercept, value.slope, value.rSquared];
    if (name === 'stack_flows') result.push(...args.at(-1));
    return { code: 0, values: Float64Array.from(result) };
  } catch (error) {
    if (!(error instanceof EnergyBasicError)) throw error;
    return { code: error.code, field: error.field || '-' };
  }
}
const counts = { f64: 0, f32: 0 };
const seen = new Set();
let end;
let differences = 0;
let rows = 0;
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'one END line');
    assert.match(line, /^END \d+$/);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'END is last');
  const fields = line.split('\t');
  assert.equal(fields.length, 8, 'R line columns');
  const [marker, type, name, id, args, status, results, field] = fields;
  assert.equal(marker, 'R');
  assert.ok(Object.hasOwn(counts, type), `precision ${type}`);
  assert.match(status, /^\d+$/);
  const got = raw(type, name, decode(args));
  const wrapped = publicCall(type, name, decode(args));
  assert.equal(wrapped.code, got.code, `${type} ${name} wrapper status`);
  if (got.code === 0) assert.equal(hex(wrapped.values), hex(got.values), `${type} ${name} wrapper bits`);
  else assert.equal(wrapped.field, got.field, `${type} ${name} wrapper field`);
  const expected = Number(status);
  const same = got.code === expected && (expected === 0
    ? hex(got.values) === results : got.field === field);
  if (!same) {
    differences++;
    if (differences <= 20) console.error(`${type} ${name} ${id}: expected ${status} ${results} ${field}; got ${got.code} ${got.values ? hex(got.values) : got.field}`);
  }
  rows++;
  counts[type]++;
  seen.add(name);
}
assert.equal(rows, end, 'R count equals END');
<<<<<<< HEAD
assert.equal(rows, 13524, 'complete fixture set');
assert.deepEqual(counts, { f64: 6766, f32: 6758 });
assert.equal(m.functionNames.length, 60);
for (const name of m.functionNames) assert.ok(seen.has(name), `no R line for ${name}`);
=======
assert.ok(rows === 5052 || rows === 12938, 'complete fixture set');
assert.deepEqual(counts, { f64: rows / 2, f32: rows / 2 });
assert.equal(m.functionNames.length, 48);
// The optional Excel fixture extension also covers every triangle entry.
for (const name of m.functionNames.slice(0, rows === 12938 ? 48 : 36)) assert.ok(seen.has(name), `no R line for ${name}`);
>>>>>>> b657b6101a79620aef28fee07445090fe240b503
assert.equal(differences, 0, 'native/wasm differences');

const net = { cAir: 1e6, cMass: 2e7, gAirOut: 100, gAirMass: 500, gMassOut: 20 };
const network = Object.values(net);
const dp = [10, 20, 30, 50], q = [0.4, 0.62, 0.8, 1.1];
const days = [[5, 15], [8, 22], [12, 30]];
const examples = [
  ['hddSingleTriangle', 'hdd_single_triangle', [0, 20, 10], [0, 20, 10]],
  ['hddMetOffice', 'hdd_met_office', [5, 20, 15.5], [5, 20, 15.5]],
  ['enhancedFlow', 'enhanced_flow', [0.1, 0.65, -20, 4, 0.05, 0.1, 0.6], [0.1, 0.65, -20, 4, 0.05, 0.1, 0.6]],
  ['rc1Step', 'rc1_step', [0.01, 2e6, 3600, 20, 5, 1500], [0.01, 2e6, 3600, 20, 5, 1500]],
  ['twoNodeStep', 'two_node_step', [net, 3600, [20, 19], 5, 1000, 200], [...network, 3600, 20, 19, 5, 1000, 200]],
  ['powerLawFit', 'power_law_fit', [dp, q], [dp.length, q.length, ...dp, ...q]],
  ['degreeDaySum', 'degree_day_sum', [days, 15.5, 'heating', 'single_sine'], [15.5, 0, 2, ...days.flat()]],
];
let checks = 0;
for (const type of ['f64', 'f32']) {
  for (const [member, name, args, abi] of examples) {
    const value = m[type][member](...args);
    const values = Float64Array.from(typeof value === 'number' ? [value]
      : member === 'powerLawFit' ? [value.c, value.n, value.rSquared] : value);
    const direct = raw(type, name, abi);
    assert.equal(direct.code, 0, `${type} ${member}`);
    assert.equal(hex(values), hex(direct.values), `${type} ${member} / exports`);
    assert.equal(hex(values), hex(m[type].call(name, abi)), `${type} ${member} / call`);
    checks++;
  }
  assert.throws(() => m[type].hddMean(10, 5, 18),
    (error) => error instanceof EnergyBasicError && error.code === 513 && error.field === 't_max');
  checks++;
}
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
checks++;
console.log(`wasm replay: ${rows} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
