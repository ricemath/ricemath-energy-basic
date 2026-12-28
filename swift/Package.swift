// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathEnergyBasic",
    products: [
        .library(name: "RiceMathEnergyBasic", targets: ["RiceMathEnergyBasic"]),
        .executable(name: "RiceMathEnergyBasicExample", targets: ["RiceMathEnergyBasicExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathEnergyBasic", path: "Sources/CRiceMathEnergyBasic"),
        .target(name: "RiceMathEnergyBasic", dependencies: ["CRiceMathEnergyBasic"]),
        .executableTarget(
            name: "RiceMathEnergyBasicExample", dependencies: ["RiceMathEnergyBasic"]),
        .testTarget(
            name: "RiceMathEnergyBasicTests", dependencies: ["RiceMathEnergyBasic"],
            path: "tests/RiceMathEnergyBasicTests"),
    ],
    swiftLanguageModes: [.v6]
)
