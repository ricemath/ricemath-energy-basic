import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, EnergyBasicError } from '../js/energy-basic.js';

const m = await load(await readFile(process.argv[2] ?? new URL("../../target/wasm32-unknown-unknown/release/ricemath_energy_basic_wasm.wasm", import.meta.url)));
assert.equal(typeof m.f64.hddMeanF32, 'function');
assert.equal(m.f64.hddMeanF32(4, 16, 18), 8);
assert.equal(m.f64.hddMeanRatio(4n, 16n, 18n), 8);
assert.throws(() => m.f64.hddMeanRatio(9007199254740993n, 16n, 18n), EnergyBasicError);
assert.throws(() => m.f64.hddMeanRatio({ num: 1n, den: 0n }, 16n, 18n), EnergyBasicError);
assert.throws(() => m.f64.hddMeanF32(1e40, 16, 18), EnergyBasicError);
console.log('number forms: boundary checks passed');

const { examples } = await import('./number-examples.mjs');
const round = value => typeof value === 'number' ? Math.fround(value)
  : Array.isArray(value) ? value.map(round)
  : value && typeof value === 'object' ? Object.fromEntries(Object.entries(value).map(([k, v]) => [k, round(v)])) : value;
function close(a, b, name) {
  if (typeof a === 'number') assert.ok(Math.abs(a - b) <= 1e-12 * Math.max(1, Math.abs(b)), name);
  else if (Array.isArray(a)) a.forEach((v, i) => close(v, b[i], name));
  else for (const k of Object.keys(a)) close(a[k], b[k], name);
}
for (const [name, plain, exact] of examples) {
  assert.deepEqual(m.f64[`${name}F32`](...structuredClone(plain)), round(m.f32[name](...structuredClone(plain))), `${name}F32`);
  if (exact.length) {
    const got = m.f64[`${name}Ratio`](...structuredClone(exact));
    const want = m.f64[name](...structuredClone(plain));
    close(got && typeof got.num === 'bigint' ? Number(got.num) / Number(got.den) : got, want, `${name}Ratio`);
  }
}
const table = await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8');
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const aliases = name => name.replace('iso13790_5r1c_', 'five_r1c_').replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
function coverage(api) {
for (const line of table.trimEnd().split('\n').slice(1)) {
  const [, raw, , f32, , ratio] = line.split('\t');
  const name = aliases(raw);
  for (const [form, enabled] of [['F32', f32], ['Ratio', ratio]]) {
    if (enabled === '-') assert.equal(api[`${name}${form}`], undefined, `${name}${form} absent by table`);
    else assert.ok(typeof api[`${name}${form}`] === 'function' || page.includes(`\`${raw}\``), `${name}${form} coverage`);
  }
}
}
coverage(m.f64);
const missing = { ...m.f64 };
delete missing.hddMeanF32;
assert.throws(() => coverage(missing), /hddMeanF32 coverage/);
assert.deepEqual(m.f64.rc1TimeConstantRatio(9007199254740993n, 1n), { num: 9007199254740993n, den: 1n });
for (const value of [1n << 63n, -(1n << 63n) - 1n, { num: 1n, den: 1n << 63n }, 5, '5', true, null]) {
  assert.throws(() => m.f64.hddMeanRatio(value, 16n, 18n), EnergyBasicError);
}
console.log(`number forms: ${examples.length} table examples and full table coverage passed`);

// The table supplies no example for these network-only inputs; use the same network
// parameters as its twoNodeSteady example, and the equivalent diagonal RC network.
const two = examples.find(([name]) => name === 'twoNodeSteady')[1][0];
const net = {capacitance: [1000, 2000], gOut: [10, 1], g: [[0, 5], [5, 0]]};
const extra = [
  ['twoNodeTimeConstants', [two]],
  ['rcNetworkSteady', [net, 0, [100, 0]]],
  ['rcNetworkTimeConstants', [net]],
  ['rcNetworkStepExact', [net, 60, [20, 20], 0, [100, 0]]],
  ['rcNetworkStepCn', [net, 60, [20, 20], 0, [100, 0]]],
];
for (const [name, args] of extra) {
  assert.deepEqual(m.f64[`${name}F32`](...structuredClone(args)), round(m.f32[name](...structuredClone(args))));
}
const exercised = new Set([...examples, ...extra].map(([name]) => name));
for (const name of Object.keys(m.f64)) {
  if (name.endsWith('F32')) assert.ok(exercised.has(name.slice(0, -3)), `missing example ${name}`);
  if (name.endsWith('Ratio')) {
    const row = examples.find(([base]) => base === name.slice(0, -5));
    assert.ok(row && row[2].length, `missing example ${name}`);
    assert.equal(m.f32[name], m.f64[name], `${name} uses double precision`);
  }
}
assert.deepEqual(m.f64.balancePointRatio(21n, {num: 600n, den: -1n}, 200n), {num: 24n, den: 1n});
// A midpoint ratio rounds ties to even, using all input bits before conversion.
assert.equal(m.f64.hddMeanRatio({num: 9007199254740993n, den: 9007199254740992n}, 1n, 18n), 17);
console.log(`number forms: every generated member has an executable example`);

assert.equal(m.f64.rc1TimeConstantF32(1 + 2 ** -24, 1), 1);
assert.deepEqual(m.f64.rc1TimeConstantRatio((1n << 63n) - 1n, 1n), {num: (1n << 63n) - 1n, den: 1n});
assert.deepEqual(m.f64.balancePointRatio(-(1n << 63n), 0n, 1n), {num: -(1n << 63n), den: 1n});
