// Measured-input test: node wasm/tests/uncertain.mjs <module.wasm>
// Rows of tests/data/uncertain_reference.tsv are replayed through { value, stdDev } records.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import * as js from '../js/energy-basic.js';

const wasm = await readFile(process.argv[2]);
const m = await js.load(wasm);
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const rows = (await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8'))
  .split('\n').filter((line) => line && !line.startsWith('#')).map((line) => line.split('\t'));
const list = (text) => text.split(',').map(Number);
const close = (got, want) => assert.ok(Math.abs(got - want) <= Math.max(1e-12, 1e-9 * Math.abs(want)), `${got} vs ${want}`);
const warnings = [];
const original = console.warn;
console.warn = (text) => warnings.push(text);

test('Plain JavaScript calls remain unchanged', () => {
  const plain = m.f64.hddMean(5, 15, 18);
  assert.equal(Object.is(plain, m.f64.call('hdd_mean', [5, 15, 18])[0]), true);
  assert.equal(typeof plain, 'number');
  assert.throws(() => m.f64.hddMean(10, 5, 18), js.EnergyBasicError);
  assert.equal(Object.is(m.f64.hddMean(5, 15, 18), 8), true);
});

test('JavaScript matches uncertainty references', () => {
  let count = 0;
  for (const [name, values, sds, gradient, sd] of rows) {
    const v = list(values);
    const s = list(sds);
    const split = name.startsWith('iso13790_gain_split_');
    const fn = camel(split ? 'iso13790_gain_split' : name);
    for (const kind of ['f64']) {
      const records = v.map((value, i) => ({ value, stdDev: s[i] }));
      const got = m[kind][fn](...records);
      const one = split ? got[['air', 'surface', 'mass'].indexOf(name.slice(20))] : got;
      close(one.stdDev, Number(sd));
      list(gradient).forEach((g, i) => close(one.gradient[i], g));
      const plain = m[kind][fn](...v);
      assert.equal(Object.is(one.value, split ? plain[['air', 'surface', 'mass'].indexOf(name.slice(20))] : plain), true);
    }
    const mixed = m.f64[fn](...v.map((value, i) => (i === 0 ? { value, stdDev: 0 } : value)));
    const exact = split ? mixed[0] : mixed;
    assert.equal(exact.stdDev, 0);
    count += 1;
  }
  assert.ok(count > 30);
});

test('JavaScript rejects invalid inputs', () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.hddMean({ value: 5, stdDev: bad }, 15, 18), (e) => e instanceof js.EnergyBasicError && e.field === 'std_dev');
  }
  class Uncertain { constructor() { this.value = 5; this.stdDev = 1; } }
  assert.throws(() => m.f64.hddMean(new Uncertain(), 15, 18), /correlations/);
  assert.throws(() => m.f64.hddMean(10, { value: 5, stdDev: 1 }, 18), (e) => e instanceof js.EnergyBasicError && e.field === 't_max');
});

test('JavaScript reports input limits', () => {
  warnings.length = 0;
  const r = m.f64.airChangesPerHour({ value: 0.05, stdDev: 0.0 }, { value: 1.0, stdDev: 0.6 });
  assert.deepEqual(r.warnings, ['near_limit: volume']);
  assert.deepEqual(warnings, ['near_limit: volume']);
});

test('JavaScript preserves corner gradients', () => {
  warnings.length = 0;
  const r = m.f64.hddMean({ value: 2, stdDev: 0.5 }, { value: 12, stdDev: 0.5 }, { value: 7, stdDev: 0.5 });
  assert.ok(Number.isFinite(r.stdDev));
  assert.equal(r.gradient.length, 3);
  assert.equal(r.warnings.length, warnings.length);
  const near = m.f64.hddSingleTriangle({ value: 5, stdDev: 0.5 }, 15, { value: 15.2, stdDev: 0.5 });
  assert.deepEqual(near.warnings, ['near_limit: base']);
  assert.deepEqual(warnings.at(-1), 'near_limit: base');
  assert.equal(near.gradient[1], -0.5);
});

test('JavaScript isolates jumps', () => {
  const r = m.f64.iso13790GainSplit(100, 200, 0.5, 80, 100, 10, { value: 3.45, stdDev: 0 });
  assert.equal(r.length, 3);
  assert.deepEqual(r.unavailable, []);
  assert.throws(() => m.f64.powerLawFlow({ value: 0.1, stdDev: 0.01 }, { value: 0.5, stdDev: 0.01 }, { value: 0, stdDev: 0.01 }), (e) => e instanceof js.EnergyBasicError && e.status === 2 && /dp/.test(e.reason));
});

test('f32 and f64 agree on measured calls', () => {
  const a = m.f32.hddMean({ value: 5, stdDev: 0.5 }, 15, 18);
  const b = m.f64.hddMean({ value: 5, stdDev: 0.5 }, 15, 18);
  close(a.stdDev, b.stdDev);
  console.warn = original;
});
