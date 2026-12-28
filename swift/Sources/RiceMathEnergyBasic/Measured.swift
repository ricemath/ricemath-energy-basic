import CRiceMathEnergyBasic

/// A value with its standard deviation (double).
public struct Measured: Sendable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    var asC: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A value with its standard deviation (float).
public struct MeasuredF32: Sendable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    var asC: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and a note code (double).
public struct MeasuredOut: Sendable {
    public var value: Double
    public var stdDev: Double
    /// Zero, or a note: kind + 256 * (input position + 1). Read it with `noteText`.
    public var note: Int32
    init(_ raw: rm_measured_out) {
        value = raw.value
        stdDev = raw.std_dev
        note = raw.note
    }
}

/// A result with its standard deviation and a note code (float).
public struct MeasuredOutF32: Sendable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    init(_ raw: rm_measured_out_f32) {
        value = raw.value
        stdDev = raw.std_dev
        note = raw.note
    }
}

/// The result of a propagation call: values, standard deviations, notes and gradient.
public struct Propagated<T: Sendable>: Sendable {
    public var values: [T]
    public var stdDevs: [T]
    public var notes: [Int32]
    /// Row-major partial derivatives (output, then input), or nil when not asked for.
    public var gradient: [T]?
}
