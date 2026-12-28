// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import RiceMathEnergyBasic

typealias ReplayFunction = @Sendable ([Double]) throws -> [Double]

enum ReplayTable {
    static let f64: [String: ReplayFunction] = [
        "degree_day_regression": { v in
            let s = try shaped(v, lead: 2, widths: [1, 1])
            let r = try degreeDayRegression(tMean: s.arrays[0].map { Double($0) }, energy: s.arrays[1].map { Double($0) }, base: Double(s.scalars[0]), kind: Int32(s.scalars[1]))
            return r.intercept.replayFlat + r.slope.replayFlat + r.rSquared.replayFlat
        },
        "variable_base_fit": { v in
            let s = try shaped(v, lead: 4, widths: [1, 1])
            let r = try variableBaseFit(tMean: s.arrays[0].map { Double($0) }, energy: s.arrays[1].map { Double($0) }, kind: Int32(s.scalars[0]), baseLo: Double(s.scalars[1]), baseHi: Double(s.scalars[2]), steps: Int(s.scalars[3]))
            return r.baseOut.replayFlat + r.intercept.replayFlat + r.slope.replayFlat + r.rSquared.replayFlat
        },
        "ach_from_decay_series": { v in
            let s = try shaped(v, lead: 1, widths: [1, 1])
            let r = try achFromDecaySeries(times: s.arrays[0].map { Double($0) }, conc: s.arrays[1].map { Double($0) }, cOut: Double(s.scalars[0]))
            return r.replayFlat
        },
        "degree_days_hitchin_months": { v in
            let s = try shaped(v, lead: 3, widths: [2])
            let r = try degreeDaysHitchinMonths(months: s.arrays[0].map { Double($0) }, base: Double(s.scalars[0]), k: Double(s.scalars[1]), kind: Int32(s.scalars[2]))
            return r.replayFlat
        },
        "two_node_steady": { v in
            let r = try twoNodeSteady(net: TwoNode(Array(v[0..<5])), tOut: Double(v[5]), qAir: Double(v[6]), qMass: Double(v[7]))
            return r.replayFlat
        },
        "two_node_time_constants": { v in
            let r = try twoNodeTimeConstants(net: TwoNode(Array(v[0..<5])))
            return r.replayFlat
        },
        "two_node_step": { v in
            let r = try twoNodeStep(net: TwoNode(Array(v[0..<5])), dt: Double(v[5]), state: Array(v[6..<8]).map { Double($0) }, tOut: Double(v[8]), qAir: Double(v[9]), qMass: Double(v[10]))
            return r.replayFlat
        },
        "power_law_fit": { v in
            let dp = Int(v[0]), q = Int(v[1])
            guard v.count == 2 + dp + q else { throw ReplayShape.bad }
            let r = try powerLawFit(dp: Array(v[2..<2 + dp]).map { Double($0) }, q: Array(v[(2 + dp)...]).map { Double($0) })
            return r.replayFlat
        },
        "hdd_hourly": { v in
            let r = try hddHourly(temps: Array(v[1...]).map { Double($0) }, base: Double(v[0]))
            return r.replayFlat
        },
        "cdd_hourly": { v in
            let r = try cddHourly(temps: Array(v[1...]).map { Double($0) }, base: Double(v[0]))
            return r.replayFlat
        },
        "degree_day_sum": { v in
            let r = try degreeDaySum(days: Array(v[3...]).map { Double($0) }, base: Double(v[0]), kind: Int32(v[1]), method: Int32(v[2]))
            return r.replayFlat
        },
        "hdd_mean": { v in
            let r = try hddMean(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "cdd_mean": { v in
            let r = try cddMean(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "hdd_met_office": { v in
            let r = try hddMetOffice(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "cdd_met_office": { v in
            let r = try cddMetOffice(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "hdd_single_sine": { v in
            let r = try hddSingleSine(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "cdd_single_sine": { v in
            let r = try cddSingleSine(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "hdd_double_sine": { v in
            let r = try hddDoubleSine(tMin: Double(v[0]), tMax: Double(v[1]), tMinNext: Double(v[2]), base: Double(v[3]))
            return r.replayFlat
        },
        "cdd_double_sine": { v in
            let r = try cddDoubleSine(tMin: Double(v[0]), tMax: Double(v[1]), tMinNext: Double(v[2]), base: Double(v[3]))
            return r.replayFlat
        },
        "cdd_single_sine_horizontal": { v in
            let r = try cddSingleSineHorizontal(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]), upper: Double(v[3]))
            return r.replayFlat
        },
        "cdd_single_sine_vertical": { v in
            let r = try cddSingleSineVertical(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]), upper: Double(v[3]))
            return r.replayFlat
        },
        "cdd_double_sine_horizontal": { v in
            let r = try cddDoubleSineHorizontal(tMin: Double(v[0]), tMax: Double(v[1]), tMinNext: Double(v[2]), base: Double(v[3]), upper: Double(v[4]))
            return r.replayFlat
        },
        "cdd_double_sine_vertical": { v in
            let r = try cddDoubleSineVertical(tMin: Double(v[0]), tMax: Double(v[1]), tMinNext: Double(v[2]), base: Double(v[3]), upper: Double(v[4]))
            return r.replayFlat
        },
        "hdd_monthly_erbs": { v in
            let r = try hddMonthlyErbs(tMean: Double(v[0]), sigma: Double(v[1]), base: Double(v[2]), days: Double(v[3]))
            return r.replayFlat
        },
        "cdd_monthly_erbs": { v in
            let r = try cddMonthlyErbs(tMean: Double(v[0]), sigma: Double(v[1]), base: Double(v[2]), days: Double(v[3]))
            return r.replayFlat
        },
        "balance_point": { v in
            let r = try balancePoint(tSet: Double(v[0]), gains: Double(v[1]), ua: Double(v[2]))
            return r.replayFlat
        },
        "degree_day_energy": { v in
            let r = try degreeDayEnergy(ua: Double(v[0]), degreeDays: Double(v[1]), efficiency: Double(v[2]))
            return r.replayFlat
        },
        "ua_from_energy": { v in
            let r = try uaFromEnergy(energy: Double(v[0]), degreeDays: Double(v[1]), efficiency: Double(v[2]))
            return r.replayFlat
        },
        "rc1_time_constant": { v in
            let r = try rc1TimeConstant(r: Double(v[0]), c: Double(v[1]))
            return r.replayFlat
        },
        "rc1_steady": { v in
            let r = try rc1Steady(r: Double(v[0]), tOut: Double(v[1]), q: Double(v[2]))
            return r.replayFlat
        },
        "rc1_step": { v in
            let r = try rc1Step(r: Double(v[0]), c: Double(v[1]), dt: Double(v[2]), t0: Double(v[3]), tOut: Double(v[4]), q: Double(v[5]))
            return r.replayFlat
        },
        "rc1_heat_for_setpoint": { v in
            let r = try rc1HeatForSetpoint(r: Double(v[0]), c: Double(v[1]), dt: Double(v[2]), t0: Double(v[3]), tOut: Double(v[4]), tSet: Double(v[5]))
            return r.replayFlat
        },
        "sherman_grimsrud_flow": { v in
            let r = try shermanGrimsrudFlow(ela: Double(v[0]), dt: Double(v[1]), wind: Double(v[2]), cStack: Double(v[3]), cWind: Double(v[4]))
            return r.replayFlat
        },
        "enhanced_flow": { v in
            let r = try enhancedFlow(c: Double(v[0]), n: Double(v[1]), dt: Double(v[2]), wind: Double(v[3]), cStack: Double(v[4]), cWind: Double(v[5]), shelter: Double(v[6]))
            return r.replayFlat
        },
        "air_changes_per_hour": { v in
            let r = try airChangesPerHour(flow: Double(v[0]), volume: Double(v[1]))
            return r.replayFlat
        },
        "stack_pressure": { v in
            let r = try stackPressure(rhoOut: Double(v[0]), g: Double(v[1]), height: Double(v[2]), tIn: Double(v[3]), tOut: Double(v[4]))
            return r.replayFlat
        },
        "wind_pressure": { v in
            let r = try windPressure(rho: Double(v[0]), cp: Double(v[1]), speed: Double(v[2]))
            return r.replayFlat
        },
        "power_law_flow": { v in
            let r = try powerLawFlow(c: Double(v[0]), n: Double(v[1]), dp: Double(v[2]))
            return r.replayFlat
        },
        "leakage_area": { v in
            let r = try leakageArea(c: Double(v[0]), n: Double(v[1]), dpRef: Double(v[2]), rho: Double(v[3]), cd: Double(v[4]))
            return r.replayFlat
        },
        "superpose_flows": { v in
            let r = try superposeFlows(qStack: Double(v[0]), qWind: Double(v[1]), n: Double(v[2]), b: Double(v[3]))
            return r.replayFlat
        },
        "hdd_single_triangle": { v in
            let r = try hddSingleTriangle(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "hdd_double_triangle": { v in
            let r = try hddDoubleTriangle(tMin: Double(v[0]), tMax: Double(v[1]), tMinNext: Double(v[2]), base: Double(v[3]))
            return r.replayFlat
        },
        "cdd_single_triangle": { v in
            let r = try cddSingleTriangle(tMin: Double(v[0]), tMax: Double(v[1]), base: Double(v[2]))
            return r.replayFlat
        },
        "cdd_double_triangle": { v in
            let r = try cddDoubleTriangle(tMin: Double(v[0]), tMax: Double(v[1]), tMinNext: Double(v[2]), base: Double(v[3]))
            return r.replayFlat
        },
        "ach_from_decay": { v in
            let r = try achFromDecay(c0: Double(v[0]), c1: Double(v[1]), cOut: Double(v[2]), dt: Double(v[3]))
            return r.replayFlat
        },
        "ach_from_constant_injection": { v in
            let r = try achFromConstantInjection(rate: Double(v[0]), conc: Double(v[1]), cOut: Double(v[2]), volume: Double(v[3]))
            return r.replayFlat
        },
        "hdd_monthly_hitchin": { v in
            let r = try hddMonthlyHitchin(tMean: Double(v[0]), base: Double(v[1]), k: Double(v[2]), days: Double(v[3]))
            return r.replayFlat
        },
        "cdd_monthly_hitchin": { v in
            let r = try cddMonthlyHitchin(tMean: Double(v[0]), base: Double(v[1]), k: Double(v[2]), days: Double(v[3]))
            return r.replayFlat
        },
        "iso13790_5r1c_step_cn": { v in
            let r = try iso137905r1cStepCn(building: FiveROneC(Array(v[0..<6])), dt: Double(v[6]), mass: Double(v[7]), input: FiveROneCInput(Array(v[8..<13])))
            return r.replayFlat
        },
        "iso13790_5r1c_step_exact": { v in
            let r = try iso137905r1cStepExact(building: FiveROneC(Array(v[0..<6])), dt: Double(v[6]), mass: Double(v[7]), input: FiveROneCInput(Array(v[8..<13])))
            return r.replayFlat
        },
        "iso13790_5r1c_demand_cn": { v in
            let r = try iso137905r1cDemandCn(building: FiveROneC(Array(v[0..<6])), dt: Double(v[6]), mass: Double(v[7]), input: FiveROneCInput(Array(v[8..<13])), setAir: Double(v[13]))
            return r.replayFlat
        },
        "heating_energy_from_degree_days": { v in
            let r = try heatingEnergyFromDegreeDays(degreeDaysYear: Double(v[0]), ua: Double(v[1]), efficiency: Double(v[2]))
            return r.replayFlat
        },
        "iso13790_gain_split": { v in
            let r = try iso13790GainSplit(phiInt: Double(v[0]), phiSol: Double(v[1]), airFraction: Double(v[2]), aM: Double(v[3]), aT: Double(v[4]), hW: Double(v[5]), hSurface: Double(v[6]))
            return r.replayFlat
        },
        "rc_network_steady": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let a3 = v[at]; at += 1
            let a4 = take(n)
            let r = try rcNetworkSteady(capacitance: a0.map { Double($0) }, gOut: a1.map { Double($0) }, g: a2.map { Double($0) }, tOut: Double(a3), heat: a4.map { Double($0) })
            return r.replayFlat
        },
        "rc_network_time_constants": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let r = try rcNetworkTimeConstants(capacitance: a0.map { Double($0) }, gOut: a1.map { Double($0) }, g: a2.map { Double($0) })
            return r.replayFlat
        },
        "rc_network_step_exact": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let a3 = v[at]; at += 1
            let a4 = take(n)
            let a5 = v[at]; at += 1
            let a6 = take(n)
            let r = try rcNetworkStepExact(capacitance: a0.map { Double($0) }, gOut: a1.map { Double($0) }, g: a2.map { Double($0) }, dt: Double(a3), state: a4.map { Double($0) }, tOut: Double(a5), heat: a6.map { Double($0) })
            return r.replayFlat
        },
        "rc_network_step_cn": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let a3 = v[at]; at += 1
            let a4 = take(n)
            let a5 = v[at]; at += 1
            let a6 = take(n)
            let r = try rcNetworkStepCn(capacitance: a0.map { Double($0) }, gOut: a1.map { Double($0) }, g: a2.map { Double($0) }, dt: Double(a3), state: a4.map { Double($0) }, tOut: Double(a5), heat: a6.map { Double($0) })
            return r.replayFlat
        },
        "wind_speed_power_law": { v in
            let r = try windSpeedPowerLaw(speedRef: Double(v[0]), zRef: Double(v[1]), z: Double(v[2]), alpha: Double(v[3]))
            return r.replayFlat
        },
        "wind_speed_log_law": { v in
            let r = try windSpeedLogLaw(speedRef: Double(v[0]), zRef: Double(v[1]), z: Double(v[2]), z0: Double(v[3]))
            return r.replayFlat
        },
        "wind_speed_site": { v in
            let r = try windSpeedSite(speedMet: Double(v[0]), zMet: Double(v[1]), alphaMet: Double(v[2]), deltaMet: Double(v[3]), z: Double(v[4]), alpha: Double(v[5]), delta: Double(v[6]))
            return r.replayFlat
        },
        "wind_pressure_at_height": { v in
            let r = try windPressureAtHeight(rho: Double(v[0]), cp: Double(v[1]), speedRef: Double(v[2]), zRef: Double(v[3]), z: Double(v[4]), alpha: Double(v[5]))
            return r.replayFlat
        },
        "neutral_level": { v in
            let s = try shaped(v, lead: 4, widths: [3])
            let r = try neutralLevel(leaks: s.arrays[0].map { Double($0) }, rhoOut: Double(s.scalars[0]), g: Double(s.scalars[1]), tIn: Double(s.scalars[2]), tOut: Double(s.scalars[3]))
            return r.replayFlat
        },
        "degree_days_from_bins": { v in
            let s = try shaped(v, lead: 2, widths: [1, 1])
            let r = try degreeDaysFromBins(binTemps: s.arrays[0].map { Double($0) }, hours: s.arrays[1].map { Double($0) }, base: Double(s.scalars[0]), kind: Int32(s.scalars[1]))
            return r.replayFlat
        },
        "bin_energy": { v in
            let s = try shaped(v, lead: 3, widths: [1, 1])
            let r = try binEnergy(binTemps: s.arrays[0].map { Double($0) }, hours: s.arrays[1].map { Double($0) }, ua: Double(s.scalars[0]), balance: Double(s.scalars[1]), efficiency: Double(s.scalars[2]))
            return r.replayFlat
        },
        "rc1_simulate": { v in
            let s = try shaped(v, lead: 4, widths: [1, 1, 1])
            var out = s.arrays[2].map { Double($0) }
            try rc1Simulate(r: Double(s.scalars[0]), c: Double(s.scalars[1]), dt: Double(s.scalars[2]), t0: Double(s.scalars[3]), tOut: s.arrays[0].map { Double($0) }, q: s.arrays[1].map { Double($0) }, out: &out)
            return out.replayFlat
        },
        "rc1_heat_for_setpoints": { v in
            let s = try shaped(v, lead: 4, widths: [1, 1, 1])
            var out = s.arrays[2].map { Double($0) }
            try rc1HeatForSetpoints(r: Double(s.scalars[0]), c: Double(s.scalars[1]), dt: Double(s.scalars[2]), t0: Double(s.scalars[3]), tOut: s.arrays[0].map { Double($0) }, tSet: s.arrays[1].map { Double($0) }, out: &out)
            return out.replayFlat
        },
        "temperature_bins": { v in
            let s = try shaped(v, lead: 2, widths: [1, 1])
            var out = s.arrays[1].map { Double($0) }
            try temperatureBins(temps: s.arrays[0].map { Double($0) }, lowest: Double(s.scalars[0]), width: Double(s.scalars[1]), out: &out)
            return out.replayFlat
        },
        "stack_flows": { v in
            let s = try shaped(v, lead: 4, widths: [3, 1])
            var out = s.arrays[1].map { Double($0) }
            let r = try stackFlows(leaks: s.arrays[0].map { Double($0) }, rhoOut: Double(s.scalars[0]), g: Double(s.scalars[1]), tIn: Double(s.scalars[2]), tOut: Double(s.scalars[3]), out: &out)
            return r.replayFlat + out.replayFlat
        },
        "two_node_simulate": { v in
            let s = try shaped(v, lead: 8, widths: [1, 1, 1, 2])
            var out = s.arrays[3].map { Double($0) }
            try twoNodeSimulate(net: TwoNode(Array(s.scalars[0..<5])), dt: Double(s.scalars[5]), state: Array(s.scalars[6..<8]).map { Double($0) }, tOut: s.arrays[0].map { Double($0) }, qAir: s.arrays[1].map { Double($0) }, qMass: s.arrays[2].map { Double($0) }, out: &out)
            return out.replayFlat
        },
    ]
    static let f32: [String: ReplayFunction] = [
        "degree_day_regression": { v in
            let s = try shaped(v, lead: 2, widths: [1, 1])
            let r = try degreeDayRegression(tMean: s.arrays[0].map { Float($0) }, energy: s.arrays[1].map { Float($0) }, base: Float(s.scalars[0]), kind: Int32(s.scalars[1]))
            return r.intercept.replayFlat + r.slope.replayFlat + r.rSquared.replayFlat
        },
        "variable_base_fit": { v in
            let s = try shaped(v, lead: 4, widths: [1, 1])
            let r = try variableBaseFit(tMean: s.arrays[0].map { Float($0) }, energy: s.arrays[1].map { Float($0) }, kind: Int32(s.scalars[0]), baseLo: Float(s.scalars[1]), baseHi: Float(s.scalars[2]), steps: Int(s.scalars[3]))
            return r.baseOut.replayFlat + r.intercept.replayFlat + r.slope.replayFlat + r.rSquared.replayFlat
        },
        "ach_from_decay_series": { v in
            let s = try shaped(v, lead: 1, widths: [1, 1])
            let r = try achFromDecaySeries(times: s.arrays[0].map { Float($0) }, conc: s.arrays[1].map { Float($0) }, cOut: Float(s.scalars[0]))
            return r.replayFlat
        },
        "degree_days_hitchin_months": { v in
            let s = try shaped(v, lead: 3, widths: [2])
            let r = try degreeDaysHitchinMonths(months: s.arrays[0].map { Float($0) }, base: Float(s.scalars[0]), k: Float(s.scalars[1]), kind: Int32(s.scalars[2]))
            return r.replayFlat
        },
        "two_node_steady": { v in
            let r = try twoNodeSteady(net: TwoNodeF32(Array(v[0..<5])), tOut: Float(v[5]), qAir: Float(v[6]), qMass: Float(v[7]))
            return r.replayFlat
        },
        "two_node_time_constants": { v in
            let r = try twoNodeTimeConstants(net: TwoNodeF32(Array(v[0..<5])))
            return r.replayFlat
        },
        "two_node_step": { v in
            let r = try twoNodeStep(net: TwoNodeF32(Array(v[0..<5])), dt: Float(v[5]), state: Array(v[6..<8]).map { Float($0) }, tOut: Float(v[8]), qAir: Float(v[9]), qMass: Float(v[10]))
            return r.replayFlat
        },
        "power_law_fit": { v in
            let dp = Int(v[0]), q = Int(v[1])
            guard v.count == 2 + dp + q else { throw ReplayShape.bad }
            let r = try powerLawFit(dp: Array(v[2..<2 + dp]).map { Float($0) }, q: Array(v[(2 + dp)...]).map { Float($0) })
            return r.replayFlat
        },
        "hdd_hourly": { v in
            let r = try hddHourly(temps: Array(v[1...]).map { Float($0) }, base: Float(v[0]))
            return r.replayFlat
        },
        "cdd_hourly": { v in
            let r = try cddHourly(temps: Array(v[1...]).map { Float($0) }, base: Float(v[0]))
            return r.replayFlat
        },
        "degree_day_sum": { v in
            let r = try degreeDaySum(days: Array(v[3...]).map { Float($0) }, base: Float(v[0]), kind: Int32(v[1]), method: Int32(v[2]))
            return r.replayFlat
        },
        "hdd_mean": { v in
            let r = try hddMean(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "cdd_mean": { v in
            let r = try cddMean(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "hdd_met_office": { v in
            let r = try hddMetOffice(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "cdd_met_office": { v in
            let r = try cddMetOffice(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "hdd_single_sine": { v in
            let r = try hddSingleSine(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "cdd_single_sine": { v in
            let r = try cddSingleSine(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "hdd_double_sine": { v in
            let r = try hddDoubleSine(tMin: Float(v[0]), tMax: Float(v[1]), tMinNext: Float(v[2]), base: Float(v[3]))
            return r.replayFlat
        },
        "cdd_double_sine": { v in
            let r = try cddDoubleSine(tMin: Float(v[0]), tMax: Float(v[1]), tMinNext: Float(v[2]), base: Float(v[3]))
            return r.replayFlat
        },
        "cdd_single_sine_horizontal": { v in
            let r = try cddSingleSineHorizontal(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]), upper: Float(v[3]))
            return r.replayFlat
        },
        "cdd_single_sine_vertical": { v in
            let r = try cddSingleSineVertical(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]), upper: Float(v[3]))
            return r.replayFlat
        },
        "cdd_double_sine_horizontal": { v in
            let r = try cddDoubleSineHorizontal(tMin: Float(v[0]), tMax: Float(v[1]), tMinNext: Float(v[2]), base: Float(v[3]), upper: Float(v[4]))
            return r.replayFlat
        },
        "cdd_double_sine_vertical": { v in
            let r = try cddDoubleSineVertical(tMin: Float(v[0]), tMax: Float(v[1]), tMinNext: Float(v[2]), base: Float(v[3]), upper: Float(v[4]))
            return r.replayFlat
        },
        "hdd_monthly_erbs": { v in
            let r = try hddMonthlyErbs(tMean: Float(v[0]), sigma: Float(v[1]), base: Float(v[2]), days: Float(v[3]))
            return r.replayFlat
        },
        "cdd_monthly_erbs": { v in
            let r = try cddMonthlyErbs(tMean: Float(v[0]), sigma: Float(v[1]), base: Float(v[2]), days: Float(v[3]))
            return r.replayFlat
        },
        "balance_point": { v in
            let r = try balancePoint(tSet: Float(v[0]), gains: Float(v[1]), ua: Float(v[2]))
            return r.replayFlat
        },
        "degree_day_energy": { v in
            let r = try degreeDayEnergy(ua: Float(v[0]), degreeDays: Float(v[1]), efficiency: Float(v[2]))
            return r.replayFlat
        },
        "ua_from_energy": { v in
            let r = try uaFromEnergy(energy: Float(v[0]), degreeDays: Float(v[1]), efficiency: Float(v[2]))
            return r.replayFlat
        },
        "rc1_time_constant": { v in
            let r = try rc1TimeConstant(r: Float(v[0]), c: Float(v[1]))
            return r.replayFlat
        },
        "rc1_steady": { v in
            let r = try rc1Steady(r: Float(v[0]), tOut: Float(v[1]), q: Float(v[2]))
            return r.replayFlat
        },
        "rc1_step": { v in
            let r = try rc1Step(r: Float(v[0]), c: Float(v[1]), dt: Float(v[2]), t0: Float(v[3]), tOut: Float(v[4]), q: Float(v[5]))
            return r.replayFlat
        },
        "rc1_heat_for_setpoint": { v in
            let r = try rc1HeatForSetpoint(r: Float(v[0]), c: Float(v[1]), dt: Float(v[2]), t0: Float(v[3]), tOut: Float(v[4]), tSet: Float(v[5]))
            return r.replayFlat
        },
        "sherman_grimsrud_flow": { v in
            let r = try shermanGrimsrudFlow(ela: Float(v[0]), dt: Float(v[1]), wind: Float(v[2]), cStack: Float(v[3]), cWind: Float(v[4]))
            return r.replayFlat
        },
        "enhanced_flow": { v in
            let r = try enhancedFlow(c: Float(v[0]), n: Float(v[1]), dt: Float(v[2]), wind: Float(v[3]), cStack: Float(v[4]), cWind: Float(v[5]), shelter: Float(v[6]))
            return r.replayFlat
        },
        "air_changes_per_hour": { v in
            let r = try airChangesPerHour(flow: Float(v[0]), volume: Float(v[1]))
            return r.replayFlat
        },
        "stack_pressure": { v in
            let r = try stackPressure(rhoOut: Float(v[0]), g: Float(v[1]), height: Float(v[2]), tIn: Float(v[3]), tOut: Float(v[4]))
            return r.replayFlat
        },
        "wind_pressure": { v in
            let r = try windPressure(rho: Float(v[0]), cp: Float(v[1]), speed: Float(v[2]))
            return r.replayFlat
        },
        "power_law_flow": { v in
            let r = try powerLawFlow(c: Float(v[0]), n: Float(v[1]), dp: Float(v[2]))
            return r.replayFlat
        },
        "leakage_area": { v in
            let r = try leakageArea(c: Float(v[0]), n: Float(v[1]), dpRef: Float(v[2]), rho: Float(v[3]), cd: Float(v[4]))
            return r.replayFlat
        },
        "superpose_flows": { v in
            let r = try superposeFlows(qStack: Float(v[0]), qWind: Float(v[1]), n: Float(v[2]), b: Float(v[3]))
            return r.replayFlat
        },
        "hdd_single_triangle": { v in
            let r = try hddSingleTriangle(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "hdd_double_triangle": { v in
            let r = try hddDoubleTriangle(tMin: Float(v[0]), tMax: Float(v[1]), tMinNext: Float(v[2]), base: Float(v[3]))
            return r.replayFlat
        },
        "cdd_single_triangle": { v in
            let r = try cddSingleTriangle(tMin: Float(v[0]), tMax: Float(v[1]), base: Float(v[2]))
            return r.replayFlat
        },
        "cdd_double_triangle": { v in
            let r = try cddDoubleTriangle(tMin: Float(v[0]), tMax: Float(v[1]), tMinNext: Float(v[2]), base: Float(v[3]))
            return r.replayFlat
        },
        "ach_from_decay": { v in
            let r = try achFromDecay(c0: Float(v[0]), c1: Float(v[1]), cOut: Float(v[2]), dt: Float(v[3]))
            return r.replayFlat
        },
        "ach_from_constant_injection": { v in
            let r = try achFromConstantInjection(rate: Float(v[0]), conc: Float(v[1]), cOut: Float(v[2]), volume: Float(v[3]))
            return r.replayFlat
        },
        "hdd_monthly_hitchin": { v in
            let r = try hddMonthlyHitchin(tMean: Float(v[0]), base: Float(v[1]), k: Float(v[2]), days: Float(v[3]))
            return r.replayFlat
        },
        "cdd_monthly_hitchin": { v in
            let r = try cddMonthlyHitchin(tMean: Float(v[0]), base: Float(v[1]), k: Float(v[2]), days: Float(v[3]))
            return r.replayFlat
        },
        "iso13790_5r1c_step_cn": { v in
            let r = try iso137905r1cStepCn(building: FiveROneCF32(Array(v[0..<6])), dt: Float(v[6]), mass: Float(v[7]), input: FiveROneCInputF32(Array(v[8..<13])))
            return r.replayFlat
        },
        "iso13790_5r1c_step_exact": { v in
            let r = try iso137905r1cStepExact(building: FiveROneCF32(Array(v[0..<6])), dt: Float(v[6]), mass: Float(v[7]), input: FiveROneCInputF32(Array(v[8..<13])))
            return r.replayFlat
        },
        "iso13790_5r1c_demand_cn": { v in
            let r = try iso137905r1cDemandCn(building: FiveROneCF32(Array(v[0..<6])), dt: Float(v[6]), mass: Float(v[7]), input: FiveROneCInputF32(Array(v[8..<13])), setAir: Float(v[13]))
            return r.replayFlat
        },
        "heating_energy_from_degree_days": { v in
            let r = try heatingEnergyFromDegreeDays(degreeDaysYear: Float(v[0]), ua: Float(v[1]), efficiency: Float(v[2]))
            return r.replayFlat
        },
        "iso13790_gain_split": { v in
            let r = try iso13790GainSplit(phiInt: Float(v[0]), phiSol: Float(v[1]), airFraction: Float(v[2]), aM: Float(v[3]), aT: Float(v[4]), hW: Float(v[5]), hSurface: Float(v[6]))
            return r.replayFlat
        },
        "rc_network_steady": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let a3 = v[at]; at += 1
            let a4 = take(n)
            let r = try rcNetworkSteady(capacitance: a0.map { Float($0) }, gOut: a1.map { Float($0) }, g: a2.map { Float($0) }, tOut: Float(a3), heat: a4.map { Float($0) })
            return r.replayFlat
        },
        "rc_network_time_constants": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let r = try rcNetworkTimeConstants(capacitance: a0.map { Float($0) }, gOut: a1.map { Float($0) }, g: a2.map { Float($0) })
            return r.replayFlat
        },
        "rc_network_step_exact": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let a3 = v[at]; at += 1
            let a4 = take(n)
            let a5 = v[at]; at += 1
            let a6 = take(n)
            let r = try rcNetworkStepExact(capacitance: a0.map { Float($0) }, gOut: a1.map { Float($0) }, g: a2.map { Float($0) }, dt: Float(a3), state: a4.map { Float($0) }, tOut: Float(a5), heat: a6.map { Float($0) })
            return r.replayFlat
        },
        "rc_network_step_cn": { v in
            let n = Int(v[0]); var at = 1
            func take(_ w: Int) -> [Double] {
                defer { at += w }
                return Array(v[at..<at + w])
            }
            let a0 = take(n)
            let a1 = take(n)
            let a2 = take(n * n)
            let a3 = v[at]; at += 1
            let a4 = take(n)
            let a5 = v[at]; at += 1
            let a6 = take(n)
            let r = try rcNetworkStepCn(capacitance: a0.map { Float($0) }, gOut: a1.map { Float($0) }, g: a2.map { Float($0) }, dt: Float(a3), state: a4.map { Float($0) }, tOut: Float(a5), heat: a6.map { Float($0) })
            return r.replayFlat
        },
        "wind_speed_power_law": { v in
            let r = try windSpeedPowerLaw(speedRef: Float(v[0]), zRef: Float(v[1]), z: Float(v[2]), alpha: Float(v[3]))
            return r.replayFlat
        },
        "wind_speed_log_law": { v in
            let r = try windSpeedLogLaw(speedRef: Float(v[0]), zRef: Float(v[1]), z: Float(v[2]), z0: Float(v[3]))
            return r.replayFlat
        },
        "wind_speed_site": { v in
            let r = try windSpeedSite(speedMet: Float(v[0]), zMet: Float(v[1]), alphaMet: Float(v[2]), deltaMet: Float(v[3]), z: Float(v[4]), alpha: Float(v[5]), delta: Float(v[6]))
            return r.replayFlat
        },
        "wind_pressure_at_height": { v in
            let r = try windPressureAtHeight(rho: Float(v[0]), cp: Float(v[1]), speedRef: Float(v[2]), zRef: Float(v[3]), z: Float(v[4]), alpha: Float(v[5]))
            return r.replayFlat
        },
        "neutral_level": { v in
            let s = try shaped(v, lead: 4, widths: [3])
            let r = try neutralLevel(leaks: s.arrays[0].map { Float($0) }, rhoOut: Float(s.scalars[0]), g: Float(s.scalars[1]), tIn: Float(s.scalars[2]), tOut: Float(s.scalars[3]))
            return r.replayFlat
        },
        "degree_days_from_bins": { v in
            let s = try shaped(v, lead: 2, widths: [1, 1])
            let r = try degreeDaysFromBins(binTemps: s.arrays[0].map { Float($0) }, hours: s.arrays[1].map { Float($0) }, base: Float(s.scalars[0]), kind: Int32(s.scalars[1]))
            return r.replayFlat
        },
        "bin_energy": { v in
            let s = try shaped(v, lead: 3, widths: [1, 1])
            let r = try binEnergy(binTemps: s.arrays[0].map { Float($0) }, hours: s.arrays[1].map { Float($0) }, ua: Float(s.scalars[0]), balance: Float(s.scalars[1]), efficiency: Float(s.scalars[2]))
            return r.replayFlat
        },
        "rc1_simulate": { v in
            let s = try shaped(v, lead: 4, widths: [1, 1, 1])
            var out = s.arrays[2].map { Float($0) }
            try rc1Simulate(r: Float(s.scalars[0]), c: Float(s.scalars[1]), dt: Float(s.scalars[2]), t0: Float(s.scalars[3]), tOut: s.arrays[0].map { Float($0) }, q: s.arrays[1].map { Float($0) }, out: &out)
            return out.replayFlat
        },
        "rc1_heat_for_setpoints": { v in
            let s = try shaped(v, lead: 4, widths: [1, 1, 1])
            var out = s.arrays[2].map { Float($0) }
            try rc1HeatForSetpoints(r: Float(s.scalars[0]), c: Float(s.scalars[1]), dt: Float(s.scalars[2]), t0: Float(s.scalars[3]), tOut: s.arrays[0].map { Float($0) }, tSet: s.arrays[1].map { Float($0) }, out: &out)
            return out.replayFlat
        },
        "temperature_bins": { v in
            let s = try shaped(v, lead: 2, widths: [1, 1])
            var out = s.arrays[1].map { Float($0) }
            try temperatureBins(temps: s.arrays[0].map { Float($0) }, lowest: Float(s.scalars[0]), width: Float(s.scalars[1]), out: &out)
            return out.replayFlat
        },
        "stack_flows": { v in
            let s = try shaped(v, lead: 4, widths: [3, 1])
            var out = s.arrays[1].map { Float($0) }
            let r = try stackFlows(leaks: s.arrays[0].map { Float($0) }, rhoOut: Float(s.scalars[0]), g: Float(s.scalars[1]), tIn: Float(s.scalars[2]), tOut: Float(s.scalars[3]), out: &out)
            return r.replayFlat + out.replayFlat
        },
        "two_node_simulate": { v in
            let s = try shaped(v, lead: 8, widths: [1, 1, 1, 2])
            var out = s.arrays[3].map { Float($0) }
            try twoNodeSimulate(net: TwoNodeF32(Array(s.scalars[0..<5])), dt: Float(s.scalars[5]), state: Array(s.scalars[6..<8]).map { Float($0) }, tOut: s.arrays[0].map { Float($0) }, qAir: s.arrays[1].map { Float($0) }, qMass: s.arrays[2].map { Float($0) }, out: &out)
            return out.replayFlat
        },
    ]
    /// Functions of the headers that the replay stream cannot call.
    static let noReplayData: [String] = ["heating_energy_year"]
}

extension TwoNode: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension TwoNodeF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FitResult: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FitResultF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FiveROneC: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FiveROneCF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FiveROneCInput: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FiveROneCInputF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FiveROneCState: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension FiveROneCStateF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension HeatingYear: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension HeatingYearF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension HeatingDegreeDays: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
extension HeatingDegreeDaysF32: ReplayFlat {
    var replayFlat: [Double] { replayFlatten(self) }
}
