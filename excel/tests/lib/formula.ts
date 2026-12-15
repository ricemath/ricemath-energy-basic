// Replays a worksheet formula text such as =ENERGYBASIC.NAME(1,{2;3}) through the binding code.

type Functions = Record<string, unknown>;

function splitArguments(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of text) {
    if (ch === "{") depth += 1;
    if (ch === "}") depth -= 1;
    if (ch === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else {
      current += ch;
    }
  }
  parts.push(current);
  return parts.map((part): string => part.trim());
}

function parseArgument(text: string): number | number[][] {
  if (!text.startsWith("{")) return Number(text);
  return text
    .slice(1, -1)
    .split(";")
    .map((row): number[] => row.split(",").map((cell): number => Number(cell)));
}

/** Format a result as the page shows it: 12 significant digits, rows split by semicolons. */
export function format(result: number | number[][]): string {
  if (typeof result === "number") return result.toPrecision(12);
  return result
    .map((row): string => row.map((v): string => v.toPrecision(12)).join(", "))
    .join("; ");
}

/** Evaluate one formula with the functions of excel/src/functions.ts. Return the shown text. */
export async function evalFormula(functions: Functions, formula: string): Promise<string> {
  const match = /^=ENERGYBASIC\.([A-Z_0-9]+)\((.*)\)$/.exec(formula);
  if (!match?.[1]) throw new Error(`not a formula: ${formula}`);
  const fn = functions[match[1].toLowerCase()];
  if (typeof fn !== "function") throw new Error(`no function: ${match[1]}`);
  const args = splitArguments(match[2] ?? "").map(parseArgument);
  try {
    return format(await Promise.resolve((fn as (...a: unknown[]) => number | number[][])(...args)));
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    return error.message;
  }
}
