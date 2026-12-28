import Foundation
import RiceMathEnergyBasic
import XCTest

final class ReplayTests: XCTestCase {
    private func bits(_ values: [Double]) -> String {
        values.map {
            let digits = String($0.bitPattern, radix: 16)
            return String(repeating: "0", count: 16 - digits.count) + digits
        }.joined(separator: ",")
    }

    private func replay(_ line: String) throws -> String? {
        let row = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        XCTAssertEqual(row.count, 8, "row format")
        let table = row[1] == "f32" ? ReplayTable.f32 : ReplayTable.f64
        guard let call = table[row[2]] else { return "missing replay call \(row[1]) \(row[2])" }
        let values = row[4].isEmpty ? [] : row[4].split(separator: ",").map {
            Double(bitPattern: UInt64($0, radix: 16)!)
        }
        var code = "0"
        var result = "-"
        var field = "-"
        do {
            result = bits(try call(values))
        } catch let error as EnergyBasicError {
            code = String(error.code)
            field = error.field.isEmpty ? "-" : error.field
        }
        if code != row[5] || result != row[6] || field != row[7] {
            return "\(row[1]) \(row[2]) \(row[3]): expected \(row[5])/\(row[6])/\(row[7]); "
                + "got \(code)/\(result)/\(field)"
        }
        return nil
    }

    func testReplayOfTheNativeReferenceStream() throws {
        let path = try XCTUnwrap(
            ProcessInfo.processInfo.environment["RICEMATH_REPLAY_DATA"],
            "RICEMATH_REPLAY_DATA is not set")
        let text = try String(contentsOfFile: path, encoding: .utf8)
        let lines = text.split(separator: "\n").map(String.init)
        var rows = 0
        var seen = Set<String>()
        var failures: [String] = []
        for line in lines where line.hasPrefix("R\t") {
            if let difference = try replay(line) { failures.append(difference) }
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
            seen.insert(fields[1] + ":" + fields[2])
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0, "the stream has no row")
        XCTAssertEqual(lines.last, "END \(rows)", "END row count")
        XCTAssertTrue(failures.isEmpty, failures.prefix(5).joined(separator: "\n"))
        let names = Set(seen.map { String($0.split(separator: ":")[1]) })
        for name in ReplayTable.noReplayData where !names.contains(name) {
            print("no replay data for \(name): the reference stream has no row for it")
        }
        print("replay: \(rows) rows, \(seen.count) function and precision pairs, equal bits")
    }

    func testReplayRejectsAlteredExpectations() throws {
        let path = try XCTUnwrap(ProcessInfo.processInfo.environment["RICEMATH_REPLAY_DATA"])
        let handle = try XCTUnwrap(FileHandle(forReadingAtPath: path))
        let head = try XCTUnwrap(handle.read(upToCount: 1 << 16))
        let text = String(decoding: head, as: UTF8.self)
        let first = try XCTUnwrap(text.split(separator: "\n").first { $0.hasPrefix("R\t") })
        var row = first.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        row[5] = String((Int(row[5]) ?? 0) + 256)
        XCTAssertNotNil(try replay(row.joined(separator: "\t")))
    }
}
