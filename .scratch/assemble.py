"""Assemble go/README.md from the page parts."""
import re
import sys
from pathlib import Path

sys.path.insert(0, "tools")
import check_pages as cp

B = cp.BASE
fn = Path("docs/pages/functions.md").read_text(encoding="utf-8")
plain = re.search(r"^## In plain words\n\n(.*?)\n\n## ", fn, re.DOTALL | re.MULTILINE)
desc = plain.group(1).strip()
sections = Path(".scratch/sections_filled.md").read_text()
linked = set(re.findall(r"^### `(\w+)`", sections, re.MULTILINE))


def link(name: str) -> str:
    """Return a markdown link for a name that has a section."""
    return f"[`{name}`](#{name.lower()})" if name in linked else f"`{name}`"


old = Path("go/README.md").read_text()
rows = re.findall(r"^\| (.*?) \| (.*?) \|$", old, re.MULTILINE)[2:]
table = ["| Name | Use |", "|---|---|"]
for names, use in rows:
    cells = [n.strip() for n in names.split(", ")]
    out = []
    for c in cells:
        m = re.fullmatch(r"`(\w+)`", c)
        out.append(link(m.group(1)) if m else c)
    table.append("| " + ", ".join(out) + " | " + use + " |")
table = "\n".join(table)

page = f"""# energybasic, for Go

[![Go \
Reference](https://pkg.go.dev/badge/ricemath.com/energy-basic.svg)](https://pkg.go.dev/ricemath.com/energy-basic)

{cp.LANGUAGES}

{desc}

The Go package `energybasic` is a pure Go port of the Rust crate `ricemath-energy-basic`. It \
calculates balance point, degree days, regression fits, infiltration, pressure, leakage flows \
and RC models.

## Install

The Go package is not released yet. `go get` does not work yet. Build it from a checkout.

- Go version: 1.24 or later.
- Platforms: all platforms that Go 1.24 supports. The package is pure Go. It needs no cgo, no C \
compiler and no other module. It uses only the Go standard library.

```sh
git clone https://github.com/ricemath/ricemath-energy-basic
cd ricemath-energy-basic/go
go build ./...
go test ./...
```

To use the package, put your program in a new folder inside `go/`, for example \
`go/demo/main.go`. Then run `go run ./demo` from `go/`.

The import line is `import energybasic "ricemath.com/energy-basic"`.

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	energybasic "ricemath.com/energy-basic"
)

func main() {{
	balance, err := energybasic.BalancePoint(18.0, -100.0, 50.0)
	if err != nil {{
		panic(err)
	}}
	fmt.Printf("balance_point %.10g\\n", balance)
}}
```

```text
balance_point 20
```

This program shows an error. The lowest temperature is not a finite number, so the call fails:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	energybasic "ricemath.com/energy-basic"
)

func main() {{
	_, err := energybasic.HddMean(math.NaN(), -2.0, 0.0)
	fmt.Printf("invalid input: %t\\n", errors.Is(err, energybasic.ErrInvalidInput))
	var invalid *energybasic.InvalidInputError
	if errors.As(err, &invalid) {{
		fmt.Printf("field=%s reason=%s\\n", invalid.Name, invalid.Reason)
	}}
	fmt.Printf("%v\\n", err)
}}
```

```text
invalid input: true
field=t_min reason=must be finite
invalid input t_min: must be finite
```

## Functions

Each name in the first column links to its section when it has one. The other functions work in \
the same way and have a comment in the code that gives their inputs.

{table}

Each section below shows how to call one function. The examples use `float64`. The units are \
your choice, but they must agree. The library does not convert units.

{sections}
## Errors

A calculation returns a value and an `error`. A function that fills a buffer returns only an \
`error`. The library checks the inputs in argument order. A successful call returns a nil `error`.

- `ErrInvalidInput` marks an invalid input. Correct the input.
- `ErrNoValue` marks valid inputs with no finite result, for example when the result is too \
large to hold.

Use `errors.Is(err, energybasic.ErrInvalidInput)` or `errors.Is(err, energybasic.ErrNoValue)` to \
find the kind of an error. Use `errors.As` with `*energybasic.InvalidInputError` to read its \
`Name` (the argument name, for example `t_min`) and `Reason`. Use `errors.As` with \
`*energybasic.NoValueError` to read its `Reason`. The error text is `invalid input {{name}}: \
{{reason}}` or `no value: {{reason}}`.

## Number types

- `Float` is the type set `~float32 | ~float64`. Every calculation is generic over it. Go infers \
the type from the arguments. You can also choose it, for example `energybasic.HddMean[float32]`.
- All arguments of one call must have the same type, and the result has that type.
- `float32` results are close to the `float64` results, but they carry less precision.
- A slice or an output buffer belongs to the caller. The library does not keep it.
- `DegreeDayKind` has the values `DegreeDayKindHeating` and `DegreeDayKindCooling`. \
`DailyMethod` has the values `DailyMethodMean`, `DailyMethodMetOffice` and `DailyMethodSingleSine`.
- `TwoNode[T]` has the fields `CAir`, `CMass`, `GAirOut`, `GAirMass` and `GMassOut`. \
`PowerLawFit[T]` has the fields `C`, `N` and `RSquared`.

## Accuracy

The tests compare each Go result with a reference value. A program with 70-digit arithmetic made \
the reference values, for 2286 cases in double precision and the same cases in single precision. \
Each case has an error limit, a small multiple of the machine epsilon (at least 16 times \
epsilon, scaled to the size of the inputs). Every Go result stays within its limit. The tests do \
not record one largest error.

Go results can differ from Rust results in the last bits. Go and Rust results are not \
bit-identical. These limits measure numerical error. They do not measure agreement with measured \
building performance.

## Release notes

Newest first. The Go package has no release of its own yet. Its version will be the version of \
the Rust crate. A release will be a git tag of the form `go/vX.Y.Z`. Version v0 makes no \
stability promise. The full list is in [CHANGELOG.md]({B}CHANGELOG.md).

- Unreleased: the Go package is in this repository only. `go get` does not work yet. Build it \
from a checkout, as the Install section shows.
- Library 0.1.1 (2026-12-08): better text for users in the documentation of each function.
- Library 0.1.0 (2026-12-07): the first release of the calculations. They cover degree days \
(mean, Met Office, sine, hourly and monthly), balance point and degree-day energy, air \
infiltration, power-law pressure and flow, the blower-door fit, and one-node and two-node \
thermal models. All functions work for `float32` and `float64`. The library holds no table from \
a handbook or a standard: you give each coefficient yourself.

## Help

Ask a question or report a problem on the issues page: \
https://github.com/ricemath/ricemath-energy-basic/issues

## Technical notes

- The Go results take the same arithmetic steps as the Rust code. Go's `math` functions do not \
use the same algorithms as the Rust `libm`. Go computes the `float32` transcendental operations \
in `float64` and converts the result back. A product that feeds a sum is written `T(x*y) + z`: \
the explicit conversion stops a processor from fusing the product and the sum, so the operation \
order stays the same in both precisions.
- Each calculation function of the Rust crate has a Go function. The Go function keeps the Rust \
argument order. `InvalidInputError.Name` keeps the Rust argument spelling, such as `t_min`. \
`NewPowerLawFit` has a different name to avoid a clash with the result type.
- A test checks each example block of this page: it runs the program and compares the output \
with the block after it.
- More about the binding and its checks: {B}docs/go.md

{cp.FOOTER}
"""
Path("go/README.md").write_text(page)
