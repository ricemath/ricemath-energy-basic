import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { results, bits } from "./lib/fixtures.ts";

await test("Given fixture results, bound custom functions return equal bits or Excel errors", async (): Promise<void> => {
  const path = process.env.RICEMATH_ENERGY_BASIC_RESULTS;
  assert.ok(path, "RICEMATH_ENERGY_BASIC_RESULTS must name native results");
  const wasm = process.env.RICEMATH_ENERGY_BASIC_WASM;
  assert.ok(wasm, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
  setEngine(await load(await readFile(wasm)));
  assert.ok("cdd_single_triangle" in functions, "part 2 functions must exist");
  let replayed = 0;
  let unbound = 0;
  for (const row of results(await readFile(path, "utf8"))) {
    const fn = (functions as Record<string, (...args: number[]) => number>)[row.name];
    if (!fn) { unbound++; continue; }
    if (row.status === 0) assert.equal(bits([fn(...row.args)]), bits(row.values), row.id);
    else assert.throws((): number => fn(...row.args), /#NUM!/, row.id);
    replayed++;
  }
  assert.ok(replayed > 0);
  console.log(`Excel replay: ${replayed} bound f64 rows; ${unbound} unbound f64 rows`);
});
