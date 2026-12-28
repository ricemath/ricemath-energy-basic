import RiceMathEnergyBasic

do {
    let dd = try hddMean(tMin: 2.0, tMax: 10.0, base: 15.5)
    print("hddMean = \(dd)")
    let u = try hddMean(
        tMin: Measured(2.0, stdDev: 0.5), tMax: Measured(10.0, stdDev: 0.5),
        base: Measured(15.5, stdDev: 0.0))
    print("uncertain: value \(u.value), std dev \(u.stdDev), note \(u.note)")
    _ = try hddMean(tMin: 10.0, tMax: 2.0, base: 15.5)
} catch let error as EnergyBasicError {
    print("error: \(error.kind), field \(error.field), code \(error.code)")
}
