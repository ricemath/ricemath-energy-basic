import Dispatch
import Foundation
import RiceMathEnergyBasic
import XCTest

final class BehaviourTests: XCTestCase {
    func testScalarCallInDoubleAndFloat() throws {
        XCTAssertEqual(try hddMean(tMin: 2.0, tMax: 10.0, base: 15.5), 9.5, accuracy: 1e-12)
        XCTAssertEqual(try hddMean(tMin: Float(2), tMax: Float(10), base: Float(15.5)), 9.5, accuracy: 1e-5)
    }

    func testErrorKindFieldAndPosition() {
        XCTAssertThrowsError(try hddMean(tMin: 10.0, tMax: 2.0, base: 15.5)) { error in
            let failure = error as? EnergyBasicError
            XCTAssertEqual(failure?.kind, .invalidInput)
            XCTAssertEqual(failure?.field, "t_max")
            XCTAssertEqual(failure?.argumentPosition, 1)
        }
    }

    func testNonFiniteInputIsAnError() {
        XCTAssertThrowsError(try hddMean(tMin: .nan, tMax: 2.0, base: 15.5))
    }

    func testArrayLengthIsChecked() {
        XCTAssertThrowsError(
            try twoNodeStep(
                net: TwoNode(cAir: 1, cMass: 1, gAirOut: 1, gAirMass: 1, gMassOut: 1),
                dt: 1, state: [1.0], tOut: 0, qAir: 0, qMass: 0))
    }

    func testUncertainResultHasStandardDeviationAndNote() throws {
        let result = try hddMean(
            tMin: Measured(2.0, stdDev: 0.5), tMax: Measured(10.0, stdDev: 0.5),
            base: Measured(15.5, stdDev: 0.0))
        XCTAssertEqual(result.value, 9.5, accuracy: 1e-12)
        XCTAssertGreaterThan(result.stdDev, 0)
        XCTAssertEqual(result.note, 0)
        XCTAssertFalse(libraryVersion().isEmpty)
    }

    func testFourThreadsGiveEqualResults() throws {
        let expected = try hddMean(tMin: 2.0, tMax: 10.0, base: 15.5)
        let lock = NSLock()
        nonisolated(unsafe) var results: [Double] = []
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            var local: [Double] = []
            for _ in 0..<1000 { local.append((try? hddMean(tMin: 2.0, tMax: 10.0, base: 15.5)) ?? -1) }
            lock.lock()
            results += local
            lock.unlock()
        }
        XCTAssertEqual(results.count, 4000)
        XCTAssertTrue(results.allSatisfy { $0 == expected })
    }
}
