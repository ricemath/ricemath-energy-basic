package energybasic

// rcFirstError preserves argument order when several independent checks fail.
func rcFirstError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}

// Rc1TimeConstant returns r*c in time units (K/W times J/K gives seconds).
// InvalidInputError names nonfinite or nonpositive r or c; NoValueError means overflow.
func Rc1TimeConstant[T Float](r, c T) (T, error) {
	if err := rcFirstError(check("r", r, positiveRule), check("c", c, positiveRule)); err != nil {
		return 0, err
	}
	return finite(T(r*c), "overflow")
}

// Rc1Steady returns tOut+r*q in temperature units, with r in K/W and q in W.
// InvalidInputError names nonfinite inputs or nonpositive r; NoValueError means overflow.
func Rc1Steady[T Float](r, tOut, q T) (T, error) {
	if err := checkInputs([3]string{"r", "t_out", "q"}, [3]T{r, tOut, q}, [3]rule{positiveRule}); err != nil {
		return 0, err
	}
	return finite(tOut+T(r*q), "overflow")
}

func rc1Check[T Float](r, c, dt, t0 T, duration rule) error {
	if err := checkInputs([3]string{"r", "c", "dt"}, [3]T{r, c, dt}, [3]rule{positiveRule, positiveRule, duration}); err != nil {
		return err
	}
	return check("t0", t0, finiteRule)
}

// Rc1Step returns t0+(tOut+r*q-t0)*(-expm1(-dt/(r*c))) in temperature units.
// Units: K/W, J/K, s, K or Celsius, W. InvalidInputError names invalid inputs;
// r/c must be positive, dt nonnegative. NoValueError means nonfinite output.
func Rc1Step[T Float](r, c, dt, t0, tOut, q T) (T, error) {
	if err := rcFirstError(rcFirstError(rc1Check(r, c, dt, t0, nonNegativeRule), check("t_out", tOut, finiteRule)), check("q", q, finiteRule)); err != nil {
		return 0, err
	}
	tau := r * c
	steady := tOut + T(r*q)
	e := -expM1(-(dt / tau))
	return finite(t0+T(T(steady-t0)*e), "overflow")
}

// Rc1HeatForSetpoint returns ((t0+(tSet-t0)/e)-tOut)/r, e=-expm1(-dt/(r*c)).
// Units: W, K/W, J/K, s, consistent temperatures. InvalidInputError names invalid
// inputs (r/c/dt positive); NoValueError means nonfinite output.
func Rc1HeatForSetpoint[T Float](r, c, dt, t0, tOut, tSet T) (T, error) {
	if err := rcFirstError(rcFirstError(rc1Check(r, c, dt, t0, positiveRule), check("t_out", tOut, finiteRule)), check("t_set", tSet, finiteRule)); err != nil {
		return 0, err
	}
	e := -expM1(-(dt / T(r*c)))
	steady := t0 + (tSet-t0)/e
	return finite((steady-tOut)/r, "overflow")
}

func rc1Slices[T Float](outside, second, out []T, name string) error {
	if len(outside) == 0 {
		return &InvalidInputError{Name: "t_out", Reason: "must have equal length at least one"}
	}
	if len(second) != len(outside) {
		return &InvalidInputError{Name: name, Reason: "must have same length as t_out"}
	}
	if len(out) < len(outside) {
		return &InvalidInputError{Name: "out", Reason: "must be at least as long as inputs"}
	}
	if err := rcValues("t_out", outside); err != nil {
		return err
	}
	return rcValues(name, second)
}

func rcValues[T Float](name string, values []T) error {
	for _, v := range values {
		if err := check(name, v, finiteRule); err != nil {
			return err
		}
	}
	return nil
}

func rc1Series[T Float](r, c, dt, t0 T, outside, second, out []T, setpoint bool) error {
	duration, name := nonNegativeRule, "q"
	if setpoint {
		duration, name = positiveRule, "t_set"
	}
	if err := rcFirstError(rc1Check(r, c, dt, t0, duration), rc1Slices(outside, second, out, name)); err != nil {
		return err
	}
	tau := r * c
	e := -expM1(-(dt / tau))
	if !isFinite(tau) || !isFinite(e) {
		return &NoValueError{Reason: "overflow"}
	}
	start := t0
	for i, outside := range outside {
		steady := outside + T(r*second[i])
		if setpoint {
			steady = start + (second[i]-start)/e
		}
		if !isFinite(steady) {
			return &NoValueError{Reason: "overflow"}
		}
		value := start + T(T(steady-start)*e)
		if setpoint {
			value = (steady - outside) / r
		}
		value, err := finite(value, "overflow")
		if err != nil {
			return err
		}
		out[i] = value
		if setpoint {
			start = second[i]
		} else {
			start = value
		}
	}
	return nil
}

// Rc1Simulate applies the exact Rc1Step recurrence with constant dt to each input.
// Units match Rc1Step; out holds end temperatures, leaving any extra tail unchanged.
// InvalidInputError names invalid scalars, lengths or values before writing;
// NoValueError means overflow and may leave earlier outputs written.
func Rc1Simulate[T Float](r, c, dt, t0 T, tOut, q, out []T) error {
	return rc1Series(r, c, dt, t0, tOut, q, out, false)
}

// Rc1HeatForSetpoints applies the Rc1HeatForSetpoint formula from each prior setpoint.
// Units match Rc1HeatForSetpoint; out holds heat inputs, leaving extra tail unchanged.
// InvalidInputError names invalid scalars, lengths or values (dt must be positive);
// NoValueError means overflow and may leave earlier outputs written.
func Rc1HeatForSetpoints[T Float](r, c, dt, t0 T, tOut, tSet, out []T) error {
	return rc1Series(r, c, dt, t0, tOut, tSet, out, true)
}
