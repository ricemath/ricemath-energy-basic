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

const wrapper = await load(await readFile(wasm));
const snake = (name: string): string =>
  name.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
function members(): string[] {
  // Excel cells carry numbers; bigint and explicit precision forms remain JavaScript members.
  return Object.keys(wrapper.f64).filter(
    (name): boolean => name !== "call" && !/(F32|Ratio)$/.test(name),
  );
}
function coverage(bindings: object): void {
  for (const member of members()) {
    assert.equal(
      typeof Reflect.get(bindings, snake(member)),
      "function",
      `missing custom function ${member}`,
    );
  }
}
// Native layout: n, capacitance[n], g_out[n], g[n][n], then the scalars and node lists.
function networkInputs(name: string, v: number[]): unknown[] {
  let index = 1;
  const n = v[0] ?? NaN;
  const take = (count: number): number[] => v.slice(index, (index += count));
  const row = (): number[][] => [take(n)];
  const net = [row(), row(), Array.from({ length: n }, (): number[] => take(n))];
  if (name === "rc_network_time_constants") return net;
  const first = take(1)[0];
  if (name === "rc_network_steady") return [...net, first, row()];
  return [...net, first, row(), take(1)[0], row()];
}
function assertExcelError(
  invoke: () => unknown,
  status: string | undefined,
  field: string | undefined,
  label: string,
): void {
  const kind = Number(status) & 255;
  assert.throws(
    invoke,
    (error: unknown): boolean =>
      error instanceof Error &&
      error.message.includes(kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!") &&
      (field === "-" || error.message.includes(field ?? "")),
    label,
  );
}
function inputs(name: string, v: number[]): unknown[] {
  const column = (values: number[]): number[][] => [values];
  if (name.startsWith("five_r1c_"))
    return [column(v.slice(0, 6)), v[6], v[7], column(v.slice(8, 13)), ...v.slice(13)];
  if (name.startsWith("rc_network_")) return networkInputs(name, v);
  if (name === "power_law_fit")
    return [column(v.slice(2, 2 + (v[0] ?? NaN))), column(v.slice(2 + (v[0] ?? NaN)))];
  if (name.endsWith("_hourly")) return [column(v.slice(1)), v[0]];
  if (name === "degree_day_sum")
    return [
      Array.from({ length: (v.length - 3) / 2 }, (_, i): number[] => v.slice(3 + i * 2, 5 + i * 2)),
      ...v.slice(0, 3),
    ];
  if (name === "two_node_steady" || name === "two_node_time_constants")
    return [column(v.slice(0, 5)), ...v.slice(5)];
  if (name === "two_node_step")
    return [column(v.slice(0, 5)), v[5], column(v.slice(6, 8)), ...v.slice(8)];
  // Native lists store each length immediately before its values, including output buffers.
  const shapes: Record<string, [number, number[]]> = {
    neutral_level: [4, [3]],
    stack_flows: [4, [3, 1]],
    degree_days_hitchin_months: [3, [2]],
    ach_from_decay_series: [1, [1, 1]],
    degree_day_regression: [2, [1, 1]],
    variable_base_fit: [4, [1, 1]],
    rc1_simulate: [4, [1, 1, 1]],
    rc1_heat_for_setpoints: [4, [1, 1, 1]],
    two_node_simulate: [8, [1, 1, 1, 2]],
    temperature_bins: [2, [1, 1]],
    degree_days_from_bins: [2, [1, 1]],
    bin_energy: [3, [1, 1]],
  };
  const shape = shapes[name];
  if (shape) {
    const [offset, widths] = shape;
    let index = offset;
    const lists = widths.map((width): number[][] => {
      const length = v[index++] ?? NaN;
      const values = v.slice(index, index + length * width);
      index += length * width;
      return width === 1
        ? column(values)
        : Array.from({ length }, (_, i): number[] => values.slice(i * width, (i + 1) * width));
    });
    assert.equal(index, v.length, `${name} complete argument layout`);
    if (name === "two_node_simulate")
      return [column(v.slice(0, 5)), v[5], column(v.slice(6, 8)), ...lists.slice(0, 3)];
    if (name.startsWith("rc1_")) return [...v.slice(0, 4), ...lists.slice(0, 2)];
    if (name === "temperature_bins") return [lists[0], v[0], v[1], lists[1]];
    if (name === "neutral_level" || name === "stack_flows") return [lists[0], ...v.slice(0, 4)];
    if (name === "degree_days_hitchin_months") return [lists[0], ...v.slice(0, 3)];
    return [...lists, ...v.slice(0, offset)];
  }
  return v;
}
await test("Given every f64 member, When coverage runs, Then missing bindings fail with their member name", async (): Promise<void> => {
  coverage(functions);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map((match): string => match[1] ?? "");
  assert.equal(new Set(ids).size, ids.length);
  assert.deepEqual(
    ids.sort(),
    Object.keys(functions)
      .map((name): string => name.toUpperCase())
      .sort(),
  );
  for (const member of members()) {
    const missing = { ...functions };
    Reflect.deleteProperty(missing, snake(member));
    assert.throws(
      (): void => {
        coverage(missing);
      },
      (error: unknown): boolean => error instanceof Error && error.message.includes(member),
    );
  }
});
// The whole-task records are not in the native fixture stream; replay their worked examples
// against the wasm module directly (same bits, one flattened row).
function replayWholeTask(): void {
  const mean = [0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5];
  const sigma = Array.from({ length: 12 }, (): number => 3);
  const year = wrapper.f64.heatingEnergyYear({
    meanTemperatures: mean,
    dailySigmas: sigma,
    leapYear: false,
    tSet: 20,
    gains: 500,
    ua: 200,
    efficiency: 0.9,
  });
  const row = functions.heating_energy_year([mean], [sigma], 0, 20, 500, 200, 0.9)[0] ?? [];
  assert.equal(
    bits(row),
    bits([
      year.baseTemperature,
      ...year.degreeDays,
      year.degreeDaysYear,
      ...year.energyKwhMonths,
      year.energyKwhYear,
      year.heatKwhYear,
      year.meanPowerW,
    ]),
  );
  const direct = wrapper.f64.heatingEnergyFromDegreeDays({
    degreeDaysYear: year.degreeDaysYear,
    ua: 200,
    efficiency: 0.9,
  });
  assert.equal(
    bits(functions.heating_energy_from_degree_days(year.degreeDaysYear, 200, 0.9).flat()),
    bits([direct.heatKwh, direct.energyKwh]),
  );
  assert.throws(
    (): unknown => functions.heating_energy_from_degree_days(-1, 200, 0.9),
    (error: unknown): boolean => error instanceof Error && error.message.includes("#NUM!"),
  );
}
await test("Given native fixture results, When every R line runs, Then bits and Excel errors match", async (): Promise<void> => {
  coverage(functions);
  const extended = spawnSync(
    "nice",
    [
      "-n",
      "10",
      "cargo",
      "run",
      "--offline",
      "--locked",
      "-j",
      "2",
      "--quiet",
      "-p",
      "ricemath-energy-basic-wasm",
      "--example",
      "fixture_results",
      "--",
      "--excel",
      "--x24",
    ],
    {
      cwd: new URL("../../", import.meta.url),
      encoding: "utf8",
      timeout: 180000,
      maxBuffer: 256 * 1024 * 1024,
    },
  );
  assert.equal(extended.status, 0, extended.stderr);
  const rows = resultRows(extended.stdout);
  assert.equal(rows.length, 6766 + 76);
  assert.equal(resultRows(await readFile(results, "utf8")).length, 6766);
  const seen = new Set<string>();
  for (const fields of rows) {
    const [, , native = "", id = "", args = "", status = "", expected = "", field] = fields;
    const name = native.replace("iso13790_5r1c", "five_r1c");
    const fn: unknown = Reflect.get(functions, name);
    assert.equal(typeof fn, "function", `missing custom function ${name}`);
    const invoke = (): unknown =>
      Reflect.apply(fn as (...args: unknown[]) => unknown, undefined, inputs(name, decode(args)));
    if (status === "0") {
      const value = invoke();
      assert.ok(typeof value === "number" || Array.isArray(value));
      assert.equal(
        bits(typeof value === "number" ? [value] : (value as number[][]).flat()),
        expected,
        `${name} ${id}`,
      );
    } else {
      assertExcelError(invoke, status, field, `${name} ${id}`);
    }
    seen.add(name);
  }
  replayWholeTask();
  seen.add("heating_energy_year");
  seen.add("heating_energy_from_degree_days");
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), `no replay for ${name}`);
  for (const file of [
    "triangle",
    "neutral_level",
    "rc1_series",
    "rc2_series",
    "bins",
    "hitchin",
    "tracer_gas",
    "variable_base",
    "wind_profile",
  ])
    assert.equal(
      rows.filter((row): boolean => row[3]?.startsWith(`${file}.tsv:`) ?? false).length,
      (await fixtureRows(`${file}.tsv`)).length,
    );
  console.log(
    `Excel replay: ${String(rows.length)} f64 rows, all ${String(seen.size)} custom functions`,
  );
});

await test("Given absent bit fields and malformed streams, When decoded, Then none stays empty and corruption fails", (): void => {
  assert.deepEqual(decode("-"), []);
  assert.ok(Object.is(decode(bits([-0]))[0], -0));
  assert.throws((): number[] => decode("bad"));
  assert.throws((): string[][] => resultRows("END 1"));
});
