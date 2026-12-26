import * as functions from "./functions.ts";
import * as measured from "./functions_u.ts";
import { setEngine, setErrorFactory } from "./engine.ts";
import { load } from "../../wasm/js/energy-basic.js";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
const registrations = {
  HDD_MONTHLY_HITCHIN: functions.hdd_monthly_hitchin,
  CDD_MONTHLY_HITCHIN: functions.cdd_monthly_hitchin,
  WIND_SPEED_POWER_LAW: functions.wind_speed_power_law,
  WIND_SPEED_LOG_LAW: functions.wind_speed_log_law,
  WIND_SPEED_SITE: functions.wind_speed_site,
  WIND_PRESSURE_AT_HEIGHT: functions.wind_pressure_at_height,
  ACH_FROM_DECAY: functions.ach_from_decay,
  ACH_FROM_CONSTANT_INJECTION: functions.ach_from_constant_injection,
  DEGREE_DAYS_HITCHIN_MONTHS: functions.degree_days_hitchin_months,
  ACH_FROM_DECAY_SERIES: functions.ach_from_decay_series,
  DEGREE_DAY_REGRESSION: functions.degree_day_regression,
  VARIABLE_BASE_FIT: functions.variable_base_fit,

  BALANCE_POINT: functions.balance_point,
  DEGREE_DAY_ENERGY: functions.degree_day_energy,
  UA_FROM_ENERGY: functions.ua_from_energy,
  HDD_SINGLE_TRIANGLE: functions.hdd_single_triangle,
  CDD_SINGLE_TRIANGLE: functions.cdd_single_triangle,
  HDD_DOUBLE_TRIANGLE: functions.hdd_double_triangle,
  CDD_DOUBLE_TRIANGLE: functions.cdd_double_triangle,
  HDD_MEAN: functions.hdd_mean,
  CDD_MEAN: functions.cdd_mean,
  HDD_MET_OFFICE: functions.hdd_met_office,
  CDD_MET_OFFICE: functions.cdd_met_office,
  HDD_MONTHLY_ERBS: functions.hdd_monthly_erbs,
  CDD_MONTHLY_ERBS: functions.cdd_monthly_erbs,
  SHERMAN_GRIMSRUD_FLOW: functions.sherman_grimsrud_flow,
  AIR_CHANGES_PER_HOUR: functions.air_changes_per_hour,
  WIND_PRESSURE: functions.wind_pressure,
  POWER_LAW_FLOW: functions.power_law_flow,
  POWER_LAW_FIT: functions.power_law_fit,
  LEAKAGE_AREA: functions.leakage_area,
  SUPERPOSE_FLOWS: functions.superpose_flows,
  NEUTRAL_LEVEL: functions.neutral_level,
  STACK_FLOWS: functions.stack_flows,
  RC1_TIME_CONSTANT: functions.rc1_time_constant,
  RC1_STEADY: functions.rc1_steady,
  RC1_STEP: functions.rc1_step,
  RC1_HEAT_FOR_SETPOINT: functions.rc1_heat_for_setpoint,
  RC1_SIMULATE: functions.rc1_simulate,
  RC1_HEAT_FOR_SETPOINTS: functions.rc1_heat_for_setpoints,
  TWO_NODE_STEADY: functions.two_node_steady,
  TWO_NODE_TIME_CONSTANTS: functions.two_node_time_constants,
  TWO_NODE_STEP: functions.two_node_step,
  TWO_NODE_SIMULATE: functions.two_node_simulate,
  HDD_SINGLE_SINE: functions.hdd_single_sine,
  CDD_SINGLE_SINE: functions.cdd_single_sine,
  HDD_DOUBLE_SINE: functions.hdd_double_sine,
  CDD_DOUBLE_SINE: functions.cdd_double_sine,
  CDD_SINGLE_SINE_HORIZONTAL: functions.cdd_single_sine_horizontal,
  CDD_SINGLE_SINE_VERTICAL: functions.cdd_single_sine_vertical,
  CDD_DOUBLE_SINE_HORIZONTAL: functions.cdd_double_sine_horizontal,
  CDD_DOUBLE_SINE_VERTICAL: functions.cdd_double_sine_vertical,
  HDD_HOURLY: functions.hdd_hourly,
  CDD_HOURLY: functions.cdd_hourly,
  DEGREE_DAY_SUM: functions.degree_day_sum,
  TEMPERATURE_BINS: functions.temperature_bins,
  DEGREE_DAYS_FROM_BINS: functions.degree_days_from_bins,
  BIN_ENERGY: functions.bin_energy,
  ENHANCED_FLOW: functions.enhanced_flow,
  STACK_PRESSURE: functions.stack_pressure,
  FIVE_R1C_STEP_CN: functions.five_r1c_step_cn,
  FIVE_R1C_STEP_EXACT: functions.five_r1c_step_exact,
  FIVE_R1C_DEMAND_CN: functions.five_r1c_demand_cn,
  ISO13790_GAIN_SPLIT: functions.iso13790_gain_split,
  RC_NETWORK_STEADY: functions.rc_network_steady,
  RC_NETWORK_TIME_CONSTANTS: functions.rc_network_time_constants,
  RC_NETWORK_STEP_EXACT: functions.rc_network_step_exact,
  RC_NETWORK_STEP_CN: functions.rc_network_step_cn,
  HEATING_ENERGY_YEAR: functions.heating_energy_year,
  HEATING_ENERGY_FROM_DEGREE_DAYS: functions.heating_energy_from_degree_days,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_energy_basic_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
  for (const [name, fn] of Object.entries(measured))
    CustomFunctions.associate(name.toUpperCase(), fn);
});
