# ricemath-energy-basic for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)


This package calls the ricemath-energy-basic C library from Swift 6 on Linux. It counts heating and cooling degree days, finds balance points and heating energy, and solves simple room heat models (one node, two nodes, five resistances and one capacitance, and RC networks). It also gives air flow, wind and stack pressure, and air change functions.

Each function has a `Double` form and a `Float` form. Each function that has an uncertain form also takes `Measured` inputs (a value and its standard deviation) and returns a standard deviation and a note. A call that fails throws an `EnergyBasicError`. The parts for iPhone and Mac are not in this release.

The package is not on a Swift package index. Build it from the source of this project.

## Install

1. Install Swift 6 for Linux and Rust with `cargo`.
2. Build the C library from the root folder of the project:

```sh
cargo build --release -p ricemath-energy-basic-capi
```

This makes `target/release/libricemath_energy_basic_capi.so`.

3. Use a path dependency on the `swift/` folder in the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "../ricemath-energy-basic/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathEnergyBasic", package: "swift"),
    ]),
]
```

4. Tell the linker where the C library is, and build:

```sh
swift build -Xlinker -L -Xlinker /path/to/target/release -Xlinker -rpath -Xlinker /path/to/target/release
```

## Complete example

```swift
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
```

The program prints:

```text
@@OUT@@```

## Read an error

Each function that can fail has `throws`. The error is an `EnergyBasicError`. Its `kind` is one of `invalidInput`, `noValue`, `nullPointer`, `panic` and `unknownError`. Its `field` is the name of the input at fault (for example `t_max`), `argumentPosition` is the zero-based position of that input, `reason` is a short text, and `code` is the status code of the C library.

```swift
do {
    _ = try hddMean(tMin: 10.0, tMax: 2.0, base: 15.5)
} catch let error as EnergyBasicError {
    print(error.kind, error.field)
}
```

A function that takes an array with a fixed length (for example the two values of `state`) throws `invalidInput` when the length is wrong.

## Read a result with a standard deviation

A call with `Measured` inputs gives a `MeasuredOut`: `value`, `stdDev` (the standard deviation, in the unit of the value) and `note`. A `note` of 0 means nothing to report. Otherwise the kind is `note & 255`: 1 means a value is valid but an input is near a limit, and 2 means that value and standard deviation are not a number. The input position is `(note >> 8) - 1`. Call `noteText(note)` for the text.

A call with `Propagate` in its name takes arrays of values and standard deviations (and an optional correlation matrix in row-major order). It gives a `Propagated` value with `values`, `stdDevs`, `notes` and, when you ask for it with `gradient: true`, the partial derivatives.

## Function table

Each line is one function. The `Float` form and the uncertain forms have the same name and share the line. A `Measured` form takes `Measured` for each real input. A `Propagate` form has `Propagate` after the name.

<!-- BEGIN functions (generated by tools/gen_swift.py) -->
<!-- END functions (generated by tools/gen_swift.py) -->


## Release notes

Version 0.1.2 is the first version of this package. It is built from source.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
