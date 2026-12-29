# First steps with building energy

This library computes degree days, air leakage, and building temperatures.
It does not convert units. Keep one set of units in each call.
Run the cells from top to bottom. The wheel includes the compiled library.

```python
%pip install -q pyrmathenergybasic==0.1.2
import pyrmathenergybasic as energy
```

## Daily heating and cooling degree days

The minimum is 5 °C, the maximum is 20 °C, and the base is 15.5 °C.
The next day's minimum is 6 °C. Each result is in °C·day.
The mean method uses the daily mean. The other methods account for a day
that crosses the base. See the [daily guide](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/daily-heating-and-cooling-degree-days.md).

```python
minimum, maximum, next_minimum, base = 5.0, 20.0, 6.0, 15.5
heating = [energy.hdd_mean(minimum, maximum, base),
           energy.hdd_met_office(minimum, maximum, base),
           energy.hdd_single_sine(minimum, maximum, base),
           energy.hdd_double_sine(minimum, maximum, next_minimum, base)]
cooling = [energy.cdd_mean(minimum, maximum, base),
           energy.cdd_met_office(minimum, maximum, base),
           energy.cdd_single_sine(minimum, maximum, base),
           energy.cdd_double_sine(minimum, maximum, next_minimum, base)]
print("HDD mean:", heating[0])
print("HDD (mean, Met Office, single sine, double sine):", heating)
print("CDD (same order):", cooling)
```

## Fit a blower-door power law

These synthetic pressures are in Pa. The flows are in m³/s.
The fit gives a coefficient in m³/s/Paⁿ and an exponent with no unit.
Predict the flow at 25 Pa. The fit quality describes residuals in log space.
See the [blower-door guide](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/blower-door-power-law-fit.md).

```python
pressures, flows = [4.0, 16.0, 64.0], [0.02, 0.04, 0.08]
fit = energy.power_law_fit(pressures, flows)
predicted = energy.power_law_flow(fit.c, fit.n, 25.0)
print("coefficient, exponent, fit quality:", fit.c, fit.n, fit.r_squared)
print("flow at 25 Pa (m³/s):", predicted)
```

## Step a building thermal model

Use resistance 0.01 K/W and heat capacity 1,000,000 J/K.
A step lasts 3,600 s. The air starts at 20 °C and outside stays at 5 °C.
Find the heat in W that brings the air to 21 °C, then check the step.
The two-node model adds a mass with heat capacity 10,000,000 J/K.
Its conductances are in W/K. Temperatures are ordered as air, then mass.
Time constants are in s, ordered from long to short.
See the [thermal model guide](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/building-rc-thermal-model.md).

```python
r, c, dt, initial, outside, target = 0.01, 1.0e6, 3600.0, 20.0, 5.0, 21.0
heat = energy.rc1_heat_for_setpoint(r, c, dt, initial, outside, target)
tau = energy.rc1_time_constant(r, c)
temperature = energy.rc1_step(r, c, dt, initial, outside, heat)
net = energy.TwoNode(c, 1.0e7, 1.0 / r, 50.0, 0.0)
print("time constant (s):", tau)
print("heat (W):", heat)
print("temperature after one hour (°C):", temperature)
print("steady temperature (°C):", energy.rc1_steady(r, outside, heat))
print("two-node time constants (s):", energy.two_node_time_constants(net))
print("two-node steady temperatures (°C):", energy.two_node_steady(net, outside, heat, 0.0))
print("two-node step (°C):", energy.two_node_step(net, dt, [initial, initial], outside, heat, 0.0))
```

## One measured input

A temperature sensor reports 5 °C with a standard deviation of 0.5 °C.
The small class below holds one measurement and scales its deviation.
Only the minimum is uncertain here. The maximum and base are exact.
The result gives degree days and their standard deviation in °C·day.
For several measurements, use a type that keeps their correlations.
The method uses first derivatives. See [numbers with an uncertainty](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/guide/numbers-with-an-uncertainty.md).

```python
class Measurement:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, number):
        return Measurement(self.nominal - number, self.std_dev)

    def __mul__(self, number):
        return Measurement(self.nominal * number, self.std_dev * abs(number))

    __rmul__ = __mul__

    def __radd__(self, number):
        return Measurement(number + self.nominal, self.std_dev)

measured = energy.hdd_mean(Measurement(5.0, 0.5), 15.0, 18.0)
print("HDD (°C·day):", measured.nominal, "+/-", measured.std_dev)
```

## Read an error

The maximum must be at least the minimum. This call reverses them.
The error names the input to fix. Its reason explains the limit.
The position counts from zero, so position 1 is the second argument.
Correct the temperatures and call again.

```python
try:
    energy.hdd_mean(10, 5, 18)
except energy.InvalidInputError as error:
    print("input:", error.name)
    print("reason:", error.reason)
    print("position:", error.position)
    print("status:", error.status_name)
```

## Make a table

Keep the same day and vary the base temperature in °C.
The loop makes a table of heating and cooling degree days in °C·day.

```python
print("base °C | HDD °C·day | CDD °C·day")
for trial_base in [10.0, 15.5, 18.0]:
    hdd = energy.hdd_mean(minimum, maximum, trial_base)
    cdd = energy.cdd_mean(minimum, maximum, trial_base)
    print(f"{trial_base:7.1f} | {hdd:11.3f} | {cdd:11.3f}")
```

## Exercise and answer

For a day with minimum 5 °C and maximum 20 °C, use a base of 18 °C.
What are the mean-method heating degree days? Try it before running the answer.
The mean is 12.5 °C, so the answer is 5.5 °C·day.
The last expression also displays its value in a notebook.

```python
answer = energy.hdd_mean(5.0, 20.0, 18.0)
answer
```

## Optional picture and next steps

If matplotlib is installed, plot the model temperature over one hour.
The picture uses the same fixed heat input at each elapsed time in s.
See the [function page](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/pages/functions.md)
and the [source](https://github.com/ricemath/ricemath-energy-basic).

```python
try:
    import matplotlib
    import matplotlib.pyplot as plt
except ImportError:
    pass
else:
    seconds = [0.0, 900.0, 1800.0, 2700.0, 3600.0]
    temperatures = [energy.rc1_step(r, c, t, initial, outside, heat) for t in seconds]
    figure, axes = plt.subplots()
    axes.plot(seconds, temperatures)
    plt.show()
    plt.close(figure)
```
