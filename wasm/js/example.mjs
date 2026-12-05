import { readFileSync } from "node:fs";
import { EnergyBasicError, load } from "./energy-basic.js";

const m = await load(readFileSync(process.argv[2]));
const f = m.f64;
const print = (name, ...values) => console.log(name, ...values.map(String));
const net = { cAir: 1e6, cMass: 2e7, gAirOut: 100, gAirMass: 500, gMassOut: 20 };

print("hdd_met_office", f.hddMetOffice(5, 20, 15.5));
print("hdd_single_sine", f.hddSingleSine(5, 20, 15.5));
print("degree_day_sum", f.degreeDaySum(
  [[5, 15], [8, 22], [12, 30]], 15.5, "heating", "single_sine"));
print("balance_point", f.balancePoint(20, 500, 250));
print("enhanced_flow", f.enhancedFlow(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6));
const fit = f.powerLawFit([10, 20, 30, 50], [0.4, 0.62, 0.8, 1.1]);
print("power_law_fit", fit.c, fit.n, fit.rSquared);
print("rc1_step", f.rc1Step(0.01, 2e6, 3600, 20, 5, 1500));
print("two_node_step", ...f.twoNodeStep(net, 3600, [20, 19], 5, 1000, 200));
console.log("hdd_single_sine_f32", m.f32.hddSingleSine(5, 20, 15.5).toPrecision(9));
for (const call of [
  () => f.hddMean(10, 5, 18),
  () => f.twoNodeSteady({ ...net, cAir: 0 }, 5, 1000, 200),
]) {
  try {
    call();
    throw new Error("expected EnergyBasicError");
  } catch (error) {
    if (!(error instanceof EnergyBasicError)) throw error;
    console.log(`error code=${error.code} position=${error.position} field=${error.field} reason=${error.reason}`);
  }
}
