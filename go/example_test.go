package energybasic_test

import (
	"errors"
	"fmt"
	"math"

	energybasic "github.com/ricemath/ricemath-energy-basic-rust/go"
)

func ExampleBalancePoint() {
	// docs:start
	balance, err := energybasic.BalancePoint(18.0, -100.0, 50.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("balance_point %.10g\n", balance)
	// docs:end

	// Output:
	// balance_point 20
}

func ExampleHddSingleTriangle() {
	dd, err := energybasic.HddSingleTriangle(0.0, 20.0, -1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("hdd_single_triangle %.10g\n", dd)
	// Output:
	// hdd_single_triangle 0
}

func ExampleShermanGrimsrudFlow() {
	flow, err := energybasic.ShermanGrimsrudFlow(0.01, 10.0, 3.0, 0.0002, 0.0001)
	if err != nil {
		panic(err)
	}
	fmt.Printf("sherman_grimsrud_flow %.10g\n", flow)
	// Output:
	// sherman_grimsrud_flow 0.0005385164807
}

func ExampleStackPressure() {
	pressure, err := energybasic.StackPressure(1.2, 9.81, 5.0, 293.15, 263.15)
	if err != nil {
		panic(err)
	}
	fmt.Printf("stack_pressure %.10g\n", pressure)
	// Output:
	// stack_pressure 6.023537438
}

func Example_errors() {
	// docs:start
	_, err := energybasic.HddMean(math.NaN(), -2.0, 0.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, energybasic.ErrInvalidInput))
	var invalid *energybasic.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field=t_min reason=must be finite
	// invalid input t_min: must be finite
}
