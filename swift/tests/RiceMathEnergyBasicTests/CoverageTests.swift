import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    private func headerNames() throws -> [String] {
        let include = repositoryRoot().appendingPathComponent("capi/include")
        var names: [String] = []
        for header in ["ricemath_energybasic.h", "ricemath_energybasic_uncertain.h"] {
            let text = try String(contentsOf: include.appendingPathComponent(header), encoding: .utf8)
            for line in text.split(separator: "\n")
            where line.hasPrefix("int32_t rm_energybasic_")
                || line.hasPrefix("const char *rm_energybasic_") {
                let start = line.range(of: "rm_energybasic_")!.lowerBound
                let rest = line[start...]
                names.append(String(rest[..<rest.firstIndex(of: "(")!]))
            }
        }
        return names
    }

    private func wrapperText() throws -> String {
        let folder = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathEnergyBasic")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.map {
            try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8)
        }.joined(separator: "\n")
    }

    private func reasons() throws -> [String: String] {
        let url = repositoryRoot().appendingPathComponent("swift/not-in-this-package.tsv")
        let text = try String(contentsOf: url, encoding: .utf8)
        var found: [String: String] = [:]
        for line in text.split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(parts.count, 2, "a line of the tsv needs a function and a reason")
            if parts.count == 2 { found[String(parts[0])] = String(parts[1]) }
        }
        return found
    }

    func testEveryFunctionOfTheHeadersHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the headers have no function")
        let source = try wrapperText()
        let skipped = try reasons()
        var missing: [String] = []
        for name in names where !source.contains("\(name)(") && skipped[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        for name in skipped.keys {
            XCTAssertTrue(names.contains(name), "the tsv names \(name), which is not in the headers")
        }
    }
}
