import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "energybasic-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 45000,
  });
}
await test("Given metadata, when checked, then all 68 ids match registration", (): void => {
  const dir = sandbox();
  const result = run(dir, "functions-json", "--check");
  assert.equal(result.status, 0, result.stderr);
  const metadata = JSON.parse(
    readFileSync(join(dir, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; parameters: { dimensionality: string }[] }[];
  };
  const source = readFileSync(join(dir, "excel/src/register.ts"), "utf8");
  const ids = Array.from(
    source.matchAll(/^  ([A-Z_0-9]+): functions\./gm),
    (m): string => m[1] ?? "",
  );
  const plain = metadata.functions.filter((fn): boolean => !fn.id.endsWith("_U"));
  assert.deepEqual(ids.sort(), plain.map((fn): string => fn.id).sort());
  assert.equal(plain.length, 68);
  assert.ok(
    metadata.functions.some((fn): boolean =>
      fn.parameters.some((p): boolean => p.dimensionality === "matrix"),
    ),
  );
});
await test("Given changed or missing docs, when checked, then the function is named", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/src/functions.ts");
  const original = readFileSync(path, "utf8");
  for (const source of [
    original.replace("Set temperature, finite", "Changed temperature, finite"),
    original.replace(
      "@param t_set Set temperature, finite, in the chosen temperature unit.",
      "@param t_set",
    ),
    original.replace("Returns the balance-point temperature from set point and gains.", ""),
  ]) {
    writeFileSync(path, source);
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /BALANCE_POINT/);
  }
});
await test("Given a manifest, when validated, then wrong namespace and missing resources fail", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const source of [
    original.replaceAll("ENERGYBASIC", "WRONG"),
    original.replace("functions.html", "missing.html"),
    original.replace("</OfficeApp>", "</Broken>"),
    original.replace("0.1.2.0", "9.0.0.0"),
  ]) {
    writeFileSync(path, source);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});

await test("Given tsc, when built, then layout and resources are preserved", (): void => {
  const dir = sandbox();
  cpSync(new URL("wasm/js", root), join(dir, "wasm/js"), { recursive: true });
  const result = run(dir, "build", join(dir, "dist"));
  assert.equal(result.status, 0, result.stderr);
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/energy-basic.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(dir, "dist", file)).length);
  }
  assert.match(result.stdout, /SKIPPED: wasm module/);
  const wasm = process.env.RICEMATH_ENERGY_BASIC_WASM;
  if (wasm) {
    mkdirSync(join(dir, "target/wasm"), { recursive: true });
    cpSync(wasm, join(dir, "target/wasm/ricemath_energy_basic_wasm.wasm"));
    const built = run(dir, "build", join(dir, "dist"));
    assert.equal(built.status, 0, built.stderr);
    assert.deepEqual(
      readFileSync(join(dir, "dist/excel/src/ricemath_energy_basic_wasm.wasm")),
      readFileSync(wasm),
    );
  }
  const manifest = join(dir, "excel/manifest.xml");
  writeFileSync(manifest, readFileSync(manifest, "utf8").replace("functions.html", "missing.html"));
  assert.match(run(dir, "build", join(dir, "dist")).stderr, /Missing build resource/);
});
