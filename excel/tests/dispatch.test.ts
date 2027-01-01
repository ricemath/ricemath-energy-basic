import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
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

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
await test("Excel gate requires tools and preserves Excel files", async (): Promise<void> => {
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const before = await Promise.all(
    files.map((file): Promise<string> => readFile(new URL(`../${file}`, import.meta.url), "utf8")),
  );
  const section = gate.slice(
    gate.indexOf("fail() {"),
    gate.indexOf("# AUnit is a project dependency"),
  );
  assert.ok(section.startsWith("fail() {"));
  for (const tool of ["tsc", "eslint", "prettier"]) {
    const result = spawnSync("/bin/bash", ["-eu"], {
      input: `${section}\nrequire_tool ${tool}\nprintf 'unexpected continuation\\n'`,
      env: { ...process.env, PATH: "" },
      encoding: "utf8",
      timeout: 5000,
      cwd: new URL("../../", import.meta.url),
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
    assert.equal(result.stderr, `MISSING TOOL: ${tool}\n`);
    assert.equal(result.stdout, "");
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  }
  const after = await Promise.all(
    files.map((file): Promise<string> => readFile(new URL(`../${file}`, import.meta.url), "utf8")),
  );
  assert.deepEqual(after, before);
});

await test("gate rejects lint exceptions missing a rule or reason with file and line", (): void => {
  const checker = gate.split("<<'PYEXCEL'\n")[1]?.split("\nPYEXCEL")[0];
  assert.ok(checker);
  const disable = "// eslint" + "-disable";
  for (const [comment, status] of [
    [disable, 1],
    [`${disable}-next-line -- reason`, 1],
    [`${disable}-next-line rule`, 1],
    [`${disable}-next-line rule -- reason`, 0],
  ] as const) {
    const input = `import pathlib
class Sample:
    suffix = ".ts"
    def read_text(self): return ${JSON.stringify(comment)}
    def __str__(self): return "excel/src/example.ts"
pathlib.Path.rglob = lambda self, pattern: [Sample()]
${checker}`;
    const result: SpawnSyncReturns<string> = spawnSync("python3", ["-I", "-c", input], {
      encoding: "utf8",
      timeout: 5000,
    });
    assert.equal(result.status, status, result.stderr);
    if (status === 1) assert.match(result.stdout, /excel\/src\/example.ts:1: lint exception/);
  }
});
