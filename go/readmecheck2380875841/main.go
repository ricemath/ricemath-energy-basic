package main

import (
	"errors"
	"fmt"
	"math"

	energybasic "ricemath.com/energy-basic"
)

func main() {
	_, err := energybasic.HddMean(math.NaN(), -2.0, 0.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, energybasic.ErrInvalidInput))
	var invalid *energybasic.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
}
