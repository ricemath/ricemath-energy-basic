import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/energy-basic.js";
import { setEngine } from "../src/engine.ts";
import {
  hdd_met_office,
  degree_day_energy,
  enhanced_flow,
  power_law_fit,
  rc1_step,
  balance_point,
  degree_day_sum,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: example.ts <wasm module>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number | number[][]): void {
  let value: string;
  try {
    const result = calculate();
    value =
      typeof result === "number"
        ? result.toPrecision(12)
        : result
            .map((row): string => row.map((v): string => v.toPrecision(12)).join(", "))
            .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    value = error.message;
  }
  console.log(`${formula} | ${value}`);
}

console.log("Formula | Result (12 significant digits; spilled rows separated by semicolons)");
cell("=ENERGYBASIC.HDD_MET_OFFICE(5,20,15.5)", (): number => hdd_met_office(5, 20, 15.5));
cell("=ENERGYBASIC.DEGREE_DAY_ENERGY(100,4.125,0.9)", (): number =>
  degree_day_energy(100, 4.125, 0.9),
);
cell("=ENERGYBASIC.ENHANCED_FLOW(0.1,0.65,10,3,0.01,0.02,0.8)", (): number =>
  enhanced_flow(0.1, 0.65, 10, 3, 0.01, 0.02, 0.8),
);
cell("=ENERGYBASIC.POWER_LAW_FIT({10;20;40},{0.4;0.6;0.9})", (): number[][] =>
  power_law_fit([[10], [20], [40]], [[0.4], [0.6], [0.9]]),
);
cell("=ENERGYBASIC.RC1_STEP(0.01,1000000,3600,20,5,500)", (): number =>
  rc1_step(0.01, 1e6, 3600, 20, 5, 500),
);
cell("=ENERGYBASIC.BALANCE_POINT(21,600,0)", (): number => balance_point(21, 600, 0));
cell("=ENERGYBASIC.DEGREE_DAY_SUM({5,20,7},15.5,0,1)", (): number =>
  degree_day_sum([[5, 20, 7]], 15.5, 0, 1),
);
