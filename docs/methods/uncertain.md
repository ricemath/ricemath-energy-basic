# Methods: uncertain

`Measured<T>` holds a value and the standard uncertainty of that value (a standard deviation in the unit of the
value; for a temperature it is a difference). The type has no formula; it is a pair with one rule.

## measured

Covers `Measured::new`, `Measured::exact`, `Measured::value` and `Measured::std_dev`.

Definition. `new(value, std_dev)` stores both numbers when `std_dev` is finite and not negative, else it gives
`UncertainError::BadStdDev`. The value is not checked here: the function that uses it checks it. `exact(value)`
stores `std_dev = 0`, with no check. `value()` and `std_dev()` return the stored numbers. There is no range other
than the rule for `std_dev`.
