package energybasic

// Rc1TimeConstant returns r*c in time units (K/W times J/K gives seconds).
// InvalidInputError names nonfinite or nonpositive r or c; NoValueError means overflow.
func Rc1TimeConstant[T Float](r, c T) (T, error) {
	if err := check("r", r, positiveRule); err != nil {
		return 0, err
	}
	if err := check("c", c, positiveRule); err != nil {
		return 0, err
	}
	return finite(T(r*c), "overflow")
}

// Rc1Steady returns tOut+r*q in temperature units, with r in K/W and q in W.
// InvalidInputError names nonfinite inputs or nonpositive r; NoValueError means overflow.
func Rc1Steady[T Float](r, tOut, q T) (T, error) {
	if err := check("r", r, positiveRule); err != nil {
		return 0, err
	}
	if err := check("t_out", tOut, finiteRule); err != nil {
		return 0, err
	}
	if err := check("q", q, finiteRule); err != nil {
		return 0, err
	}
	return finite(tOut+T(r*q), "overflow")
}

func rc1Check[T Float](r, c, dt, t0 T, duration rule) error {
	for _, v := range []struct {
		name  string
		value T
		rule  rule
	}{{"r", r, positiveRule}, {"c", c, positiveRule}, {"dt", dt, duration}, {"t0", t0, finiteRule}} {
		if err := check(v.name, v.value, v.rule); err != nil {
			return err
		}
	}
	return nil
}

// Rc1Step returns t0+(tOut+r*q-t0)*(-expm1(-dt/(r*c))) in temperature units.
// Use consistent r (K/W), c (J/K), dt (s), temperatures (K or Celsius), q (W).
// InvalidInputError names nonfinite inputs, nonpositive r/c, or negative dt;
// NoValueError means a nonfinite calculation.
func Rc1Step[T Float](r, c, dt, t0, tOut, q T) (T, error) {
	if err := rc1Check(r, c, dt, t0, nonNegativeRule); err != nil {
		return 0, err
	}
	if err := check("t_out", tOut, finiteRule); err != nil {
		return 0, err
	}
	if err := check("q", q, finiteRule); err != nil {
		return 0, err
	}
	tau := r * c
	steady := tOut + T(r*q)
	e := -expM1(-(dt / tau))
	return finite(t0+T(T(steady-t0)*e), "overflow")
}

// Rc1HeatForSetpoint returns ((t0+(tSet-t0)/e)-tOut)/r, e=-expm1(-dt/(r*c)).
// Heat is W for r in K/W, c in J/K, dt in seconds and consistent temperatures.
// InvalidInputError names nonfinite inputs or nonpositive r/c/dt;
// NoValueError means a nonfinite calculation.
func Rc1HeatForSetpoint[T Float](r, c, dt, t0, tOut, tSet T) (T, error) {
	if err := rc1Check(r, c, dt, t0, positiveRule); err != nil {
		return 0, err
	}
	if err := check("t_out", tOut, finiteRule); err != nil {
		return 0, err
	}
	if err := check("t_set", tSet, finiteRule); err != nil {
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
	if err := rc1Check(r, c, dt, t0, duration); err != nil {
		return err
	}
	if err := rc1Slices(outside, second, out, name); err != nil {
		return err
	}
	tau, err := finite(T(r*c), "overflow")
	if err != nil {
		return err
	}
	e, err := finite(-expM1(-(dt / tau)), "overflow")
	if err != nil {
		return err
	}
	start := t0
	for i, outside := range outside {
		var value T
		if setpoint {
			steady, steadyErr := finite(start+(second[i]-start)/e, "overflow")
			if steadyErr != nil {
				return steadyErr
			}
			value, err = finite((steady-outside)/r, "overflow")
		} else {
			steady, e2 := finite(outside+T(r*second[i]), "overflow")
			if e2 != nil {
				return e2
			}
			value, err = finite(start+T(T(steady-start)*e), "overflow")
		}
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
