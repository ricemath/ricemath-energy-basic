# Methods: whole_task

Symbols: `ua` heat loss coefficient (W/K), `gains` mean free heat (W), `t_set` wanted indoor temperature (degC),
`eff` efficiency (a fraction; a heat pump has its mean coefficient of performance), `dd` degree days (K d).

## heating_energy_year

Calculates the heating energy of a building for one year from twelve monthly mean temperatures.

Steps, each by a public function of this crate (no formula is written a second time):

1. `base = balance_point(t_set, gains, ua)`, which is `t_set - gains / ua`.
2. For each month `m` with `days_m` days (28 or 29 days in February): `dd_m = hdd_monthly_erbs(mean_m, sigma_m, base, days_m)`.
3. `energy_kwh_m = degree_day_energy(ua, dd_m, eff) / 1000`. The unit of `degree_day_energy` is Wh for W/K and K d.
4. `degree_days_year = dd_1 + ... + dd_12`, added from January.
5. `energy_kwh_year = degree_day_energy(ua, degree_days_year, eff) / 1000`; `heat_kwh_year` is the same with `eff = 1`.
6. `mean_power_w = heat_kwh_year * 1000 / hours`, with `hours = 24 * (365 or 366)`.

Range: temperatures finite, `sigma > 0`, `ua > 0`, `gains >= 0`, `eff > 0`, else `InvalidInput` with the argument name;
for the two arrays the reason names the month number. A result that is not finite is `NoValue`.
The Erbs formula estimates degree days from monthly means; hourly data with `hdd_hourly` is better. Hot water is not included.

## heating_energy_from_degree_days

Calculates `(heat_kwh, energy_kwh)` from the degree days of the year: `degree_day_energy(ua, dd, 1) / 1000` and
`degree_day_energy(ua, dd, eff) / 1000`. For 2000 K d, 200 W/K and 0.8 the result is 9600 and 12000 kWh.

## heating_energy_from_degree_days_u

The same with a `Measured` for each input, through `degree_day_energy_u`; both outputs are divided by 1000.
