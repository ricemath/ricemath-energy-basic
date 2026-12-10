# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

Get the latest version:

```sh
go get ricemath.com/energy-basic@latest
```

Get a fixed version:

```sh
go get ricemath.com/energy-basic@v0.1.1
```

Import the package:

```go
import "ricemath.com/energy-basic"
```

## Check

```go
package main

import (
	"fmt"

	energybasic "ricemath.com/energy-basic"
)

func main() {
	balance, _ := energybasic.BalancePoint(18.0, -100.0, 50.0)
	fmt.Println(balance)
}
```

The program prints `20`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-energy-basic
cd ricemath-energy-basic/go
go test ./...
```

Some tests run only in a clone. They read files outside go/.

## For maintainers

The folder cgo holds a package that calls the Rust C library. It builds with the tag `ricemath_capi`. It needs a C compiler and the Rust archive. See [CONTRIBUTING.md](CONTRIBUTING.md).
