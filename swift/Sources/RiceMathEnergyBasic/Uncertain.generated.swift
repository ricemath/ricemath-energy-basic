// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathEnergyBasic

/// Calls `rm_energybasic_hdd_mean_propagate`: values, standard deviations, notes and optional gradient.
public func hddMeanPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_mean_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_mean_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddMeanPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_mean_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_mean_u`.
public func hddMean(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_mean_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_mean_f32_u`.
public func hddMean(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_mean_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_mean_propagate`: values, standard deviations, notes and optional gradient.
public func cddMeanPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_mean_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_mean_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddMeanPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_mean_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_mean_u`.
public func cddMean(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_mean_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_mean_f32_u`.
public func cddMean(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_mean_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_met_office_propagate`: values, standard deviations, notes and optional gradient.
public func hddMetOfficePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_met_office_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_met_office_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddMetOfficePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_met_office_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_met_office_u`.
public func hddMetOffice(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_met_office_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_met_office_f32_u`.
public func hddMetOffice(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_met_office_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_met_office_propagate`: values, standard deviations, notes and optional gradient.
public func cddMetOfficePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_met_office_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_met_office_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddMetOfficePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_met_office_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_met_office_u`.
public func cddMetOffice(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_met_office_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_met_office_f32_u`.
public func cddMetOffice(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_met_office_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_single_sine_propagate`: values, standard deviations, notes and optional gradient.
public func hddSingleSinePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_single_sine_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_single_sine_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddSingleSinePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_single_sine_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_single_sine_u`.
public func hddSingleSine(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_single_sine_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_single_sine_f32_u`.
public func hddSingleSine(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_single_sine_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_single_sine_propagate`: values, standard deviations, notes and optional gradient.
public func cddSingleSinePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_sine_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_sine_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddSingleSinePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_sine_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_sine_u`.
public func cddSingleSine(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_single_sine_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_single_sine_f32_u`.
public func cddSingleSine(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_single_sine_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_double_sine_propagate`: values, standard deviations, notes and optional gradient.
public func hddDoubleSinePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_double_sine_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_double_sine_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddDoubleSinePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_double_sine_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_double_sine_u`.
public func hddDoubleSine(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_double_sine_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_double_sine_f32_u`.
public func hddDoubleSine(tMin: MeasuredF32, tMax: MeasuredF32, tMinNext: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_double_sine_f32_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_double_sine_propagate`: values, standard deviations, notes and optional gradient.
public func cddDoubleSinePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_sine_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_sine_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddDoubleSinePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_sine_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_sine_u`.
public func cddDoubleSine(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_double_sine_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_double_sine_f32_u`.
public func cddDoubleSine(tMin: MeasuredF32, tMax: MeasuredF32, tMinNext: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_double_sine_f32_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_single_sine_horizontal_propagate`: values, standard deviations, notes and optional gradient.
public func cddSingleSineHorizontalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_sine_horizontal_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_sine_horizontal_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddSingleSineHorizontalPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_sine_horizontal_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_sine_horizontal_u`.
public func cddSingleSineHorizontal(tMin: Measured, tMax: Measured, base: Measured, upper: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_single_sine_horizontal_u(tMin.c, tMax.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_single_sine_horizontal_f32_u`.
public func cddSingleSineHorizontal(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32, upper: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_single_sine_horizontal_f32_u(tMin.c, tMax.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_single_sine_vertical_propagate`: values, standard deviations, notes and optional gradient.
public func cddSingleSineVerticalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_sine_vertical_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_sine_vertical_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddSingleSineVerticalPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_sine_vertical_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_sine_vertical_u`.
public func cddSingleSineVertical(tMin: Measured, tMax: Measured, base: Measured, upper: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_single_sine_vertical_u(tMin.c, tMax.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_single_sine_vertical_f32_u`.
public func cddSingleSineVertical(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32, upper: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_single_sine_vertical_f32_u(tMin.c, tMax.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_double_sine_horizontal_propagate`: values, standard deviations, notes and optional gradient.
public func cddDoubleSineHorizontalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_sine_horizontal_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_sine_horizontal_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddDoubleSineHorizontalPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_sine_horizontal_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_sine_horizontal_u`.
public func cddDoubleSineHorizontal(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured, upper: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_double_sine_horizontal_u(tMin.c, tMax.c, tMinNext.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_double_sine_horizontal_f32_u`.
public func cddDoubleSineHorizontal(tMin: MeasuredF32, tMax: MeasuredF32, tMinNext: MeasuredF32, base: MeasuredF32, upper: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_double_sine_horizontal_f32_u(tMin.c, tMax.c, tMinNext.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_double_sine_vertical_propagate`: values, standard deviations, notes and optional gradient.
public func cddDoubleSineVerticalPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_sine_vertical_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_sine_vertical_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddDoubleSineVerticalPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_sine_vertical_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_sine_vertical_u`.
public func cddDoubleSineVertical(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured, upper: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_double_sine_vertical_u(tMin.c, tMax.c, tMinNext.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_double_sine_vertical_f32_u`.
public func cddDoubleSineVertical(tMin: MeasuredF32, tMax: MeasuredF32, tMinNext: MeasuredF32, base: MeasuredF32, upper: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_double_sine_vertical_f32_u(tMin.c, tMax.c, tMinNext.c, base.c, upper.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_monthly_erbs_propagate`: values, standard deviations, notes and optional gradient.
public func hddMonthlyErbsPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_monthly_erbs_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_monthly_erbs_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddMonthlyErbsPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_monthly_erbs_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_monthly_erbs_u`.
public func hddMonthlyErbs(tMean: Measured, sigma: Measured, base: Measured, days: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_monthly_erbs_u(tMean.c, sigma.c, base.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_monthly_erbs_f32_u`.
public func hddMonthlyErbs(tMean: MeasuredF32, sigma: MeasuredF32, base: MeasuredF32, days: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_monthly_erbs_f32_u(tMean.c, sigma.c, base.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_monthly_erbs_propagate`: values, standard deviations, notes and optional gradient.
public func cddMonthlyErbsPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_monthly_erbs_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_monthly_erbs_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddMonthlyErbsPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_monthly_erbs_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_monthly_erbs_u`.
public func cddMonthlyErbs(tMean: Measured, sigma: Measured, base: Measured, days: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_monthly_erbs_u(tMean.c, sigma.c, base.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_monthly_erbs_f32_u`.
public func cddMonthlyErbs(tMean: MeasuredF32, sigma: MeasuredF32, base: MeasuredF32, days: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_monthly_erbs_f32_u(tMean.c, sigma.c, base.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_balance_point_propagate`: values, standard deviations, notes and optional gradient.
public func balancePointPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_balance_point_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_balance_point_propagate_f32`: values, standard deviations, notes and optional gradient.
public func balancePointPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_balance_point_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_balance_point_u`.
public func balancePoint(tSet: Measured, gains: Measured, ua: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_balance_point_u(tSet.c, gains.c, ua.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_balance_point_f32_u`.
public func balancePoint(tSet: MeasuredF32, gains: MeasuredF32, ua: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_balance_point_f32_u(tSet.c, gains.c, ua.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_degree_day_energy_propagate`: values, standard deviations, notes and optional gradient.
public func degreeDayEnergyPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_degree_day_energy_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_degree_day_energy_propagate_f32`: values, standard deviations, notes and optional gradient.
public func degreeDayEnergyPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_degree_day_energy_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_degree_day_energy_u`.
public func degreeDayEnergy(ua: Measured, degreeDays: Measured, efficiency: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_degree_day_energy_u(ua.c, degreeDays.c, efficiency.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_degree_day_energy_f32_u`.
public func degreeDayEnergy(ua: MeasuredF32, degreeDays: MeasuredF32, efficiency: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_degree_day_energy_f32_u(ua.c, degreeDays.c, efficiency.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_ua_from_energy_propagate`: values, standard deviations, notes and optional gradient.
public func uaFromEnergyPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_ua_from_energy_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_ua_from_energy_propagate_f32`: values, standard deviations, notes and optional gradient.
public func uaFromEnergyPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_ua_from_energy_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_ua_from_energy_u`.
public func uaFromEnergy(energy: Measured, degreeDays: Measured, efficiency: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_ua_from_energy_u(energy.c, degreeDays.c, efficiency.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_ua_from_energy_f32_u`.
public func uaFromEnergy(energy: MeasuredF32, degreeDays: MeasuredF32, efficiency: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_ua_from_energy_f32_u(energy.c, degreeDays.c, efficiency.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_rc1_time_constant_propagate`: values, standard deviations, notes and optional gradient.
public func rc1TimeConstantPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_time_constant_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_time_constant_propagate_f32`: values, standard deviations, notes and optional gradient.
public func rc1TimeConstantPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_time_constant_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_time_constant_u`.
public func rc1TimeConstant(r: Measured, c: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_rc1_time_constant_u(r.c, c.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_rc1_time_constant_f32_u`.
public func rc1TimeConstant(r: MeasuredF32, c: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_rc1_time_constant_f32_u(r.c, c.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_rc1_steady_propagate`: values, standard deviations, notes and optional gradient.
public func rc1SteadyPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_steady_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_steady_propagate_f32`: values, standard deviations, notes and optional gradient.
public func rc1SteadyPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_steady_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_steady_u`.
public func rc1Steady(r: Measured, tOut: Measured, q: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_rc1_steady_u(r.c, tOut.c, q.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_rc1_steady_f32_u`.
public func rc1Steady(r: MeasuredF32, tOut: MeasuredF32, q: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_rc1_steady_f32_u(r.c, tOut.c, q.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_rc1_step_propagate`: values, standard deviations, notes and optional gradient.
public func rc1StepPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_step_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_step_propagate_f32`: values, standard deviations, notes and optional gradient.
public func rc1StepPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_step_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_step_u`.
public func rc1Step(r: Measured, c: Measured, dt: Measured, t0: Measured, tOut: Measured, q: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_rc1_step_u(r.c, c.c, dt.c, t0.c, tOut.c, q.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_rc1_step_f32_u`.
public func rc1Step(r: MeasuredF32, c: MeasuredF32, dt: MeasuredF32, t0: MeasuredF32, tOut: MeasuredF32, q: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_rc1_step_f32_u(r.c, c.c, dt.c, t0.c, tOut.c, q.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_rc1_heat_for_setpoint_propagate`: values, standard deviations, notes and optional gradient.
public func rc1HeatForSetpointPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_heat_for_setpoint_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_heat_for_setpoint_propagate_f32`: values, standard deviations, notes and optional gradient.
public func rc1HeatForSetpointPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_rc1_heat_for_setpoint_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_rc1_heat_for_setpoint_u`.
public func rc1HeatForSetpoint(r: Measured, c: Measured, dt: Measured, t0: Measured, tOut: Measured, tSet: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_rc1_heat_for_setpoint_u(r.c, c.c, dt.c, t0.c, tOut.c, tSet.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_rc1_heat_for_setpoint_f32_u`.
public func rc1HeatForSetpoint(r: MeasuredF32, c: MeasuredF32, dt: MeasuredF32, t0: MeasuredF32, tOut: MeasuredF32, tSet: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_rc1_heat_for_setpoint_f32_u(r.c, c.c, dt.c, t0.c, tOut.c, tSet.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_sherman_grimsrud_flow_propagate`: values, standard deviations, notes and optional gradient.
public func shermanGrimsrudFlowPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_sherman_grimsrud_flow_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_sherman_grimsrud_flow_propagate_f32`: values, standard deviations, notes and optional gradient.
public func shermanGrimsrudFlowPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_sherman_grimsrud_flow_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_sherman_grimsrud_flow_u`.
public func shermanGrimsrudFlow(ela: Measured, dt: Measured, wind: Measured, cStack: Measured, cWind: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_sherman_grimsrud_flow_u(ela.c, dt.c, wind.c, cStack.c, cWind.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_sherman_grimsrud_flow_f32_u`.
public func shermanGrimsrudFlow(ela: MeasuredF32, dt: MeasuredF32, wind: MeasuredF32, cStack: MeasuredF32, cWind: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_sherman_grimsrud_flow_f32_u(ela.c, dt.c, wind.c, cStack.c, cWind.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_enhanced_flow_propagate`: values, standard deviations, notes and optional gradient.
public func enhancedFlowPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_enhanced_flow_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_enhanced_flow_propagate_f32`: values, standard deviations, notes and optional gradient.
public func enhancedFlowPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_enhanced_flow_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_enhanced_flow_u`.
public func enhancedFlow(c: Measured, n: Measured, dt: Measured, wind: Measured, cStack: Measured, cWind: Measured, shelter: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_enhanced_flow_u(c.c, n.c, dt.c, wind.c, cStack.c, cWind.c, shelter.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_enhanced_flow_f32_u`.
public func enhancedFlow(c: MeasuredF32, n: MeasuredF32, dt: MeasuredF32, wind: MeasuredF32, cStack: MeasuredF32, cWind: MeasuredF32, shelter: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_enhanced_flow_f32_u(c.c, n.c, dt.c, wind.c, cStack.c, cWind.c, shelter.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_air_changes_per_hour_propagate`: values, standard deviations, notes and optional gradient.
public func airChangesPerHourPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_air_changes_per_hour_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_air_changes_per_hour_propagate_f32`: values, standard deviations, notes and optional gradient.
public func airChangesPerHourPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_air_changes_per_hour_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_air_changes_per_hour_u`.
public func airChangesPerHour(flow: Measured, volume: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_air_changes_per_hour_u(flow.c, volume.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_air_changes_per_hour_f32_u`.
public func airChangesPerHour(flow: MeasuredF32, volume: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_air_changes_per_hour_f32_u(flow.c, volume.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_stack_pressure_propagate`: values, standard deviations, notes and optional gradient.
public func stackPressurePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_stack_pressure_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_stack_pressure_propagate_f32`: values, standard deviations, notes and optional gradient.
public func stackPressurePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_stack_pressure_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_stack_pressure_u`.
public func stackPressure(rhoOut: Measured, g: Measured, height: Measured, tIn: Measured, tOut: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_stack_pressure_u(rhoOut.c, g.c, height.c, tIn.c, tOut.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_stack_pressure_f32_u`.
public func stackPressure(rhoOut: MeasuredF32, g: MeasuredF32, height: MeasuredF32, tIn: MeasuredF32, tOut: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_stack_pressure_f32_u(rhoOut.c, g.c, height.c, tIn.c, tOut.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_wind_pressure_propagate`: values, standard deviations, notes and optional gradient.
public func windPressurePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_pressure_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_pressure_propagate_f32`: values, standard deviations, notes and optional gradient.
public func windPressurePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_pressure_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_pressure_u`.
public func windPressure(rho: Measured, cp: Measured, speed: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_wind_pressure_u(rho.c, cp.c, speed.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_wind_pressure_f32_u`.
public func windPressure(rho: MeasuredF32, cp: MeasuredF32, speed: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_wind_pressure_f32_u(rho.c, cp.c, speed.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_power_law_flow_propagate`: values, standard deviations, notes and optional gradient.
public func powerLawFlowPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_power_law_flow_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_power_law_flow_propagate_f32`: values, standard deviations, notes and optional gradient.
public func powerLawFlowPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_power_law_flow_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_power_law_flow_u`.
public func powerLawFlow(c: Measured, n: Measured, dp: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_power_law_flow_u(c.c, n.c, dp.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_power_law_flow_f32_u`.
public func powerLawFlow(c: MeasuredF32, n: MeasuredF32, dp: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_power_law_flow_f32_u(c.c, n.c, dp.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_leakage_area_propagate`: values, standard deviations, notes and optional gradient.
public func leakageAreaPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_leakage_area_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_leakage_area_propagate_f32`: values, standard deviations, notes and optional gradient.
public func leakageAreaPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_leakage_area_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_leakage_area_u`.
public func leakageArea(c: Measured, n: Measured, dpRef: Measured, rho: Measured, cd: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_leakage_area_u(c.c, n.c, dpRef.c, rho.c, cd.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_leakage_area_f32_u`.
public func leakageArea(c: MeasuredF32, n: MeasuredF32, dpRef: MeasuredF32, rho: MeasuredF32, cd: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_leakage_area_f32_u(c.c, n.c, dpRef.c, rho.c, cd.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_superpose_flows_propagate`: values, standard deviations, notes and optional gradient.
public func superposeFlowsPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_superpose_flows_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_superpose_flows_propagate_f32`: values, standard deviations, notes and optional gradient.
public func superposeFlowsPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_superpose_flows_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_superpose_flows_u`.
public func superposeFlows(qStack: Measured, qWind: Measured, n: Measured, b: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_superpose_flows_u(qStack.c, qWind.c, n.c, b.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_superpose_flows_f32_u`.
public func superposeFlows(qStack: MeasuredF32, qWind: MeasuredF32, n: MeasuredF32, b: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_superpose_flows_f32_u(qStack.c, qWind.c, n.c, b.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_single_triangle_propagate`: values, standard deviations, notes and optional gradient.
public func hddSingleTrianglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_single_triangle_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_single_triangle_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddSingleTrianglePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_single_triangle_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_single_triangle_u`.
public func hddSingleTriangle(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_single_triangle_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_single_triangle_f32_u`.
public func hddSingleTriangle(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_single_triangle_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_double_triangle_propagate`: values, standard deviations, notes and optional gradient.
public func hddDoubleTrianglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_double_triangle_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_double_triangle_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddDoubleTrianglePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_double_triangle_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_double_triangle_u`.
public func hddDoubleTriangle(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_double_triangle_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_double_triangle_f32_u`.
public func hddDoubleTriangle(tMin: MeasuredF32, tMax: MeasuredF32, tMinNext: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_double_triangle_f32_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_single_triangle_propagate`: values, standard deviations, notes and optional gradient.
public func cddSingleTrianglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_triangle_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_triangle_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddSingleTrianglePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_single_triangle_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_single_triangle_u`.
public func cddSingleTriangle(tMin: Measured, tMax: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_single_triangle_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_single_triangle_f32_u`.
public func cddSingleTriangle(tMin: MeasuredF32, tMax: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_single_triangle_f32_u(tMin.c, tMax.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_double_triangle_propagate`: values, standard deviations, notes and optional gradient.
public func cddDoubleTrianglePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_triangle_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_triangle_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddDoubleTrianglePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_double_triangle_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_double_triangle_u`.
public func cddDoubleTriangle(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_double_triangle_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_double_triangle_f32_u`.
public func cddDoubleTriangle(tMin: MeasuredF32, tMax: MeasuredF32, tMinNext: MeasuredF32, base: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_double_triangle_f32_u(tMin.c, tMax.c, tMinNext.c, base.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_ach_from_decay_propagate`: values, standard deviations, notes and optional gradient.
public func achFromDecayPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_ach_from_decay_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_ach_from_decay_propagate_f32`: values, standard deviations, notes and optional gradient.
public func achFromDecayPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_ach_from_decay_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_ach_from_decay_u`.
public func achFromDecay(c0: Measured, c1: Measured, cOut: Measured, dt: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_ach_from_decay_u(c0.c, c1.c, cOut.c, dt.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_ach_from_decay_f32_u`.
public func achFromDecay(c0: MeasuredF32, c1: MeasuredF32, cOut: MeasuredF32, dt: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_ach_from_decay_f32_u(c0.c, c1.c, cOut.c, dt.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_ach_from_constant_injection_propagate`: values, standard deviations, notes and optional gradient.
public func achFromConstantInjectionPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_ach_from_constant_injection_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_ach_from_constant_injection_propagate_f32`: values, standard deviations, notes and optional gradient.
public func achFromConstantInjectionPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_ach_from_constant_injection_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_ach_from_constant_injection_u`.
public func achFromConstantInjection(rate: Measured, conc: Measured, cOut: Measured, volume: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_ach_from_constant_injection_u(rate.c, conc.c, cOut.c, volume.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_ach_from_constant_injection_f32_u`.
public func achFromConstantInjection(rate: MeasuredF32, conc: MeasuredF32, cOut: MeasuredF32, volume: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_ach_from_constant_injection_f32_u(rate.c, conc.c, cOut.c, volume.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_hdd_monthly_hitchin_propagate`: values, standard deviations, notes and optional gradient.
public func hddMonthlyHitchinPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_monthly_hitchin_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_monthly_hitchin_propagate_f32`: values, standard deviations, notes and optional gradient.
public func hddMonthlyHitchinPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_hdd_monthly_hitchin_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_hdd_monthly_hitchin_u`.
public func hddMonthlyHitchin(tMean: Measured, base: Measured, k: Measured, days: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_hdd_monthly_hitchin_u(tMean.c, base.c, k.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_hdd_monthly_hitchin_f32_u`.
public func hddMonthlyHitchin(tMean: MeasuredF32, base: MeasuredF32, k: MeasuredF32, days: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_hdd_monthly_hitchin_f32_u(tMean.c, base.c, k.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_cdd_monthly_hitchin_propagate`: values, standard deviations, notes and optional gradient.
public func cddMonthlyHitchinPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_monthly_hitchin_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_monthly_hitchin_propagate_f32`: values, standard deviations, notes and optional gradient.
public func cddMonthlyHitchinPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_cdd_monthly_hitchin_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_cdd_monthly_hitchin_u`.
public func cddMonthlyHitchin(tMean: Measured, base: Measured, k: Measured, days: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_cdd_monthly_hitchin_u(tMean.c, base.c, k.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_cdd_monthly_hitchin_f32_u`.
public func cddMonthlyHitchin(tMean: MeasuredF32, base: MeasuredF32, k: MeasuredF32, days: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_cdd_monthly_hitchin_f32_u(tMean.c, base.c, k.c, days.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_wind_speed_power_law_propagate`: values, standard deviations, notes and optional gradient.
public func windSpeedPowerLawPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_speed_power_law_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_speed_power_law_propagate_f32`: values, standard deviations, notes and optional gradient.
public func windSpeedPowerLawPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_speed_power_law_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_speed_power_law_u`.
public func windSpeedPowerLaw(speedRef: Measured, zRef: Measured, z: Measured, alpha: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_wind_speed_power_law_u(speedRef.c, zRef.c, z.c, alpha.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_wind_speed_power_law_f32_u`.
public func windSpeedPowerLaw(speedRef: MeasuredF32, zRef: MeasuredF32, z: MeasuredF32, alpha: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_wind_speed_power_law_f32_u(speedRef.c, zRef.c, z.c, alpha.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_wind_speed_log_law_propagate`: values, standard deviations, notes and optional gradient.
public func windSpeedLogLawPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_speed_log_law_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_speed_log_law_propagate_f32`: values, standard deviations, notes and optional gradient.
public func windSpeedLogLawPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_speed_log_law_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_speed_log_law_u`.
public func windSpeedLogLaw(speedRef: Measured, zRef: Measured, z: Measured, z0: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_wind_speed_log_law_u(speedRef.c, zRef.c, z.c, z0.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_wind_speed_log_law_f32_u`.
public func windSpeedLogLaw(speedRef: MeasuredF32, zRef: MeasuredF32, z: MeasuredF32, z0: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_wind_speed_log_law_f32_u(speedRef.c, zRef.c, z.c, z0.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_wind_speed_site_propagate`: values, standard deviations, notes and optional gradient.
public func windSpeedSitePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_speed_site_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_speed_site_propagate_f32`: values, standard deviations, notes and optional gradient.
public func windSpeedSitePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_speed_site_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_speed_site_u`.
public func windSpeedSite(speedMet: Measured, zMet: Measured, alphaMet: Measured, deltaMet: Measured, z: Measured, alpha: Measured, delta: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_wind_speed_site_u(speedMet.c, zMet.c, alphaMet.c, deltaMet.c, z.c, alpha.c, delta.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_wind_speed_site_f32_u`.
public func windSpeedSite(speedMet: MeasuredF32, zMet: MeasuredF32, alphaMet: MeasuredF32, deltaMet: MeasuredF32, z: MeasuredF32, alpha: MeasuredF32, delta: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_wind_speed_site_f32_u(speedMet.c, zMet.c, alphaMet.c, deltaMet.c, z.c, alpha.c, delta.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_wind_pressure_at_height_propagate`: values, standard deviations, notes and optional gradient.
public func windPressureAtHeightPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_pressure_at_height_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_pressure_at_height_propagate_f32`: values, standard deviations, notes and optional gradient.
public func windPressureAtHeightPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 1, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_wind_pressure_at_height_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_wind_pressure_at_height_u`.
public func windPressureAtHeight(rho: Measured, cp: Measured, speedRef: Measured, zRef: Measured, z: Measured, alpha: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_wind_pressure_at_height_u(rho.c, cp.c, speedRef.c, zRef.c, z.c, alpha.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_wind_pressure_at_height_f32_u`.
public func windPressureAtHeight(rho: MeasuredF32, cp: MeasuredF32, speedRef: MeasuredF32, zRef: MeasuredF32, z: MeasuredF32, alpha: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_wind_pressure_at_height_f32_u(rho.c, cp.c, speedRef.c, zRef.c, z.c, alpha.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

/// Calls `rm_energybasic_iso13790_gain_split_propagate`: values, standard deviations, notes and optional gradient.
public func iso13790GainSplitPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil,
        outputs: Int = 3, gradient: Bool = false) throws -> Propagated<Double> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Double](repeating: 0, count: outputs)
    var outStdDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Double](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_iso13790_gain_split_propagate(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Double>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_iso13790_gain_split_propagate_f32`: values, standard deviations, notes and optional gradient.
public func iso13790GainSplitPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil,
        outputs: Int = 3, gradient: Bool = false) throws -> Propagated<Float> {
    try requireCount(stdDev, value.count, "std_dev")
    var detail = rm_energybasic_error_detail()
    var out = [Float](repeating: 0, count: outputs)
    var outStdDev = [Float](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var grad = [Float](repeating: 0, count: gradient ? outputs * value.count : 0)
    let status = grad.withUnsafeMutableBufferPointer { g in
        rm_energybasic_iso13790_gain_split_propagate_f32(value, stdDev, corr, &out, &outStdDev, &outNote,
            gradient ? g.baseAddress : nil, &detail)
    }
    try checkStatus(status, detail)
    return Propagated<Float>(values: out, stdDevs: outStdDev, notes: outNote,
        gradient: gradient ? grad : nil)
}

/// Calls `rm_energybasic_iso13790_gain_split_u`.
public func iso13790GainSplit(phiInt: Measured, phiSol: Measured, airFraction: Measured, aM: Measured, aT: Measured, hW: Measured, hSurface: Measured) throws -> MeasuredOut {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out()
    let status = rm_energybasic_iso13790_gain_split_u(phiInt.c, phiSol.c, airFraction.c, aM.c, aT.c, hW.c, hSurface.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOut(out)
}

/// Calls `rm_energybasic_iso13790_gain_split_f32_u`.
public func iso13790GainSplit(phiInt: MeasuredF32, phiSol: MeasuredF32, airFraction: MeasuredF32, aM: MeasuredF32, aT: MeasuredF32, hW: MeasuredF32, hSurface: MeasuredF32) throws -> MeasuredOutF32 {
    var detail = rm_energybasic_error_detail()
    var out = rm_measured_out_f32()
    let status = rm_energybasic_iso13790_gain_split_f32_u(phiInt.c, phiSol.c, airFraction.c, aM.c, aT.c, hW.c, hSurface.c, &out, &detail)
    try checkStatus(status, detail)
    return MeasuredOutF32(out)
}

