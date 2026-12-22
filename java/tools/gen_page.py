"""Build the Java user page from local function descriptions and typed wrappers."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def generate():
    """Return the Java user page with the common page frame."""
    common = (ROOT / "docs/pages/functions.md").read_text()
    frame = (ROOT / "python/README.md").read_text()
    languages = next(
        line for line in frame.splitlines() if line.startswith("**Languages:**")
    )
    footer = frame[frame.rfind("\n---\n") :].strip()
    source = (
        ROOT / "java/src/main/java/com/ricemath/energybasic/EnergyBasic.java"
    ).read_text()
    methods = {}
    for result, name, params in re.findall(
        r"public static ([\w.]+) (\w+)\((.*?)\)", source
    ):
        if "float" not in params and "F32" not in params:
            methods[name] = (result, params)

    def camel(name):
        return re.sub(r"_([a-z0-9])", lambda m: m[1].upper(), name)

    parts = [
        """# ricemath-energy-basic for Java

LANGUAGES

This library counts degree days, estimates air leakage and steps building heat models.
Give it temperatures, air flows or heat flows. It checks the inputs and returns a result.
Java 22 or newer is required. No third-party Java package is needed.

## Install

Get the Java sources and the C shared library for your system from the
[Java directory](https://github.com/ricemath/ricemath-energy-basic/tree/main/java).
Use a 64-bit JVM. The C library and JVM must have the same architecture.
The file is `libricemath_energy_basic_capi.so` on Linux,
`libricemath_energy_basic_capi.dylib` on macOS, or `ricemath_energy_basic_capi.dll` on Windows.

To compile the sources and make a jar from a checkout:

```sh
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/energybasic/*.java
jar --create --file target/energy-basic.jar -C target/java com/ricemath/energybasic
```

Put the jar on your class path. Set `ricemath.energy-basic.lib` to the shared library file.
The loader uses that property first, then `RICEMATH_ENERGY_BASIC_LIB`, then a library resource
in the jar at `/native/<platform>-<arch>/<filename>` or `/native/<filename>`, then `java.library.path`.
Platform names are `linux`, `macos` and `windows`; the architecture is Java's `os.arch` value.
An explicit file that cannot load gives an error. It does not silently select another library.
The jar command above includes Java classes only; supply the shared library separately.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.energybasic.EnergyBasic;

public class Example {
    public static void main(String[] args) {
        System.out.println(EnergyBasic.balancePoint(20.0, 500.0, 250.0));
    }
}
```

Compile and run it (use `;` instead of `:` in the class path on Windows):

```sh
javac --release 22 -cp target/energy-basic.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.energy-basic.lib=/absolute/path/libricemath_energy_basic_capi.so -cp target/energy-basic.jar:. Example
```

Output:

```text
18.0
```

## Read an error

```java
try {
    EnergyBasic.hddMean(Double.NaN, 20.0, 18.0);
} catch (EnergyBasicException error) {
    System.out.println(error.kind());   // INVALID_INPUT
    System.out.println(error.field());  // t_min
    System.out.println(error.reason()); // must be finite
}
```

Import `com.ricemath.energybasic.EnergyBasicException` for this example.
The exception is unchecked. `kind()` is an enum: `INVALID_INPUT`, `NO_VALUE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `position()` is the C argument position,
starting at zero, or -1 if absent. `field()` and `reason()` give the core input name and explanation.
`set()` gives presence bits for `expected()` (1), `found()` (2), `index()` (4),
`expectedValue()` (8) and `foundValue()` (16). Counts are unsigned C values stored in Java `long`;
use `Long.toUnsignedString` to print them. `code()` is available for diagnostics.
A calculation returns a value or throws; it never returns a status number.
Java rejects arrays that cannot safely represent a C record with `IllegalArgumentException`.
Null Java references cause `NullPointerException`.

## Types and units

All methods are static on `EnergyBasic`. Names use lower camel case.
Use `double` and `double[]` for double precision; use the overload with `float`
and `float[]` for single precision. The single precision record names end in `F32`.
Records are nested in `EnergyBasic`. Their fields follow the C header order.
`TwoNode` has `cAir`, `cMass`, `gAirOut`, `gAirMass`, `gMassOut`.
`FitResult` has `c`, `n`, `rSquared`. `FiveROneC` has `hVe`, `hIs`, `hW`, `hMs`, `hEm`, `cM`.
`FiveROneCInput` has `tSup`, `tExt`, `phiAir`, `phiSurface`, `phiMass`.
`FiveROneCState` has `massEnd`, `massMean`, `surface`, `air`.
Regression and variable-base methods return records with the named scalar outputs.
Array results use caller-provided output arrays, which the method fills.
A partial result is copied back if the C method writes part of a buffer before an error.

Use one consistent set of units. For example use joules, kelvins and seconds for RC models.
A resistance is in K/W, a capacitance in J/K, a conductance in W/K and a heat flow in W.
Pressure is in Pa when density is kg/m³, height is m and speed is m/s.
Degree-day energy uses hours: W/K and kelvin days give Wh.
Absolute temperatures are required for stack pressure. Other temperature differences may use °C or K.
Coefficients for air leakage and wind are caller inputs, with matching units.

Flat arrays hold day pairs `[minimum, maximum]`, month pairs `[mean, days]`,
leak triples `[height, coefficient, exponent]` and two-node pairs `[air, mass]`.
Matrices use row-major order. Array lengths supply C lengths automatically.
Network size is inferred from `capacitance.length`; it must be 1 to 8.
All network vectors need at least that many elements; `g` needs the square of that count.
Output time constants are ordered as in the C header.
For `kind` use 0 for heating or 1 for cooling. For `method` use 0 for mean,
1 for Met Office or 2 for single sine. `steps` is a positive search count.
Each call uses its own confined arena. No argument or result points into native memory after return.
Calls are safe from several threads when their Java output arrays are distinct.
The header has no callback parameter, so no callback interface is required.
Every header function is available; there are no excluded functions.

The Rust batch helpers `air_changes_per_hour_batch`, `balance_point_batch`, `batch_kernel`,
`degree_day_energy_batch` and `ua_from_energy_batch` have no C exports. Use scalar methods in a Java loop.

Not in this language: air_changes_per_hour_batch, balance_point_batch, batch_kernel, degree_day_energy_batch, ua_from_energy_batch

## Functions
""".replace("LANGUAGES", languages)
    ]
    documented = set()
    for block in re.split(r"^### ", common, flags=re.MULTILINE)[1:]:
        head, _, body = block.partition("\n")
        name = camel(head.strip())
        if name in methods:
            ret, params = methods[name]
            # Copy public plain words and contracts without enclosing section headings.
            body = re.split(r"^## ", body, flags=re.MULTILINE)[0].strip()
            parts.append(f"### {name}\n\n`{name}({params})` → `{ret}`.\n\n{body}\n")
            documented.add(name)
    header = (ROOT / "capi/include/ricemath_energybasic.h").read_text()
    for name, (ret, params) in methods.items():
        if name in documented:
            continue
        c_name = re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)
        comment = re.search(
            r"/\* ([^*]*(?:\*(?!/)[^*]*)*)\*/\n[^\n]*rm_energybasic_"
            + re.escape(c_name)
            + r"\(",
            header,
        )
        desc = (
            comment[1].strip()
            if comment
            else "Returns the library version text."
            if name == "version"
            else "Returns the decoded error category or its C name."
        )
        parts.append(
            f"### {name}\n\n`{name}({params})` → `{ret}`.\n\n{desc}\n\nInputs use the units and flat array order described above. The result is in the same consistent units.\n"
        )
    parts += [
        "## Release notes\n\n0.1.0: Java 22 bindings for all C header functions, with double and single precision.\n",
        footer + "\n",
    ]
    return "\n".join(parts)


if __name__ == "__main__":
    (ROOT / "java/README.md").write_text(generate())
