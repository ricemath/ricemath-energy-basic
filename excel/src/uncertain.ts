// Support for the _U custom functions (generated in functions_u.ts).

import type { Measure, Measured, MeasuredList } from "../../wasm/js/energy-basic.js";
import { call, engine, errorCell } from "./engine.ts";

/** One cell of a result row: a number, the note text or an Excel error. */
export type Cell = number | string | Error;

type MeasuredCall = (...args: Measure[]) => Measured | MeasuredList | undefined;

// An empty cell has no standard deviation: it counts as 0.
function blankIsZero(value: unknown): number {
  return value === null || value === undefined || value === "" ? 0 : (value as number);
}

// Rows of value, std_dev and note: one row for each output of the function.
export function measuredRows(member: string, values: number[], sds: number[]): Cell[][] {
  const inputs = values.map((value, i): Measure => ({ value, stdDev: blankIsZero(sds[i]) }));
  const fn = Reflect.get(engine().f64, member) as MeasuredCall;
  const raw = call((): Measured | MeasuredList | undefined => fn(...inputs));
  const list: (Measured | null)[] = Array.isArray(raw) ? raw : [raw ?? null];
  const warnings: string[] = Array.isArray(raw) ? raw.warnings : (raw?.warnings ?? []);
  const reasons = Array.isArray(raw) ? raw.unavailable : [];
  if (list.every((item): boolean => item === null)) {
    throw errorCell("#NUM!", "unavailable: no finite uncertainty");
  }
  return list.map((item, index): Cell[] => {
    if (item === null) {
      const why = reasons.find((entry): boolean => entry.index === index)?.reason;
      const note = why ?? "no finite uncertainty";
      return [errorCell("#N/A", note), errorCell("#N/A", note), `unavailable: ${note}`];
    }
    return [item.value, item.stdDev, warnings.join("; ")];
  });
}
