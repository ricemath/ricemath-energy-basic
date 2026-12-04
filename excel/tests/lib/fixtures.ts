import assert from "node:assert/strict";

export function decode(text: string): number[] {
  if (text === "-" || text === "") return [];
  return text.split(",").map((word): number => {
    assert.match(word, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${word}`));
    return view.getFloat64(0);
  });
}
export function bits(values: number[]): string {
  return values.map((value): string => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
  }).join(",");
}
export function fixtures(text: string): string[][] {
  return text.split(/\r?\n/).filter((line): boolean => !!line && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}
export function results(text: string): {name: string; id: string; args: number[]; status: number; values: number[]}[] {
  return fixtures(text).filter((row): boolean => row[0] === "R" && row[1] === "f64")
    .map((row) => {
      const [, , name, id, args, status, values] = row;
      assert.ok(name && id && args && status && values);
      return {name, id, args: decode(args), status: Number(status), values: decode(values)};
    });
}
