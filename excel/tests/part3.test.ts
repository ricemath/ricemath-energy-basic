import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_ENERGY_BASIC_WASM;
assert.ok(path);
const wrapper = await load(await readFile(path));
setEngine(wrapper);
const net = { cAir: 1e6, cMass: 2e7, gAirOut: 100, gAirMass: 500, gMassOut: 20 };
const leaks = [
  [0, 0.02, 0.5],
  [4, 0.03, 0.7],
];
const cases: [string, unknown[], unknown[]][] = [
  ["leakageArea", [0.02, 0.65, 4, 1.2, 0.6], [0.03, 0.5, 10, 1.3, 1]],
  ["superposeFlows", [1, 2, 0.65, 0], [0, 3, 0.5, 1]],
  ...["neutralLevel", "stackFlows"].map((name): [string, unknown[], unknown[]] => [
    name,
    [leaks, 1.2, 9.81, 300, 280],
    [leaks, 1.3, 9.8, 280, 300],
  ]),
  ["rc1TimeConstant", [0.01, 1e6], [0.02, 2e6]],
  ["rc1Steady", [0.01, 5, 100], [0.02, -5, -100]],
  ["rc1Step", [0.01, 1e6, 0, 20, 5, 100], [0.02, 2e6, 3600, 18, -5, 1000]],
  ["rc1HeatForSetpoint", [0.01, 1e6, 600, 20, 5, 21], [0.02, 2e6, 3600, 18, -5, 17]],
  ...["rc1Simulate", "rc1HeatForSetpoints"].map((name): [string, unknown[], unknown[]] => [
    name,
    [0.01, 1e6, 600, 20, [5, 6], [100, 200]],
    [0.02, 2e6, 3600, 18, [-5], [20]],
  ]),
  ["twoNodeSteady", [net, 5, 100, 200], [net, -5, -100, 0]],
  ["twoNodeTimeConstants", [net], [{ ...net, gAirMass: 0 }]],
  ["twoNodeStep", [net, 0, [20, 19], 5, 100, 200], [net, 3600, [18, 17], -5, 0, -100]],
  [
    "twoNodeSimulate",
    [net, 600, [20, 19], [5, 6], [100, 200], [0, 10]],
    [net, 0, [18, 17], [-5], [0], [-100]],
  ],
  ...["hddSingleSine", "cddSingleSine"].map((name): [string, unknown[], unknown[]] => [
    name,
    [0, 20, 10],
    [5, 5, 5],
  ]),
  ...["hddDoubleSine", "cddDoubleSine"].map((name): [string, unknown[], unknown[]] => [
    name,
    [0, 20, 3, 10],
    [5, 5, 5, 6],
  ]),
  ...["cddSingleSineHorizontal", "cddSingleSineVertical"].map(
    (name): [string, unknown[], unknown[]] => [name, [0, 20, 10, 15], [5, 5, 5, 6]],
  ),
  ...["cddDoubleSineHorizontal", "cddDoubleSineVertical"].map(
    (name): [string, unknown[], unknown[]] => [name, [0, 20, 3, 10, 15], [5, 5, 5, 5, 6]],
  ),
  ...["hddHourly", "cddHourly"].map((name): [string, unknown[], unknown[]] => [
    name,
    [[0, 20], 10],
    [[5], 5],
  ]),
  [
    "degreeDaySum",
    [
      [
        [0, 20],
        [5, 15],
      ],
      10,
      "heating",
      "single_sine",
    ],
    [[[5, 5]], 5, "cooling", "mean"],
  ],
  ["temperatureBins", [[0, 2, 4], 0, 2, [0, 1, 0]], [[-5, 20], 0, 1, [0]]],
  ["degreeDaysFromBins", [[0, 20], [12, 12], 10, "heating"], [[5], [24], 5, "cooling"]],
  ["binEnergy", [[0, 20], [12, 12], 100, 10, 0.8], [[5], [0], 0, 5, 1]],
];
function excelArgs(name: string, args: unknown[]): unknown[] {
  return args.map((value, index): unknown => {
    if (value === net || (typeof value === "object" && !Array.isArray(value)))
      return [Object.values(value as typeof net)];
    if (typeof value === "string")
      return ["heating", "mean"].includes(value) ? 0 : value === "single_sine" ? 2 : 1;
    if (Array.isArray(value) && !Array.isArray(value[0])) return [value];
    if (name === "temperatureBins" && index === 3) return value;
    return value;
  });
}
for (const [member, first, second] of cases) {
  await test(`Given two valid inputs, When ${member} runs, Then wrapper bits match`, (): void => {
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    const fn: unknown = Reflect.get(functions, name);
    assert.equal(typeof fn, "function", `missing custom function ${member}`);
    for (const input of [first, second]) {
      const expected: unknown = Reflect.apply(
        Reflect.get(wrapper.f64, member) as (...args: unknown[]) => unknown,
        wrapper.f64,
        structuredClone(input),
      );
      const actual: unknown = Reflect.apply(
        fn as (...args: unknown[]) => unknown,
        undefined,
        excelArgs(member, input),
      );
      const flat = (value: unknown): unknown =>
        Array.isArray(value) ? value.flat(Infinity) : value;
      assert.deepEqual(flat(actual), flat(expected), member);
    }
  });
}
await test("Given invalid inputs in each module, When called, Then Excel NUM errors retain fields", (): void => {
  for (const [name, input, field] of [
    ["leakage_area", [-1, 0.5, 4, 1.2, 1], "c"],
    ["rc1_time_constant", [0, 1], "r"],
    ["two_node_time_constants", [[[0, 1, 1, 1, 1]]], "c_air"],
    ["hdd_single_sine", [20, 0, 10], "t_max"],
    ["hdd_hourly", [[], 10], "temps"],
  ] as const) {
    assert.throws(
      (): unknown =>
        Reflect.apply(
          Reflect.get(functions, name) as (...args: unknown[]) => unknown,
          undefined,
          structuredClone(input),
        ),
      new RegExp(`#NUM!.*${field}`),
    );
  }
});

await test("Given malformed ranges and selectors, When called, Then Excel VALUE errors identify invalid call shapes", (): void => {
  for (const [name, input] of [
    ["neutral_level", [[[0, 1]], 1.2, 9.81, 300, 280]],
    ["two_node_step", [[[1, 1, 1, 1, 1]], 1, [[20]], 0, 0, 0]],
    ["degree_day_sum", [[[0, 20]], 10, 0.5, 0]],
    ["degree_day_sum", [[[0, 20]], 10, 0, Infinity]],
    ["degree_days_from_bins", [[[0]], [[24]], 10, -1]],
  ] as const) {
    assert.throws(
      (): unknown =>
        Reflect.apply(
          Reflect.get(functions, name) as (...args: unknown[]) => unknown,
          undefined,
          structuredClone(input),
        ),
      /#VALUE!/,
    );
  }
});
