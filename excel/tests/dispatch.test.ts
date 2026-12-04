import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { EnergyBasicError, load, STATUS } from "../../wasm/js/energy-basic.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  balance_point,
  degree_day_energy,
  ua_from_energy,
  hdd_single_triangle,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_ENERGY_BASIC_WASM;
assert.ok(path, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("custom functions equal f64 wrapper results bit for bit", (): void => {
  assert.equal(engine(), wrapper);
  assert.ok(Object.is(balance_point(21, 600, 200), wrapper.f64.balancePoint(21, 600, 200)));
  assert.ok(
    Object.is(degree_day_energy(200, 2000, 0.8), wrapper.f64.degreeDayEnergy(200, 2000, 0.8)),
  );
  assert.ok(Object.is(ua_from_energy(12e6, 2000, 0.8), wrapper.f64.uaFromEnergy(12e6, 2000, 0.8)));
  for (const base of [-1, 0, 10, 20, 21]) {
    const result = hdd_single_triangle(0, 20, base);
    assert.ok(Object.is(result, wrapper.f64.hddSingleTriangle(0, 20, base)));
    assert.ok(Object.is(result, wrapper.f64.call("hdd_single_triangle", [0, 20, base])[0]));
  }
});

await test("invalid inputs and overflow map to NUM with details", (): void => {
  assert.throws((): number => balance_point(21, 600, 0), /#NUM!.*ua/);
  assert.throws((): number => hdd_single_triangle(20, 0, 10), /#NUM!.*t_max/);
  assert.throws((): number => degree_day_energy(Number.MAX_VALUE, 2, 1), /#NUM!/);
});

await test("error factory receives mapped kinds; unrelated errors pass through", (): void => {
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.BAD_CALL, STATUS.PANIC]) {
    const expected =
      status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new EnergyBasicError(status, "failure", "ua", "reason");
        }),
      new RegExp(`${expected}.*ua.*reason`),
    );
  }
  const original = new Error("unrelated");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});
