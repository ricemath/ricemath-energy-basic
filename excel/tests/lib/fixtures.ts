import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function decode(text: string): number[] {
  if (text === "-" || text === "") return [];
  return text.split(",").map((word): number => {
    assert.match(word, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${word}`), true);
    return view.getFloat64(0, true);
  });
}

export function bits(values: number[]): string {
  return values
    .map((value): string => {
      const view = new DataView(new ArrayBuffer(8));
      view.setFloat64(0, value, true);
      return view.getBigUint64(0, true).toString(16).padStart(16, "0");
    })
    .join(",");
}

export async function fixtureRows(file: string): Promise<string[][]> {
  const folder = file.startsWith("values") ? "fixtures" : "data";
  const text = await readFile(new URL(`../../../tests/${folder}/${file}`, import.meta.url), "utf8");
  return text
    .split(/\r?\n/)
    .filter((line): boolean => !!line && !line.startsWith("#") && !line.startsWith("function\t"))
    .map((line): string[] => line.split("\t"));
}

export function resultRows(text: string): string[][] {
  const lines = text.trimEnd().split(/\r?\n/);
  assert.equal(lines.pop(), `END ${String(lines.length)}`, "complete native result stream");
  return lines
    .map((line): string[] => {
      const fields = line.split("\t");
      assert.equal(fields.length, 8);
      assert.equal(fields[0], "R");
      assert.ok(fields[1] === "f64" || fields[1] === "f32");
      assert.match(fields[5] ?? "", /^\d+$/);
      return fields;
    })
    .filter((fields): boolean => fields[1] === "f64");
}
