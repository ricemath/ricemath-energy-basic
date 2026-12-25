# Methods: balance

Symbols: `ua` heat loss coefficient (W/K), `gains` mean internal and solar gains (W), `t_set` set temperature,
`dd` degree days, `eff` efficiency of the system. Units are the caller's.

## balance_point

Calculates the outside temperature at which gains cover the heat loss.

Start from the steady heat balance of the building: loss `ua (t_set - t_out)` equals `gains`. Solve for the outside
temperature: `t_bal = t_set - gains / ua`. This is the one line that the code runs.
Range: `t_set` and `gains` finite, `ua > 0`, else `InvalidInput`; a result that is not finite is `NoValue`.

## degree_day_energy

Calculates the energy for a period from the heat loss coefficient and the degree days.

Start from the loss rate `ua (t_bal - t_out)` while `t_out < t_bal`. A degree day is one kelvin for 24 hours, so the
sum of the loss over the period is `ua * 24 * dd` (unit of `ua` times hours). The system supplies this heat with
efficiency `eff`, so `E = 24 * ua * dd / eff`. The code computes `24 * ua * dd / eff`.
Range: `ua >= 0`, `dd >= 0`, `eff > 0`; `NoValue` for a result that is not finite.

## ua_from_energy

Calculates the heat loss coefficient from a measured energy.

Invert the equation of `degree_day_energy`: `ua = E * eff / (24 * dd)`. The code computes
`energy * eff / (24 * dd)`. Range: `energy >= 0`, `dd > 0`, `eff > 0`. Applying it to the result of
`degree_day_energy` returns `ua`.
