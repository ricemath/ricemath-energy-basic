import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import { evalFormula } from "./lib/formula.ts";

const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
const document = await readFile(new URL("docs/excel.md", root), "utf8");

function block(text: string, language: string): string {
  const section = text.split(marker)[1];
  assert.ok(section, "docs/excel.md: missing example marker");
  const result = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(section);
  assert.ok(result?.[1], `docs/excel.md: missing ${language} block after marker`);
  return result[1] + "\n";
}

function compareOutput(text: string, output: string): void {
  const expected = block(text, "text").split("\n");
  const actual = output.split("\n");
  const start = text.indexOf("```text\n", text.indexOf(marker)) + "```text\n".length;
  const firstLine = text.slice(0, start).split("\n").length;
  for (let i = 0; i < Math.max(expected.length, actual.length); i++) {
    assert.equal(actual[i], expected[i], `docs/excel.md line ${String(firstLine + i)}`);
  }
}

await test("Given the document, when the example runs, then its output and source match", async (): Promise<void> => {
  const path = process.env.RICEMATH_ENERGY_BASIC_WASM;
  assert.ok(path, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", path],
    { cwd: root, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  const source = await readFile(new URL("excel/examples/example.ts", root), "utf8");
  assert.equal(block(document, "ts"), source, "documented TypeScript must equal example.ts");
});

await test("Given a changed output line, when compared, then it fails and names the line", (): void => {
  const output = block(document, "text");
  const start = document.indexOf(output);
  const firstLine = document.slice(0, start).split("\n").length;
  const lines = output.trimEnd().split("\n");
  for (let i = 0; i < lines.length; i++) {
    const changed = [...lines];
    changed[i] = `${changed[i] ?? ""} changed`;
    const modified =
      document.slice(0, start) + document.slice(start).replace(output, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(modified, output);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(firstLine + i)}(?:\\D|$)`),
      },
    );
  }
});

await test("Given metadata, when the document is read, then every Excel id has a table row", async (): Promise<void> => {
  const metadata = JSON.parse(
    await readFile(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const names = Array.from(
    document.matchAll(/^\| \[`ENERGYBASIC\.([A-Z_0-9]+)`\]\(#/gm),
    (match): string => match[1] ?? "",
  );
  const plain = metadata.functions.filter((fn): boolean => !fn.id.endsWith("_U"));
  assert.deepEqual(names.sort(), plain.map((fn): string => fn.id).sort());
});

await test("Given the guide, when read, then required sections and owner steps are present", (): void => {
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${heading}\n`), `missing section: ${heading}`);
  }
  for (const heading of ["How it works", "Build and sideload", "Lint and tests", "Example"]) {
    assert.ok(document.includes(`### ${heading}\n`), `missing technical section: ${heading}`);
  }
  assert.match(document, /owner steps[^\n]*not run by the gate/i);
  assert.match(document, /Insert > Add-ins > Upload My Add-in/);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /\bTODO\b/);
});

await test("Given each function section, when its example is replayed, then the shown result is equal", async (): Promise<void> => {
  const path = process.env.RICEMATH_ENERGY_BASIC_WASM;
  assert.ok(path, "RICEMATH_ENERGY_BASIC_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const functions: Record<string, unknown> = { ...fns };
  const body = document.split("\n## Technical notes")[0] ?? "";
  const blocks = Array.from(
    body.matchAll(/^ *```text\n *(=ENERGYBASIC\.[^\n]*)\n *([^\n]*)\n *```$/gm),
  );
  const sections = body.split(/^### `/m).length - 1;
  assert.equal(blocks.length, sections + 2, "one example per function and two in Quick start");
  for (const [, formula, shown] of blocks) {
    assert.equal(
      await evalFormula(functions, formula ?? ""),
      shown,
      `docs/excel.md: ${formula ?? ""}`,
    );
  }
});

await test("Given the README, when read, then it links to both Excel documents once in the build text", async (): Promise<void> => {
  const readme = await readFile(new URL("README.md", root), "utf8");
  const base = "https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/";
  assert.equal(readme.split(`[docs/excel.md](${base}excel.md)`).length, 2);
  assert.equal(readme.split(`[docs/excel-xll.md](${base}excel-xll.md)`).length, 2);
  const buildLine = readme
    .split("\n")
    .find(
      (line): boolean => line.startsWith("- ") && line.includes(`[docs/excel.md](${base}excel.md)`),
    );
  assert.ok(buildLine, "Excel build instructions must be in a README bullet");
  assert.ok(
    buildLine.includes(`[docs/excel-xll.md](${base}excel-xll.md)`),
    "both Excel guides must be beside the other bindings in the same build bullet",
  );
});
