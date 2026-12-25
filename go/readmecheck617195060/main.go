package main

import (
	"fmt"

	energybasic "ricemath.com/energy-basic"
)

func main() {
	balance, err := energybasic.BalancePoint(18.0, -100.0, 50.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("balance_point %.10g\n", balance)
}
