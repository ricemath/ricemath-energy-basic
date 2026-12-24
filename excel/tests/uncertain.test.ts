import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as measured from "../src/functions_u.ts";
import type { Cell } from "../src/uncertain.ts";

const wasm = process.env.RICEMATH_ENERGY_BASIC_WASM;
assert.ok(wasm, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));

const table = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
const rows = table
  .split("\n")
  .filter((line): boolean => line !== "" && !line.startsWith("#"))
  .map((line): string[] => line.split("\t"));
const numbers = (text: string | undefined): number[] => (text ?? "").split(",").map(Number);
const near = (got: unknown, want: number): void => {
  assert.equal(typeof got, "number");
  const value = got as number;
  assert.ok(
    Math.abs(value - want) <= Math.max(1e-12, 1e-9 * Math.abs(want)),
    `${String(value)} vs ${String(want)}`,
  );
};
const call = (name: string, args: number[]): Cell[][] =>
  (Reflect.get(measured, `${name}_u`) as (...a: number[]) => Cell[][])(...args);
const plainCall = (name: string, args: number[]): number | number[][] =>
  (Reflect.get(plain, name) as (...a: number[]) => number | number[][])(...args);
const parts = ["air", "surface", "mass"];

await test("_U functions agree with the reference table", (): void => {
  let count = 0;
  for (const [label, values, sds, , sd] of rows) {
    const split = (label ?? "").startsWith("iso13790_gain_split_");
    const name = split ? "iso13790_gain_split" : (label ?? "");
    const result = call(name, [...numbers(values), ...numbers(sds)]);
    const row = result[split ? parts.indexOf((label ?? "").slice(20)) : 0];
    assert.ok(row);
    near(row[1], Number(sd));
    const exact = plainCall(name, numbers(values));
    const want = split ? (exact as number[][])[0]?.[parts.indexOf((label ?? "").slice(20))] : exact;
    assert.ok(Object.is(row[0], want), `${label ?? ""}: value bits`);
    count += 1;
  }
  assert.ok(count > 30);
});

await test("an empty standard deviation counts as 0 and gives std_dev 0", (): void => {
  const row = measured.hdd_mean_u(5, 15, 18, 0, 0, null as unknown as number)[0];
  assert.ok(row);
  assert.equal(row[1], 0);
  assert.equal(row[2], "");
});

await test("near_limit gives a note and no failure", (): void => {
  const row = measured.air_changes_per_hour_u(0.05, 1, 0, 0.6)[0];
  assert.ok(row);
  assert.equal(row[2], "near_limit: volume");
  assert.equal(typeof row[0], "number");
});

await test("a bad std_dev or input is refused with the add-in error", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): unknown => measured.hdd_mean_u(5, 15, 18, bad, 0, 0), /#NUM!.*std_dev/);
  }
  assert.throws((): unknown => measured.hdd_mean_u(15, 5, 18, 0, 0, 0), /#NUM!.*t_max/);
});

await test("the plain functions keep their result", (): void => {
  assert.equal(plain.hdd_mean(5, 15, 18), 8);
});

await test("every _U function is in the metadata and in the registration", async (): Promise<void> => {
  const json = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: unknown[] }[] };
  const ids = json.functions.filter((fn): boolean => fn.id.endsWith("_U"));
  assert.deepEqual(
    ids.map((fn): string => fn.id).sort(),
    Object.keys(measured)
      .map((name): string => name.toUpperCase())
      .sort(),
  );
  for (const fn of ids) assert.equal(fn.parameters.length % 2, 0);
  const register = await readFile(new URL("../src/register.ts", import.meta.url), "utf8");
  assert.ok(register.includes("functions_u.ts"));
});
