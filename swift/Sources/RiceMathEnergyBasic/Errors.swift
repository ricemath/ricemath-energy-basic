import CRiceMathEnergyBasic

/// The kind of an error of the C library.
public enum EnergyBasicErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// An error of the library: the status code, its kind and the place of the fault.
public struct EnergyBasicError: Error, Sendable, CustomStringConvertible {
    /// The status code of the C call: kind + 256 * (position + 1).
    public let code: Int32
    /// The kind of the error.
    public let kind: EnergyBasicErrorKind
    /// The zero-based position of the C argument, or nil when no position applies.
    public let argumentPosition: Int?
    /// The name of the input at fault, or an empty text.
    public let field: String
    /// A short reason, or an empty text.
    public let reason: String

    public var description: String {
        let base = "\(kind)"
        let named = field.isEmpty ? "" : " (\(field))"
        return reason.isEmpty ? base + named : "\(base)\(named): \(reason)"
    }

    init(code: Int32, field: String = "", reason: String = "") {
        self.code = code
        self.kind = EnergyBasicErrorKind(rawValue: code & 255) ?? .unknownError
        let position = Int(code >> 8)
        self.argumentPosition = position > 0 ? position - 1 : nil
        self.field = field
        self.reason = reason
    }
}

private func text<T>(_ storage: T) -> String {
    withUnsafeBytes(of: storage) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func checkStatus(_ status: Int32, _ detail: rm_energybasic_error_detail) throws {
    if status == 0 { return }
    throw EnergyBasicError(code: status, field: text(detail.field), reason: text(detail.reason))
}

func requireCount<T>(_ array: [T], _ count: Int, _ name: String) throws {
    if array.count != count {
        throw EnergyBasicError(code: 1, field: name, reason: "length is not \(count)")
    }
}

func requireMultiple<T>(_ array: [T], _ factor: Int, _ name: String) throws {
    if array.count % factor != 0 {
        throw EnergyBasicError(code: 1, field: name, reason: "length is not a multiple of \(factor)")
    }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_energybasic_version())
}

/// The text of a note code of an uncertain result.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_energybasic_note_text(note))
}

/// The kind of a status code.
public func errorKind(_ code: Int32) -> Int32 {
    rm_energybasic_error_kind(code)
}

/// The name of the kind of a status code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_energybasic_error_kind_name(code))
}
