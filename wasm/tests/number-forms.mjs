import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, EnergyBasicError } from '../js/energy-basic.js';

const m = await load(await readFile(process.argv[2]));
assert.equal(typeof m.f64.hddMeanF32, 'function');
assert.equal(m.f64.hddMeanF32(4, 16, 18), 8);
assert.equal(m.f64.hddMeanRatio(4n, 16n, 18n), 8);
assert.throws(() => m.f64.hddMeanRatio(9007199254740993n, 16n, 18n), EnergyBasicError);
assert.throws(() => m.f64.hddMeanRatio({ num: 1n, den: 0n }, 16n, 18n), EnergyBasicError);
assert.throws(() => m.f64.hddMeanF32(1e40, 16, 18), EnergyBasicError);
console.log('number forms: boundary checks passed');
