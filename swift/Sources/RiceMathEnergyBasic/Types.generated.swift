// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathEnergyBasic

public struct TwoNode: Sendable {
    public var cAir: Double
    public var cMass: Double
    public var gAirOut: Double
    public var gAirMass: Double
    public var gMassOut: Double
    public init(cAir: Double, cMass: Double, gAirOut: Double, gAirMass: Double, gMassOut: Double) {
        self.cAir = cAir
        self.cMass = cMass
        self.gAirOut = gAirOut
        self.gAirMass = gAirMass
        self.gMassOut = gMassOut
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(cAir: Double(a[0]), cMass: Double(a[1]), gAirOut: Double(a[2]), gAirMass: Double(a[3]), gMassOut: Double(a[4]))
    }
    var asC: rm_energybasic_two_node {
        rm_energybasic_two_node(c_air: cAir, c_mass: cMass, g_air_out: gAirOut, g_air_mass: gAirMass, g_mass_out: gMassOut)
    }
    init(_ raw: rm_energybasic_two_node) {
        cAir = raw.c_air
        cMass = raw.c_mass
        gAirOut = raw.g_air_out
        gAirMass = raw.g_air_mass
        gMassOut = raw.g_mass_out
    }
}

public struct TwoNodeF32: Sendable {
    public var cAir: Float
    public var cMass: Float
    public var gAirOut: Float
    public var gAirMass: Float
    public var gMassOut: Float
    public init(cAir: Float, cMass: Float, gAirOut: Float, gAirMass: Float, gMassOut: Float) {
        self.cAir = cAir
        self.cMass = cMass
        self.gAirOut = gAirOut
        self.gAirMass = gAirMass
        self.gMassOut = gMassOut
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(cAir: Float(a[0]), cMass: Float(a[1]), gAirOut: Float(a[2]), gAirMass: Float(a[3]), gMassOut: Float(a[4]))
    }
    var asC: rm_energybasic_two_node_f32 {
        rm_energybasic_two_node_f32(c_air: cAir, c_mass: cMass, g_air_out: gAirOut, g_air_mass: gAirMass, g_mass_out: gMassOut)
    }
    init(_ raw: rm_energybasic_two_node_f32) {
        cAir = raw.c_air
        cMass = raw.c_mass
        gAirOut = raw.g_air_out
        gAirMass = raw.g_air_mass
        gMassOut = raw.g_mass_out
    }
}

public struct FitResult: Sendable {
    public var c: Double
    public var n: Double
    public var rSquared: Double
    public init(c: Double, n: Double, rSquared: Double) {
        self.c = c
        self.n = n
        self.rSquared = rSquared
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(c: Double(a[0]), n: Double(a[1]), rSquared: Double(a[2]))
    }
    var asC: rm_energybasic_fit_result {
        rm_energybasic_fit_result(c: c, n: n, r_squared: rSquared)
    }
    init(_ raw: rm_energybasic_fit_result) {
        c = raw.c
        n = raw.n
        rSquared = raw.r_squared
    }
}

public struct FitResultF32: Sendable {
    public var c: Float
    public var n: Float
    public var rSquared: Float
    public init(c: Float, n: Float, rSquared: Float) {
        self.c = c
        self.n = n
        self.rSquared = rSquared
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(c: Float(a[0]), n: Float(a[1]), rSquared: Float(a[2]))
    }
    var asC: rm_energybasic_fit_result_f32 {
        rm_energybasic_fit_result_f32(c: c, n: n, r_squared: rSquared)
    }
    init(_ raw: rm_energybasic_fit_result_f32) {
        c = raw.c
        n = raw.n
        rSquared = raw.r_squared
    }
}

public struct FiveROneC: Sendable {
    public var hVe: Double
    public var hIs: Double
    public var hW: Double
    public var hMs: Double
    public var hEm: Double
    public var cM: Double
    public init(hVe: Double, hIs: Double, hW: Double, hMs: Double, hEm: Double, cM: Double) {
        self.hVe = hVe
        self.hIs = hIs
        self.hW = hW
        self.hMs = hMs
        self.hEm = hEm
        self.cM = cM
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(hVe: Double(a[0]), hIs: Double(a[1]), hW: Double(a[2]), hMs: Double(a[3]), hEm: Double(a[4]), cM: Double(a[5]))
    }
    var asC: rm_energybasic_five_r_one_c {
        rm_energybasic_five_r_one_c(h_ve: hVe, h_is: hIs, h_w: hW, h_ms: hMs, h_em: hEm, c_m: cM)
    }
    init(_ raw: rm_energybasic_five_r_one_c) {
        hVe = raw.h_ve
        hIs = raw.h_is
        hW = raw.h_w
        hMs = raw.h_ms
        hEm = raw.h_em
        cM = raw.c_m
    }
}

public struct FiveROneCF32: Sendable {
    public var hVe: Float
    public var hIs: Float
    public var hW: Float
    public var hMs: Float
    public var hEm: Float
    public var cM: Float
    public init(hVe: Float, hIs: Float, hW: Float, hMs: Float, hEm: Float, cM: Float) {
        self.hVe = hVe
        self.hIs = hIs
        self.hW = hW
        self.hMs = hMs
        self.hEm = hEm
        self.cM = cM
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(hVe: Float(a[0]), hIs: Float(a[1]), hW: Float(a[2]), hMs: Float(a[3]), hEm: Float(a[4]), cM: Float(a[5]))
    }
    var asC: rm_energybasic_five_r_one_c_f32 {
        rm_energybasic_five_r_one_c_f32(h_ve: hVe, h_is: hIs, h_w: hW, h_ms: hMs, h_em: hEm, c_m: cM)
    }
    init(_ raw: rm_energybasic_five_r_one_c_f32) {
        hVe = raw.h_ve
        hIs = raw.h_is
        hW = raw.h_w
        hMs = raw.h_ms
        hEm = raw.h_em
        cM = raw.c_m
    }
}

public struct FiveROneCInput: Sendable {
    public var tSup: Double
    public var tExt: Double
    public var phiAir: Double
    public var phiSurface: Double
    public var phiMass: Double
    public init(tSup: Double, tExt: Double, phiAir: Double, phiSurface: Double, phiMass: Double) {
        self.tSup = tSup
        self.tExt = tExt
        self.phiAir = phiAir
        self.phiSurface = phiSurface
        self.phiMass = phiMass
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(tSup: Double(a[0]), tExt: Double(a[1]), phiAir: Double(a[2]), phiSurface: Double(a[3]), phiMass: Double(a[4]))
    }
    var asC: rm_energybasic_five_r_one_c_input {
        rm_energybasic_five_r_one_c_input(t_sup: tSup, t_ext: tExt, phi_air: phiAir, phi_surface: phiSurface, phi_mass: phiMass)
    }
    init(_ raw: rm_energybasic_five_r_one_c_input) {
        tSup = raw.t_sup
        tExt = raw.t_ext
        phiAir = raw.phi_air
        phiSurface = raw.phi_surface
        phiMass = raw.phi_mass
    }
}

public struct FiveROneCInputF32: Sendable {
    public var tSup: Float
    public var tExt: Float
    public var phiAir: Float
    public var phiSurface: Float
    public var phiMass: Float
    public init(tSup: Float, tExt: Float, phiAir: Float, phiSurface: Float, phiMass: Float) {
        self.tSup = tSup
        self.tExt = tExt
        self.phiAir = phiAir
        self.phiSurface = phiSurface
        self.phiMass = phiMass
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(tSup: Float(a[0]), tExt: Float(a[1]), phiAir: Float(a[2]), phiSurface: Float(a[3]), phiMass: Float(a[4]))
    }
    var asC: rm_energybasic_five_r_one_c_input_f32 {
        rm_energybasic_five_r_one_c_input_f32(t_sup: tSup, t_ext: tExt, phi_air: phiAir, phi_surface: phiSurface, phi_mass: phiMass)
    }
    init(_ raw: rm_energybasic_five_r_one_c_input_f32) {
        tSup = raw.t_sup
        tExt = raw.t_ext
        phiAir = raw.phi_air
        phiSurface = raw.phi_surface
        phiMass = raw.phi_mass
    }
}

public struct FiveROneCState: Sendable {
    public var massEnd: Double
    public var massMean: Double
    public var surface: Double
    public var air: Double
    public init(massEnd: Double, massMean: Double, surface: Double, air: Double) {
        self.massEnd = massEnd
        self.massMean = massMean
        self.surface = surface
        self.air = air
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(massEnd: Double(a[0]), massMean: Double(a[1]), surface: Double(a[2]), air: Double(a[3]))
    }
    var asC: rm_energybasic_five_r_one_c_state {
        rm_energybasic_five_r_one_c_state(mass_end: massEnd, mass_mean: massMean, surface: surface, air: air)
    }
    init(_ raw: rm_energybasic_five_r_one_c_state) {
        massEnd = raw.mass_end
        massMean = raw.mass_mean
        surface = raw.surface
        air = raw.air
    }
}

public struct FiveROneCStateF32: Sendable {
    public var massEnd: Float
    public var massMean: Float
    public var surface: Float
    public var air: Float
    public init(massEnd: Float, massMean: Float, surface: Float, air: Float) {
        self.massEnd = massEnd
        self.massMean = massMean
        self.surface = surface
        self.air = air
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(massEnd: Float(a[0]), massMean: Float(a[1]), surface: Float(a[2]), air: Float(a[3]))
    }
    var asC: rm_energybasic_five_r_one_c_state_f32 {
        rm_energybasic_five_r_one_c_state_f32(mass_end: massEnd, mass_mean: massMean, surface: surface, air: air)
    }
    init(_ raw: rm_energybasic_five_r_one_c_state_f32) {
        massEnd = raw.mass_end
        massMean = raw.mass_mean
        surface = raw.surface
        air = raw.air
    }
}

public struct HeatingYear: Sendable {
    public var baseTemperature: Double
    public var degreeDays: [Double]
    public var degreeDaysYear: Double
    public var energyKwhMonths: [Double]
    public var energyKwhYear: Double
    public var heatKwhYear: Double
    public var meanPowerW: Double
    public init(baseTemperature: Double, degreeDays: [Double], degreeDaysYear: Double, energyKwhMonths: [Double], energyKwhYear: Double, heatKwhYear: Double, meanPowerW: Double) {
        self.baseTemperature = baseTemperature
        self.degreeDays = degreeDays
        self.degreeDaysYear = degreeDaysYear
        self.energyKwhMonths = energyKwhMonths
        self.energyKwhYear = energyKwhYear
        self.heatKwhYear = heatKwhYear
        self.meanPowerW = meanPowerW
    }
    init(_ raw: rm_energybasic_heating_year) {
        baseTemperature = raw.base_temperature
        degreeDays = withUnsafeBytes(of: raw.degree_days) {
            Array($0.bindMemory(to: Double.self))
        }
        degreeDaysYear = raw.degree_days_year
        energyKwhMonths = withUnsafeBytes(of: raw.energy_kwh_months) {
            Array($0.bindMemory(to: Double.self))
        }
        energyKwhYear = raw.energy_kwh_year
        heatKwhYear = raw.heat_kwh_year
        meanPowerW = raw.mean_power_w
    }
}

public struct HeatingYearF32: Sendable {
    public var baseTemperature: Float
    public var degreeDays: [Float]
    public var degreeDaysYear: Float
    public var energyKwhMonths: [Float]
    public var energyKwhYear: Float
    public var heatKwhYear: Float
    public var meanPowerW: Float
    public init(baseTemperature: Float, degreeDays: [Float], degreeDaysYear: Float, energyKwhMonths: [Float], energyKwhYear: Float, heatKwhYear: Float, meanPowerW: Float) {
        self.baseTemperature = baseTemperature
        self.degreeDays = degreeDays
        self.degreeDaysYear = degreeDaysYear
        self.energyKwhMonths = energyKwhMonths
        self.energyKwhYear = energyKwhYear
        self.heatKwhYear = heatKwhYear
        self.meanPowerW = meanPowerW
    }
    init(_ raw: rm_energybasic_heating_year_f32) {
        baseTemperature = raw.base_temperature
        degreeDays = withUnsafeBytes(of: raw.degree_days) {
            Array($0.bindMemory(to: Float.self))
        }
        degreeDaysYear = raw.degree_days_year
        energyKwhMonths = withUnsafeBytes(of: raw.energy_kwh_months) {
            Array($0.bindMemory(to: Float.self))
        }
        energyKwhYear = raw.energy_kwh_year
        heatKwhYear = raw.heat_kwh_year
        meanPowerW = raw.mean_power_w
    }
}

public struct HeatingDegreeDays: Sendable {
    public var heatKwh: Double
    public var energyKwh: Double
    public init(heatKwh: Double, energyKwh: Double) {
        self.heatKwh = heatKwh
        self.energyKwh = energyKwh
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(heatKwh: Double(a[0]), energyKwh: Double(a[1]))
    }
    var asC: rm_energybasic_heating_degree_days {
        rm_energybasic_heating_degree_days(heat_kwh: heatKwh, energy_kwh: energyKwh)
    }
    init(_ raw: rm_energybasic_heating_degree_days) {
        heatKwh = raw.heat_kwh
        energyKwh = raw.energy_kwh
    }
}

public struct HeatingDegreeDaysF32: Sendable {
    public var heatKwh: Float
    public var energyKwh: Float
    public init(heatKwh: Float, energyKwh: Float) {
        self.heatKwh = heatKwh
        self.energyKwh = energyKwh
    }
    /// Make the value from numbers in field order.
    public init(_ a: [Double]) {
        self.init(heatKwh: Float(a[0]), energyKwh: Float(a[1]))
    }
    var asC: rm_energybasic_heating_degree_days_f32 {
        rm_energybasic_heating_degree_days_f32(heat_kwh: heatKwh, energy_kwh: energyKwh)
    }
    init(_ raw: rm_energybasic_heating_degree_days_f32) {
        heatKwh = raw.heat_kwh
        energyKwh = raw.energy_kwh
    }
}

