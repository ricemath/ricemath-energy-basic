import { EnergyBasicError, STATUS } from "../../wasm/js/energy-basic.js";
import type { EnergyBasic } from "../../wasm/js/energy-basic.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: EnergyBasic | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: EnergyBasic): void {
  current = value;
}

export function engine(): EnergyBasic {
  if (!current) throw new Error("EnergyBasic engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof EnergyBasicError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** Build the error value for one cell of a result row, as the add-in reports bad input. */
export function errorCell(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
