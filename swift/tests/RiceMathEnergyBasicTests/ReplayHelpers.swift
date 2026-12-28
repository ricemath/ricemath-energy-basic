import Foundation

/// A value that the replay can turn into a list of numbers.
protocol ReplayFlat {
    var replayFlat: [Double] { get }
}

extension Double: ReplayFlat { var replayFlat: [Double] { [self] } }
extension Float: ReplayFlat { var replayFlat: [Double] { [Double(self)] } }
extension Int32: ReplayFlat { var replayFlat: [Double] { [Double(self)] } }
extension Array: ReplayFlat where Element: BinaryFloatingPoint {
    var replayFlat: [Double] { map { Double($0) } }
}

/// Flatten the stored fields of a struct, in field order.
func replayFlatten(_ value: Any) -> [Double] {
    var out: [Double] = []
    for child in Mirror(reflecting: value).children {
        if let flat = child.value as? ReplayFlat { out += flat.replayFlat }
    }
    return out
}

enum ReplayShape: Error { case bad }

/// Split a stream into lead scalars and length-prefixed arrays (the width scales the count).
func shaped(_ v: [Double], lead: Int, widths: [Int]) throws -> (scalars: [Double], arrays: [[Double]]) {
    var at = lead
    var arrays: [[Double]] = []
    for width in widths {
        let size = Int(v[at]) * width
        at += 1
        arrays.append(Array(v[at..<at + size]))
        at += size
    }
    if at != v.count { throw ReplayShape.bad }
    return (Array(v[0..<lead]), arrays)
}

/// The root folder of the repository, found from this file.
func repositoryRoot() -> URL {
    URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()
}
