// Given/When/Then: heatingEnergyYear and heatingEnergyFromDegreeDays agree with the reference rows
// of tests/data/whole_task.tsv, and name a bad argument (bit equality with Rust is in wasm/src/whole_task.rs).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { EnergyBasicError, load } from '../js/energy-basic.js';

const m = await load(await WebAssembly.compile(await readFile(process.argv[2])));
const rows = (await readFile(new URL('../../tests/data/whole_task.tsv', import.meta.url), 'utf8'))
  .split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
const ref = (fn, kase, field) => {
  const row = rows.find((r) => r[0] === fn && r[1] === kase && r[2] === field);
  assert.ok(row, `no reference ${fn} ${kase} ${field}`);
  return Number(row[3]);
};
const close = (a, b, rel, what) => assert.ok(Math.abs(a - b) <= rel * Math.abs(b), `${what}: ${a} vs ${b}`);
const boiler = {
  meanTemperatures: [0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5],
  dailySigmas: Array(12).fill(3), leapYear: false, tSet: 20, gains: 500, ua: 200, efficiency: 0.9,
};
const pump = {
  meanTemperatures: Array(12).fill(5), dailySigmas: Array(12).fill(2), leapYear: true,
  tSet: 20, gains: 0, ua: 150, efficiency: 3,
};
const names = ['baseTemperature', 'degreeDaysYear', 'energyKwhYear', 'heatKwhYear', 'meanPowerW'];
const fields = ['base_temperature', 'degree_days_year', 'energy_kwh_year', 'heat_kwh_year', 'mean_power_w'];
for (const [kase, input] of [['house_boiler', boiler], ['heat_pump_leap', pump]]) {
  const y = m.f64.heatingEnergyYear(input);
  names.forEach((n, i) => close(y[n], ref('heating_energy_year', kase, fields[i]), 1e-9, `${kase} ${n}`));
  for (let i = 0; i < 12; i++) {
    close(y.degreeDays[i], ref('heating_energy_year', kase, `degree_days_${i + 1}`), 1e-9, 'degree days');
    close(y.energyKwhMonths[i], ref('heating_energy_year', kase, `energy_kwh_months_${i + 1}`), 1e-9, 'energy');
  }
}
const y32 = m.f32.heatingEnergyYear(boiler);
close(y32.energyKwhYear, ref('heating_energy_year', 'house_boiler', 'energy_kwh_year'), 1e-5, 'f32');
const dd = m.f64.heatingEnergyFromDegreeDays({ degreeDaysYear: 2000, ua: 200, efficiency: 0.8 });
assert.deepEqual(dd, { heatKwh: 9600, energyKwh: 12000 });
const bad = (fn, input, field) => assert.throws(() => fn(input), (e) =>
  e instanceof EnergyBasicError && e.field === field && e.status === 1, field);
bad(m.f64.heatingEnergyYear, { ...boiler, ua: 0 }, 'ua');
bad(m.f64.heatingEnergyYear, { ...boiler, tSet: NaN }, 't_set');
bad(m.f64.heatingEnergyYear, { ...boiler, meanTemperatures: [1] }, 'mean_temperatures');
bad(m.f64.heatingEnergyYear, { ...boiler, dailySigmas: Array(12).fill(0) }, 'daily_sigmas');
bad(m.f64.heatingEnergyFromDegreeDays, { degreeDaysYear: Infinity, ua: 1, efficiency: 1 }, 'degree_days_year');
console.log('whole_task wasm ok');
