package energybasic_test

import (
	"fmt"

	energybasic "ricemath.com/energy-basic"
)

func ExampleBalancePointU() {
	plain, err := energybasic.BalancePoint(18.0, -100.0, 50.0)
	if err != nil {
		panic(err)
	}
	r, err := energybasic.BalancePointU(
		energybasic.Exact(18.0), energybasic.Exact(-100.0), energybasic.Measured[float64]{Value: 50, StdDev: 1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain %.10g\nuncertain %.10g +/- %.4g\nsame value: %t\n", plain, r.Value, r.StdDev, plain == r.Value)
	// Output:
	// plain 20
	// uncertain 20 +/- 0.04
	// same value: true
}
