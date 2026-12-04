import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given the daily bindings, When exported, Then all triangle functions exist", (): void => {
  for (const name of ["cdd_single_triangle", "hdd_double_triangle", "cdd_double_triangle"]) {
    assert.equal(typeof Reflect.get(functions, name), "function", name);
  }
});
const results = process.env.RICEMATH_ENERGY_BASIC_RESULTS;
assert.ok(results, "RICEMATH_ENERGY_BASIC_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_ENERGY_BASIC_WASM;
assert.ok(wasm, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
