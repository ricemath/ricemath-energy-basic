// Replays the native results of wasm/examples/x24_results.rs through the JavaScript wrapper.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { EnergyBasicError, load } from '../js/energy-basic.js';

const m = await load(await readFile(process.argv[2]));
const decode = (text) => text === '' ? [] : Array.from(new Float64Array(
  BigUint64Array.from(text.split(','), (v) => BigInt(`0x${v}`)).buffer));
const hex = (values) => Array.from(new BigUint64Array(Float64Array.from(values).buffer),
  (v) => v.toString(16).padStart(16, '0')).join(',');
const names = ['iso13790StepCn', 'iso13790StepExact', 'iso13790DemandCn', 'iso13790GainSplit',
  'rcNetworkSteady', 'rcNetworkTimeConstants', 'rcNetworkStepExact', 'rcNetworkStepCn'];

function publicCall(type, number, a) {
  const f = m.networks[type];
  if (number < 3) {
    const [hVe, hIs, hW, hMs, hEm, cM, dt, mass, tSup, tExt, phiAir, phiSurface, phiMass, setAir] = a;
    const building = { hVe, hIs, hW, hMs, hEm, cM };
    const input = { tSup, tExt, phiAir, phiSurface, phiMass };
    if (number === 2) return [f.iso13790DemandCn(building, dt, mass, input, setAir)];
    const s = f[names[number]](building, dt, mass, input);
    return [s.massEnd, s.massMean, s.surface, s.air];
  }
  if (number === 3) return f.iso13790GainSplit(...a);
  const n = a.shift();
  const capacitance = a.splice(0, n);
  const gOut = a.splice(0, n);
  const g = Array.from({ length: n }, () => a.splice(0, n));
  const net = { capacitance, gOut, g };
  if (number === 4) return f.rcNetworkSteady(net, a[0], a.slice(1));
  if (number === 5) return f.rcNetworkTimeConstants(net);
  return f[names[number]](net, a[0], a.slice(1, 1 + n), a[1 + n], a.slice(2 + n));
}

let rows = 0;
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  const [type, number, args, status, results] = line.split('\t');
  if (Number(number) >= names.length) continue;
  const label = `${type} ${names[Number(number)]}`;
  if (status === '0') {
    assert.equal(hex(publicCall(type, Number(number), decode(args))), results, label);
  } else {
    assert.throws(() => publicCall(type, Number(number), decode(args)),
      (error) => error instanceof EnergyBasicError && error.code === Number(status), label);
  }
  rows++;
}
assert.equal(rows, 18, 'every case of the native run');
console.log(`x24 wasm replay: ${rows} rows with equal bits or status`);
