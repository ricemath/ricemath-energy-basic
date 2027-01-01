# Math::RiceMath::EnergyBasic

This module calculates building energy values: balance point, degree days,
air change rates, wind and stack pressure, and simple thermal models.
It calls the `ricemath-energy-basic` C library through FFI::Platypus.

## Install

1. Download the prebuilt C archive from
   <https://github.com/ricemath/ricemath-energy-basic/releases>.
2. Unpack the archive.
3. Set `RICEMATH_ENERGYBASIC_LIB` to the full path of the shared library.
4. Run `cpanm Math::RiceMath::EnergyBasic`.

The library file is `libricemath_energy_basic_capi.so` on Linux,
`libricemath_energy_basic_capi.dylib` on macOS and
`ricemath_energy_basic_capi.dll` on Windows.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::EnergyBasic qw(balance_point);

print balance_point( 20, 200, 100 ), "\n";    # 18
```

## Yearly heating

`heating_energy_year(mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)`
takes two array references of twelve monthly values (January first). Means and `t_set` are in
degC, positive sigmas in K, nonnegative gains in W, positive `ua` in W/K and positive efficiency.
`leap_year` is 0 or 1. The hash result has `base_temperature`, `degree_days` (twelve K d),
`degree_days_year`, `energy_kwh_months` (twelve kWh), `energy_kwh_year`, `heat_kwh_year`
and `mean_power_w`.

`heating_energy_from_degree_days(degree_days_year, ua, efficiency)` takes nonnegative degree
days (K d) and `ua` (W/K), and positive efficiency. It returns a hash with `heat_kwh` and
`energy_kwh`. These two functions accept plain numbers. Input errors name the argument.

## More

See `docs/perl.md` in the repository for all functions.

Licence: MIT OR Apache-2.0.
