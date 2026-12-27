# ricemath-energy-basic for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-energy-basic/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-energy-basic/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-energy-basic/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-energy-basic/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-energy-basic/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/ada.md) | [COBOL](https://github.com/ricemath/ricemath-energy-basic/blob/main/cobol/README.md) | [Kotlin](https://github.com/ricemath/ricemath-energy-basic/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-energy-basic/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-energy-basic/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-energy-basic/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-energy-basic/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-energy-basic/blob/main/vb/README.md)

<!-- package: in preparation -->
The Kotlin package is in preparation. A Kotlin program on a desktop or a server with Java 22 or later can call the Java classes of this library now. It does not run on Android.
Use the page [Java](https://github.com/ricemath/ricemath-energy-basic/blob/main/java/README.md) now.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### degreeDayRegression

`degreeDayRegression(double[] tMean, double[] energy, double base, int kind)` → `DegreeDayRegressionResult`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `energy`: energy for each matching temperature, in one energy unit. `base`: base temperature in the same temperature unit. `kind`: 0 for heating or 1 for cooling.

**Result:** A record with intercept (energy), slope (energy per degree day), and dimensionless rSquared.

### variableBaseFit

`variableBaseFit(double[] tMean, double[] energy, int kind, double baseLo, double baseHi, long steps)` → `VariableBaseFitResult`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `energy`: energy for each matching temperature, in one energy unit. `kind`: 0 for heating or 1 for cooling. `baseLo`: lower base temperature for the search. `baseHi`: upper base temperature for the search. `steps`: positive number of search intervals.

**Result:** A record with baseOut (temperature), intercept (energy), slope (energy per degree day), and dimensionless rSquared.

### achFromDecaySeries

`achFromDecaySeries(double[] times, double[] conc, double cOut)` → `double`.

**Inputs:** `times`: measurement times in one time unit. `conc`: concentrations at those times, in one concentration unit. `cOut`: background concentration in that same unit.

**Result:** The decay rate per input time unit, from a concentration series.

### degreeDaysHitchinMonths

`degreeDaysHitchinMonths(double[] months, double base, double k, int kind)` → `double`.

**Inputs:** `months`: flat pairs of mean temperature and number of days. `base`: base temperature in the same temperature unit. `k`: positive Hitchin coefficient, inverse temperature units. `kind`: 0 for heating or 1 for cooling.

**Result:** The sum of the monthly degree days, in temperature days.

### cddSingleSineHorizontal

`cddSingleSineHorizontal(double tMin, double tMax, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### cddSingleSineVertical

`cddSingleSineVertical(double tMin, double tMax, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### cddDoubleSineHorizontal

`cddDoubleSineHorizontal(double tMin, double tMax, double tMinNext, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### cddDoubleSineVertical

`cddDoubleSineVertical(double tMin, double tMax, double tMinNext, double base, double upper)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit. `upper`: upper temperature cutoff, at least the base temperature.

**Result:** Degree days, in the input temperature unit times days.

### hddSingleTriangle

`hddSingleTriangle(double tMin, double tMax, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### hddDoubleTriangle

`hddDoubleTriangle(double tMin, double tMax, double tMinNext, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### cddSingleTriangle

`cddSingleTriangle(double tMin, double tMax, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### cddDoubleTriangle

`cddDoubleTriangle(double tMin, double tMax, double tMinNext, double base)` → `double`.

**Inputs:** `tMin`: daily minimum temperature. `tMax`: daily maximum temperature, at least the minimum. `tMinNext`: next day's minimum temperature, no greater than the maximum. `base`: base temperature in the same temperature unit.

**Result:** Degree days, in the input temperature unit times days.

### achFromDecay

`achFromDecay(double c0, double c1, double cOut, double dt)` → `double`.

**Inputs:** `c0`: initial concentration. `c1`: final concentration, in the same units as the initial concentration. `cOut`: background concentration in that same unit. `dt`: elapsed time in the time unit used for the model.

**Result:** The decay rate per input time unit. Multiply by 3600 for a rate per hour if dt is in seconds.

### achFromConstantInjection

`achFromConstantInjection(double rate, double conc, double cOut, double volume)` → `double`.

**Inputs:** `rate`: tracer injection rate, in concentration times volume per time. `conc`: concentrations at those times, in one concentration unit. `cOut`: background concentration in that same unit. `volume`: space volume in the injection rate's volume unit.

**Result:** The air replacement rate per input time unit.

### hddMonthlyHitchin

`hddMonthlyHitchin(double tMean, double base, double k, double days)` → `double`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `base`: base temperature in the same temperature unit. `k`: positive Hitchin coefficient, inverse temperature units. `days`: number of days in the month.

**Result:** Heating degree days for the month, in temperature days.

### cddMonthlyHitchin

`cddMonthlyHitchin(double tMean, double base, double k, double days)` → `double`.

**Inputs:** `tMean`: mean temperatures in one temperature unit. `base`: base temperature in the same temperature unit. `k`: positive Hitchin coefficient, inverse temperature units. `days`: number of days in the month.

**Result:** Cooling degree days for the month, in temperature days.

### iso137905r1cStepCn

`iso137905r1cStepCn(FiveROneC building, double dt, double mass, FiveROneCInput input)` → `FiveROneCState`.

**Inputs:** `building`: FiveROneC record of conductances and heat capacity (W/K and J/K, for example). `dt`: elapsed time in the time unit used for the model. `mass`: initial mass temperature. `input`: FiveROneCInput record of temperatures and heat flows (K and W, for example).

**Result:** A FiveROneCState record with end and mean mass temperatures, surface temperature and air temperature.

### iso137905r1cStepExact

`iso137905r1cStepExact(FiveROneC building, double dt, double mass, FiveROneCInput input)` → `FiveROneCState`.

**Inputs:** `building`: FiveROneC record of conductances and heat capacity (W/K and J/K, for example). `dt`: elapsed time in the time unit used for the model. `mass`: initial mass temperature. `input`: FiveROneCInput record of temperatures and heat flows (K and W, for example).

**Result:** A FiveROneCState record with end and mean mass temperatures, surface temperature and air temperature.

### iso137905r1cDemandCn

`iso137905r1cDemandCn(FiveROneC building, double dt, double mass, FiveROneCInput input, double setAir)` → `double`.

**Inputs:** `building`: FiveROneC record of conductances and heat capacity (W/K and J/K, for example). `dt`: elapsed time in the time unit used for the model. `mass`: initial mass temperature. `input`: FiveROneCInput record of temperatures and heat flows (K and W, for example). `setAir`: wanted air temperature.

**Result:** The extra heat flow needed for the wanted air temperature, in power units.

### heatingEnergyYear

`heatingEnergyYear(double[] meanTemperatures, double[] dailySigmas, boolean leapYear, double tSet, double gains, double ua, double efficiency)` → `HeatingYear`.

**Inputs:** `meanTemperatures`: 12 monthly mean temperatures in degrees Celsius. `dailySigmas`: 12 daily standard deviations in kelvin. `leapYear`: true for a leap year. `tSet`: set temperature in degrees Celsius. `gains`: heat gains in W. `ua`: heat-loss coefficient in W/K. `efficiency`: dimensionless system efficiency. A caller with measured inputs uses the measured-input functions of the other pages.

**Result:** A `HeatingYear` record with the fields: base temperature, 12 monthly degree days, yearly degree days, 12 monthly energies in kWh, yearly energy in kWh, yearly heat in kWh and mean power in W.

### heatingEnergyFromDegreeDays

`heatingEnergyFromDegreeDays(double degreeDaysYear, double ua, double efficiency)` → `HeatingDegreeDays`.

**Inputs:** `degreeDaysYear`: degree days of the year in K day. `ua`: heat-loss coefficient in W/K. `efficiency`: dimensionless system efficiency.

**Result:** A `HeatingDegreeDays` record with `heatKwh` and `energyKwh` in kWh.

### iso13790GainSplit

`iso13790GainSplit(double phiInt, double phiSol, double airFraction, double aM, double aT, double hW, double hSurface, double[] out)` → `void`.

**Inputs:** `phiInt`: internal heat gains in power units. `phiSol`: solar heat gains in the same power unit. `airFraction`: dimensionless share of internal gains sent to air. `aM`: effective mass area in one area unit. `aT`: total internal area in the same area unit. `hW`: window conductance in power per temperature unit. `hSurface`: surface heat-transfer coefficient in power per area per temperature unit. `out`: writable output array; see the result description below.

**Result:** Writes air, surface and mass gain shares into out[0], out[1] and out[2], in power units.

### rcNetworkSteady

`rcNetworkSteady(double[] capacitance, double[] gOut, double[] g, double tOut, double[] heat, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `heat`: heat flows to the nodes, in power units. `out`: writable output array; see the result description below.

**Result:** Writes steady node temperatures into the first n elements of out.

### rcNetworkTimeConstants

`rcNetworkTimeConstants(double[] capacitance, double[] gOut, double[] g, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `out`: writable output array; see the result description below.

**Result:** Writes n time constants into out, in the model's time unit.

### rcNetworkStepExact

`rcNetworkStepExact(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `dt`: elapsed time in the time unit used for the model. `state`: initial node temperatures, in node order. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `heat`: heat flows to the nodes, in power units. `out`: writable output array; see the result description below.

**Result:** Writes node temperatures after dt into the first n elements of out.

### rcNetworkStepCn

`rcNetworkStepCn(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out)` → `void`.

**Inputs:** `capacitance`: node heat capacities, positive, in energy per temperature unit. `gOut`: nonnegative node-to-outside conductances, in power per temperature unit. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `dt`: elapsed time in the time unit used for the model. `state`: initial node temperatures, in node order. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `heat`: heat flows to the nodes, in power units. `out`: writable output array; see the result description below.

**Result:** Writes Crank-Nicolson node temperatures after dt into the first n elements of out.

### windSpeedPowerLaw

`windSpeedPowerLaw(double speedRef, double zRef, double z, double alpha)` → `double`.

**Inputs:** `speedRef`: wind speed at the reference height, in length per time. `zRef`: reference height in one length unit. `z`: wanted height in the same length unit. `alpha`: dimensionless power-law wind exponent.

**Result:** The wind speed at z, in the reference speed unit.

### windSpeedLogLaw

`windSpeedLogLaw(double speedRef, double zRef, double z, double z0)` → `double`.

**Inputs:** `speedRef`: wind speed at the reference height, in length per time. `zRef`: reference height in one length unit. `z`: wanted height in the same length unit. `z0`: roughness length in the same length unit as the heights.

**Result:** The wind speed at z, in the reference speed unit.

### windSpeedSite

`windSpeedSite(double speedMet, double zMet, double alphaMet, double deltaMet, double z, double alpha, double delta)` → `double`.

**Inputs:** `speedMet`: wind speed at the weather station. `zMet`: measurement height at the weather station. `alphaMet`: dimensionless wind exponent at the weather station. `deltaMet`: boundary-layer height at the weather station. `z`: wanted height in the same length unit. `alpha`: dimensionless power-law wind exponent. `delta`: boundary-layer height at the site, in the same length unit as all heights.

**Result:** The site wind speed at z, in the weather station speed unit.

### windPressureAtHeight

`windPressureAtHeight(double rho, double cp, double speedRef, double zRef, double z, double alpha)` → `double`.

**Inputs:** `rho`: air density, for example kg/m³. `cp`: dimensionless wind pressure coefficient. `speedRef`: wind speed at the reference height, in length per time. `zRef`: reference height in one length unit. `z`: wanted height in the same length unit. `alpha`: dimensionless power-law wind exponent.

**Result:** Wind pressure at z; kg/m³ and m/s give Pa.

### neutralLevel

`neutralLevel(double[] leaks, double rhoOut, double g, double tIn, double tOut)` → `double`.

**Inputs:** `leaks`: flat triples of height, nonnegative flow coefficient and flow exponent. `rhoOut`: outside air density, for example kg/m³. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `tIn`: absolute inside temperature, in the same unit as tOut. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature.

**Result:** The neutral pressure height, in the leak height unit.

### degreeDaysFromBins

`degreeDaysFromBins(double[] binTemps, double[] hours, double base, int kind)` → `double`.

**Inputs:** `binTemps`: temperature represented by each bin. `hours`: number of hours in each matching bin, nonnegative. `base`: base temperature in the same temperature unit. `kind`: 0 for heating or 1 for cooling.

**Result:** Degree days from bin temperatures and hours, in temperature days.

### binEnergy

`binEnergy(double[] binTemps, double[] hours, double ua, double balance, double efficiency)` → `double`.

**Inputs:** `binTemps`: temperature represented by each bin. `hours`: number of hours in each matching bin, nonnegative. `ua`: heat-loss coefficient, in power per temperature unit. `balance`: balance temperature in the bin temperature unit. `efficiency`: positive dimensionless efficiency.

**Result:** Energy over the bins; W/K and temperature hours give Wh.

### rc1Simulate

`rc1Simulate(double r, double c, double dt, double t0, double[] tOut, double[] q, double[] out)` → `void`.

**Inputs:** `r`: positive thermal resistance, in temperature per power unit. `c`: positive heat capacity, in energy per temperature unit. `dt`: elapsed time in the time unit used for the model. `t0`: initial node temperature. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `q`: time-ordered heat input, in power units. `out`: writable output array; see the result description below.

**Result:** Writes one end temperature per input step into out. All input and output series must have matching lengths.

### rc1HeatForSetpoints

`rc1HeatForSetpoints(double r, double c, double dt, double t0, double[] tOut, double[] tSet, double[] out)` → `void`.

**Inputs:** `r`: positive thermal resistance, in temperature per power unit. `c`: positive heat capacity, in energy per temperature unit. `dt`: elapsed time in the time unit used for the model. `t0`: initial node temperature. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `tSet`: wanted temperatures at the end of each time step. `out`: writable output array; see the result description below.

**Result:** Writes one heat flow per step into out, in power units. All series must have matching lengths.

### temperatureBins

`temperatureBins(double[] temps, double lowest, double width, double[] out)` → `void`.

**Inputs:** `temps`: hourly temperatures in one temperature unit. `lowest`: lower edge of the first temperature bin. `width`: positive temperature width of each bin. `out`: writable output array; see the result description below.

**Result:** Adds one hour per temperature to the appropriate bin in out. Initialize out to nonnegative hours; use zeros for a new count.

### stackFlows

`stackFlows(double[] leaks, double rhoOut, double g, double tIn, double tOut, double[] out)` → `double`.

**Inputs:** `leaks`: flat triples of height, nonnegative flow coefficient and flow exponent. `rhoOut`: outside air density, for example kg/m³. `g`: symmetric row-major conductance matrix with zero diagonal; for stack methods, gravitational acceleration. `tIn`: absolute inside temperature, in the same unit as tOut. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `out`: writable output array; see the result description below.

**Result:** Returns total inflow in volume per time and writes each signed leak flow into out. The output needs one element per leak.

### twoNodeSimulate

`twoNodeSimulate(TwoNode net, double dt, double[] state, double[] tOut, double[] qAir, double[] qMass, double[] out)` → `void`.

**Inputs:** `net`: TwoNode record of two heat capacities and three conductances. `dt`: elapsed time in the time unit used for the model. `state`: initial node temperatures, in node order. `tOut`: outside temperature, or time-ordered outside temperatures for a simulation; stack methods require an absolute temperature. `qAir`: time-ordered heat input to the air node, in power units. `qMass`: time-ordered heat input to the mass node, in power units. `out`: writable output array; see the result description below.

**Result:** Writes end temperatures as flat air/mass pairs in out. The output needs twice the number of time steps; all input series must match.

### version

`version()` → `String`.

**Inputs:** None.

**Result:** The C library version string. It has no inputs and no physical units.

### errorKind

`errorKind(int code)` → `EnergyBasicException.Kind`.

**Inputs:** `code`: C error-detail code, dimensionless.

**Result:** The Kind enum for the C detail code; zero gives OK. No physical units apply.

### errorKindName

`errorKindName(int code)` → `String`.

**Inputs:** `code`: C error-detail code, dimensionless.

**Result:** The C error-category name string, such as invalid_input. No physical units apply.

## Uncertainty

Each function in `docs/uncertainty-scope.md` has a second form that takes measured inputs.
A `Measured` holds a value and its standard deviation. Plain calls do not change: the same
arguments give the same result, bit for bit, and no cast is needed for `double` or `float`.
This example puts the plain call and the same-name measured call side by side:

```java
double plain = EnergyBasic.hddMean(5.0, 15.0, 18.0);

MeasuredResult measured = EnergyBasic.hddMean(
    new Measured(5.0, 0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.2));
System.out.println(measured.value());   // the value of the result
System.out.println(measured.stdDev());  // the standard deviation of the result
```

The measured overload has one `Measured` argument per plain real input, in plain order.
It returns a `MeasuredResult` (`MeasuredResult[]` for `iso13790GainSplit`). `gradient()` gives the
partial derivatives and `warnings()` lists notes such as `near_limit`, which marks a result near a
corner or an input limit.
Each function also has a method ending in `Propagate(double[] value, double[] stdDev, double[][] corr)`
that calls the C `_propagate` function; a null `corr` means the identity.
An input that the C function rejects throws `EnergyBasicException` with the reason and the input.
The methods are generated by `tools/gen_java_uncertain.py`; do not edit them by hand.

Each C function below maps to one Java method. The `_u` name is the same-name overload with `Measured`
arguments; the `_propagate` name is the method ending in `Propagate`.

#### balance_point_u
**In plain words:** Carries input uncertainties through `balance_point`.
Java: `balancePoint(Measured, Measured, Measured)`.
#### balance_point_propagate
**In plain words:** Carries input uncertainties through `balance_point` and returns the complete gradient.
Java: `balancePointPropagate(double[], double[], double[][])`.
#### degree_day_energy_u
**In plain words:** Carries input uncertainties through `degree_day_energy`.
Java: `degreeDayEnergy(Measured, Measured, Measured)`.
#### degree_day_energy_propagate
**In plain words:** Carries input uncertainties through `degree_day_energy` and returns the complete gradient.
Java: `degreeDayEnergyPropagate(double[], double[], double[][])`.
#### ua_from_energy_u
**In plain words:** Carries input uncertainties through `ua_from_energy`.
Java: `uaFromEnergy(Measured, Measured, Measured)`.
#### ua_from_energy_propagate
**In plain words:** Carries input uncertainties through `ua_from_energy` and returns the complete gradient.
Java: `uaFromEnergyPropagate(double[], double[], double[][])`.
#### hdd_single_triangle_u
**In plain words:** Carries input uncertainties through `hdd_single_triangle`.
Java: `hddSingleTriangle(Measured, Measured, Measured)`.
#### hdd_single_triangle_propagate
**In plain words:** Carries input uncertainties through `hdd_single_triangle` and returns the complete gradient.
Java: `hddSingleTrianglePropagate(double[], double[], double[][])`.
#### cdd_single_triangle_u
**In plain words:** Carries input uncertainties through `cdd_single_triangle`.
Java: `cddSingleTriangle(Measured, Measured, Measured)`.
#### cdd_single_triangle_propagate
**In plain words:** Carries input uncertainties through `cdd_single_triangle` and returns the complete gradient.
Java: `cddSingleTrianglePropagate(double[], double[], double[][])`.
#### hdd_double_triangle_u
**In plain words:** Carries input uncertainties through `hdd_double_triangle`.
Java: `hddDoubleTriangle(Measured, Measured, Measured, Measured)`.
#### hdd_double_triangle_propagate
**In plain words:** Carries input uncertainties through `hdd_double_triangle` and returns the complete gradient.
Java: `hddDoubleTrianglePropagate(double[], double[], double[][])`.
#### cdd_double_triangle_u
**In plain words:** Carries input uncertainties through `cdd_double_triangle`.
Java: `cddDoubleTriangle(Measured, Measured, Measured, Measured)`.
#### cdd_double_triangle_propagate
**In plain words:** Carries input uncertainties through `cdd_double_triangle` and returns the complete gradient.
Java: `cddDoubleTrianglePropagate(double[], double[], double[][])`.
#### hdd_mean_u
**In plain words:** Carries input uncertainties through `hdd_mean`.
Java: `hddMean(Measured, Measured, Measured)`.
#### hdd_mean_propagate
**In plain words:** Carries input uncertainties through `hdd_mean` and returns the complete gradient.
Java: `hddMeanPropagate(double[], double[], double[][])`.
#### cdd_mean_u
**In plain words:** Carries input uncertainties through `cdd_mean`.
Java: `cddMean(Measured, Measured, Measured)`.
#### cdd_mean_propagate
**In plain words:** Carries input uncertainties through `cdd_mean` and returns the complete gradient.
Java: `cddMeanPropagate(double[], double[], double[][])`.
#### hdd_met_office_u
**In plain words:** Carries input uncertainties through `hdd_met_office`.
Java: `hddMetOffice(Measured, Measured, Measured)`.
#### hdd_met_office_propagate
**In plain words:** Carries input uncertainties through `hdd_met_office` and returns the complete gradient.
Java: `hddMetOfficePropagate(double[], double[], double[][])`.
#### cdd_met_office_u
**In plain words:** Carries input uncertainties through `cdd_met_office`.
Java: `cddMetOffice(Measured, Measured, Measured)`.
#### cdd_met_office_propagate
**In plain words:** Carries input uncertainties through `cdd_met_office` and returns the complete gradient.
Java: `cddMetOfficePropagate(double[], double[], double[][])`.
#### sherman_grimsrud_flow_u
**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow`.
Java: `shermanGrimsrudFlow(Measured, Measured, Measured, Measured, Measured)`.
#### sherman_grimsrud_flow_propagate
**In plain words:** Carries input uncertainties through `sherman_grimsrud_flow` and returns the complete gradient.
Java: `shermanGrimsrudFlowPropagate(double[], double[], double[][])`.
#### enhanced_flow_u
**In plain words:** Carries input uncertainties through `enhanced_flow`.
Java: `enhancedFlow(Measured, Measured, Measured, Measured, Measured, Measured, Measured)`.
#### enhanced_flow_propagate
**In plain words:** Carries input uncertainties through `enhanced_flow` and returns the complete gradient.
Java: `enhancedFlowPropagate(double[], double[], double[][])`.
#### air_changes_per_hour_u
**In plain words:** Carries input uncertainties through `air_changes_per_hour`.
Java: `airChangesPerHour(Measured, Measured)`.
#### air_changes_per_hour_propagate
**In plain words:** Carries input uncertainties through `air_changes_per_hour` and returns the complete gradient.
Java: `airChangesPerHourPropagate(double[], double[], double[][])`.
#### ach_from_decay_u
**In plain words:** Carries input uncertainties through `ach_from_decay`.
Java: `achFromDecay(Measured, Measured, Measured, Measured)`.
#### ach_from_decay_propagate
**In plain words:** Carries input uncertainties through `ach_from_decay` and returns the complete gradient.
Java: `achFromDecayPropagate(double[], double[], double[][])`.
#### ach_from_constant_injection_u
**In plain words:** Carries input uncertainties through `ach_from_constant_injection`.
Java: `achFromConstantInjection(Measured, Measured, Measured, Measured)`.
#### ach_from_constant_injection_propagate
**In plain words:** Carries input uncertainties through `ach_from_constant_injection` and returns the complete gradient.
Java: `achFromConstantInjectionPropagate(double[], double[], double[][])`.

## Release notes

0.1.0: Java 22 bindings for all C header functions, with double and single precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-energy-basic/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
