import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { bits, decode, fixtureRows, resultRows } from "./lib/fixtures.ts";
import { test } from "node:test";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const results = process.env.RICEMATH_ENERGY_BASIC_RESULTS;
assert.ok(results, "RICEMATH_ENERGY_BASIC_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_ENERGY_BASIC_WASM;
assert.ok(wasm, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));

await test("Given native fixture results, When bound functions run, Then bits and Excel errors match", async (): Promise<void> => {
  let replayed = 0;
  const unbound = new Map<string, number>();
  const seen = new Set<string>();
  const extended = spawnSync(
    "nice",
    [
      "-n",
      "10",
      "cargo",
      ..."run --offline --locked -j 2 --quiet -p ricemath-energy-basic-wasm --example fixture_results -- --excel".split(
        " ",
      ),
    ],
    {
      cwd: new URL("../../", import.meta.url),
      encoding: "utf8",
      timeout: 30000,
      maxBuffer: 8 * 1024 * 1024,
    },
  );
  assert.equal(extended.status, 0, extended.stderr);
  const rows = resultRows(extended.stdout);
  assert.equal(rows.length, 2758);
  const supplied = resultRows(await readFile(results, "utf8"));
  const extra = rows.filter((row): boolean => row[3]?.startsWith("triangle.tsv:") ?? false);
  assert.equal(extra.length, (await fixtureRows("triangle.tsv")).length);
  const ids = new Set(supplied.map((row): string => row[3] ?? ""));
  for (const fields of [...supplied, ...extra.filter((row): boolean => !ids.has(row[3] ?? ""))]) {
    const [, , name = "", id = "", args = "", status = "", expected = "", field] = fields;
    const fn: unknown = Reflect.get(functions, name);
    if (typeof fn !== "function") {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const values = decode(args);
    const input =
      name === "power_law_fit"
        ? [
            values.slice(2, 2 + (values[0] ?? 0)).map((x): number[] => [x]),
            [values.slice(2 + (values[0] ?? 0))],
          ]
        : values;
    const invoke = (): unknown => Reflect.apply(fn, undefined, input);
    if (status === "0") {
      const value = invoke();
      assert.ok(typeof value === "number" || Array.isArray(value));
      const output = typeof value === "number" ? [value] : (value as number[][]).flat();
      assert.equal(bits(output), expected, `${name} ${id}`);
    } else {
      const kind = Number(status) & 255;
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.includes(kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!") &&
          (field === "-" || error.message.includes(field ?? "")),
        `${name} ${id}`,
      );
    }
    replayed++;
    seen.add(name);
  }
  assert.equal(replayed, 1182);
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), `no replay for ${name}`);
  console.log(
    `Excel replay: ${String(replayed)} bound f64 rows; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given the line budget, When remaining bindings change, Then the later-work list requires review", (): void => {
  const later = [
    "enhanced_flow",
    "stack_pressure",
    "degree_day_regression",
    "variable_base_fit",
    "ach_from_decay",
    "ach_from_decay_series",
    "ach_from_constant_injection",
    "hdd_monthly_hitchin",
    "cdd_monthly_hitchin",
    "degree_days_hitchin_months",
    "wind_speed_power_law",
    "wind_speed_log_law",
    "wind_speed_site",
    "wind_pressure_at_height",
  ];
  assert.equal(Object.keys(functions).length, 18);
  for (const name of later) assert.equal(Reflect.has(functions, name), false, name);
  assert.equal(
    later.join(","),
    "enhanced_flow,stack_pressure,degree_day_regression,variable_base_fit,ach_from_decay,ach_from_decay_series,ach_from_constant_injection,hdd_monthly_hitchin,cdd_monthly_hitchin,degree_days_hitchin_months,wind_speed_power_law,wind_speed_log_law,wind_speed_site,wind_pressure_at_height",
  );
});

await test("Given absent bit fields and malformed streams, When decoded, Then none stays empty and corruption fails", (): void => {
  assert.deepEqual(decode("-"), []);
  assert.ok(Object.is(decode(bits([-0]))[0], -0));
  assert.throws((): number[] => decode("bad"));
  assert.throws((): string[][] => resultRows("END 1"));
});
