// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Thin layer over the Java classes: no calculation and no native call is made here.
// Run `python3 tools/gen_kotlin.py` to write this file again.
@file:Suppress("unused")

package com.ricemath.energybasic.kotlin

import com.ricemath.energybasic.EnergyBasic as JavaEnergyBasic
import com.ricemath.energybasic.EnergyBasicException as JavaEnergyBasicException
import com.ricemath.energybasic.Measured as JavaMeasured
import com.ricemath.energybasic.MeasuredResult as JavaMeasuredResult

/** A measured input: a value with its standard deviation. */
typealias Measured = JavaMeasured

/** One output with its standard deviation, gradient and note. */
typealias MeasuredResult = JavaMeasuredResult

/** The unchecked error that a call throws when the library refuses an input. */
typealias EnergyBasicException = JavaEnergyBasicException

/** The kind of an error, as `error.kind()` gives it. */
typealias ErrorKind = JavaEnergyBasicException.Kind

/**
 * Make a measured input.
 *
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative; 0.0 gives an exact input
 * @return the measured input
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/** The Java record `EnergyBasic.TwoNode`; its fields have the C header names. */
typealias TwoNode = JavaEnergyBasic.TwoNode

/** The Java record `EnergyBasic.TwoNodeF32`; its fields have the C header names. */
typealias TwoNodeF32 = JavaEnergyBasic.TwoNodeF32

/** The Java record `EnergyBasic.FitResult`; its fields have the C header names. */
typealias FitResult = JavaEnergyBasic.FitResult

/** The Java record `EnergyBasic.FitResultF32`; its fields have the C header names. */
typealias FitResultF32 = JavaEnergyBasic.FitResultF32

/** The Java record `EnergyBasic.FiveROneC`; its fields have the C header names. */
typealias FiveROneC = JavaEnergyBasic.FiveROneC

/** The Java record `EnergyBasic.FiveROneCF32`; its fields have the C header names. */
typealias FiveROneCF32 = JavaEnergyBasic.FiveROneCF32

/** The Java record `EnergyBasic.FiveROneCInput`; its fields have the C header names. */
typealias FiveROneCInput = JavaEnergyBasic.FiveROneCInput

/** The Java record `EnergyBasic.FiveROneCInputF32`; its fields have the C header names. */
typealias FiveROneCInputF32 = JavaEnergyBasic.FiveROneCInputF32

/** The Java record `EnergyBasic.FiveROneCState`; its fields have the C header names. */
typealias FiveROneCState = JavaEnergyBasic.FiveROneCState

/** The Java record `EnergyBasic.FiveROneCStateF32`; its fields have the C header names. */
typealias FiveROneCStateF32 = JavaEnergyBasic.FiveROneCStateF32

/** The Java record `EnergyBasic.DegreeDayRegressionResult`; its fields have the C header names. */
typealias DegreeDayRegressionResult = JavaEnergyBasic.DegreeDayRegressionResult

/** The Java record `EnergyBasic.DegreeDayRegressionF32`; its fields have the C header names. */
typealias DegreeDayRegressionF32 = JavaEnergyBasic.DegreeDayRegressionF32

/** The Java record `EnergyBasic.VariableBaseFitResult`; its fields have the C header names. */
typealias VariableBaseFitResult = JavaEnergyBasic.VariableBaseFitResult

/** The Java record `EnergyBasic.VariableBaseFitF32`; its fields have the C header names. */
typealias VariableBaseFitF32 = JavaEnergyBasic.VariableBaseFitF32

/** The Java record `EnergyBasic.HeatingYear`; its fields have the C header names. */
typealias HeatingYear = JavaEnergyBasic.HeatingYear

/** The Java record `EnergyBasic.HeatingYearF32`; its fields have the C header names. */
typealias HeatingYearF32 = JavaEnergyBasic.HeatingYearF32

/** The Java record `EnergyBasic.HeatingDegreeDays`; its fields have the C header names. */
typealias HeatingDegreeDays = JavaEnergyBasic.HeatingDegreeDays

/** The Java record `EnergyBasic.HeatingDegreeDaysF32`; its fields have the C header names. */
typealias HeatingDegreeDaysF32 = JavaEnergyBasic.HeatingDegreeDaysF32

/**
 * Calls the C degree_day_regression calculation in caller units.
 * @param tMean the tMean input
 * @param energy the energy input
 * @param base the base input
 * @param kind the kind input
 * @return the calculation result
 */
fun degreeDayRegression(tMean: DoubleArray, energy: DoubleArray, base: Double, kind: Int): DegreeDayRegressionResult =
    JavaEnergyBasic.degreeDayRegression(tMean, energy, base, kind)

/**
 * Calls the C degree_day_regression calculation in caller units.
 * @param tMean the tMean input
 * @param energy the energy input
 * @param base the base input
 * @param kind the kind input
 * @return the calculation result
 */
fun degreeDayRegression(tMean: FloatArray, energy: FloatArray, base: Float, kind: Int): DegreeDayRegressionF32 =
    JavaEnergyBasic.degreeDayRegression(tMean, energy, base, kind)

/**
 * Calls the C variable_base_fit calculation in caller units.
 * @param tMean the tMean input
 * @param energy the energy input
 * @param kind the kind input
 * @param baseLo the baseLo input
 * @param baseHi the baseHi input
 * @param steps the steps input
 * @return the calculation result
 */
fun variableBaseFit(tMean: DoubleArray, energy: DoubleArray, kind: Int, baseLo: Double, baseHi: Double, steps: Long): VariableBaseFitResult =
    JavaEnergyBasic.variableBaseFit(tMean, energy, kind, baseLo, baseHi, steps)

/**
 * Calls the C variable_base_fit calculation in caller units.
 * @param tMean the tMean input
 * @param energy the energy input
 * @param kind the kind input
 * @param baseLo the baseLo input
 * @param baseHi the baseHi input
 * @param steps the steps input
 * @return the calculation result
 */
fun variableBaseFit(tMean: FloatArray, energy: FloatArray, kind: Int, baseLo: Float, baseHi: Float, steps: Long): VariableBaseFitF32 =
    JavaEnergyBasic.variableBaseFit(tMean, energy, kind, baseLo, baseHi, steps)

/**
 * Calls the C ach_from_decay_series calculation in caller units.
 * @param times the times input
 * @param conc the conc input
 * @param cOut the cOut input
 * @return the calculation result
 */
fun achFromDecaySeries(times: DoubleArray, conc: DoubleArray, cOut: Double): Double =
    JavaEnergyBasic.achFromDecaySeries(times, conc, cOut)

/**
 * Calls the C ach_from_decay_series calculation in caller units.
 * @param times the times input
 * @param conc the conc input
 * @param cOut the cOut input
 * @return the calculation result
 */
fun achFromDecaySeries(times: FloatArray, conc: FloatArray, cOut: Float): Float =
    JavaEnergyBasic.achFromDecaySeries(times, conc, cOut)

/**
 * Calls the C degree_days_hitchin_months calculation in caller units.
 * @param months the months input
 * @param base the base input
 * @param k the k input
 * @param kind the kind input
 * @return the calculation result
 */
fun degreeDaysHitchinMonths(months: DoubleArray, base: Double, k: Double, kind: Int): Double =
    JavaEnergyBasic.degreeDaysHitchinMonths(months, base, k, kind)

/**
 * Calls the C degree_days_hitchin_months calculation in caller units.
 * @param months the months input
 * @param base the base input
 * @param k the k input
 * @param kind the kind input
 * @return the calculation result
 */
fun degreeDaysHitchinMonths(months: FloatArray, base: Float, k: Float, kind: Int): Float =
    JavaEnergyBasic.degreeDaysHitchinMonths(months, base, k, kind)

/**
 * Calls the C two_node_steady calculation in caller units.
 * @param net the net input
 * @param tOut the tOut input
 * @param qAir the qAir input
 * @param qMass the qMass input
 * @param out the out input
 */
fun twoNodeSteady(net: TwoNode, tOut: Double, qAir: Double, qMass: Double, out: DoubleArray): Unit =
    JavaEnergyBasic.twoNodeSteady(net, tOut, qAir, qMass, out)

/**
 * Calls the C two_node_steady calculation in caller units.
 * @param net the net input
 * @param tOut the tOut input
 * @param qAir the qAir input
 * @param qMass the qMass input
 * @param out the out input
 */
fun twoNodeSteady(net: TwoNodeF32, tOut: Float, qAir: Float, qMass: Float, out: FloatArray): Unit =
    JavaEnergyBasic.twoNodeSteady(net, tOut, qAir, qMass, out)

/**
 * Calls the C two_node_time_constants calculation in caller units.
 * @param net the net input
 * @param out the out input
 */
fun twoNodeTimeConstants(net: TwoNode, out: DoubleArray): Unit =
    JavaEnergyBasic.twoNodeTimeConstants(net, out)

/**
 * Calls the C two_node_time_constants calculation in caller units.
 * @param net the net input
 * @param out the out input
 */
fun twoNodeTimeConstants(net: TwoNodeF32, out: FloatArray): Unit =
    JavaEnergyBasic.twoNodeTimeConstants(net, out)

/**
 * Calls the C two_node_step calculation in caller units.
 * @param net the net input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param qAir the qAir input
 * @param qMass the qMass input
 * @param out the out input
 */
fun twoNodeStep(net: TwoNode, dt: Double, state: DoubleArray, tOut: Double, qAir: Double, qMass: Double, out: DoubleArray): Unit =
    JavaEnergyBasic.twoNodeStep(net, dt, state, tOut, qAir, qMass, out)

/**
 * Calls the C two_node_step calculation in caller units.
 * @param net the net input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param qAir the qAir input
 * @param qMass the qMass input
 * @param out the out input
 */
fun twoNodeStep(net: TwoNodeF32, dt: Float, state: FloatArray, tOut: Float, qAir: Float, qMass: Float, out: FloatArray): Unit =
    JavaEnergyBasic.twoNodeStep(net, dt, state, tOut, qAir, qMass, out)

/**
 * Calls the C power_law_fit calculation in caller units.
 * @param dp the dp input
 * @param q the q input
 * @return the calculation result
 */
fun powerLawFit(dp: DoubleArray, q: DoubleArray): FitResult =
    JavaEnergyBasic.powerLawFit(dp, q)

/**
 * Calls the C power_law_fit calculation in caller units.
 * @param dp the dp input
 * @param q the q input
 * @return the calculation result
 */
fun powerLawFit(dp: FloatArray, q: FloatArray): FitResultF32 =
    JavaEnergyBasic.powerLawFit(dp, q)

/**
 * Calls the C hdd_hourly calculation in caller units.
 * @param temps the temps input
 * @param base the base input
 * @return the calculation result
 */
fun hddHourly(temps: DoubleArray, base: Double): Double =
    JavaEnergyBasic.hddHourly(temps, base)

/**
 * Calls the C hdd_hourly calculation in caller units.
 * @param temps the temps input
 * @param base the base input
 * @return the calculation result
 */
fun hddHourly(temps: FloatArray, base: Float): Float =
    JavaEnergyBasic.hddHourly(temps, base)

/**
 * Calls the C cdd_hourly calculation in caller units.
 * @param temps the temps input
 * @param base the base input
 * @return the calculation result
 */
fun cddHourly(temps: DoubleArray, base: Double): Double =
    JavaEnergyBasic.cddHourly(temps, base)

/**
 * Calls the C cdd_hourly calculation in caller units.
 * @param temps the temps input
 * @param base the base input
 * @return the calculation result
 */
fun cddHourly(temps: FloatArray, base: Float): Float =
    JavaEnergyBasic.cddHourly(temps, base)

/**
 * Calls the C degree_day_sum calculation in caller units.
 * @param days the days input
 * @param base the base input
 * @param kind the kind input
 * @param method the method input
 * @return the calculation result
 */
fun degreeDaySum(days: DoubleArray, base: Double, kind: Int, method: Int): Double =
    JavaEnergyBasic.degreeDaySum(days, base, kind, method)

/**
 * Calls the C degree_day_sum calculation in caller units.
 * @param days the days input
 * @param base the base input
 * @param kind the kind input
 * @param method the method input
 * @return the calculation result
 */
fun degreeDaySum(days: FloatArray, base: Float, kind: Int, method: Int): Float =
    JavaEnergyBasic.degreeDaySum(days, base, kind, method)

/**
 * Calls the C hdd_mean calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddMean(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.hddMean(tMin, tMax, base)

/**
 * Calls the C hdd_mean calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddMean(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.hddMean(tMin, tMax, base)

/**
 * Calls the C cdd_mean calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddMean(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.cddMean(tMin, tMax, base)

/**
 * Calls the C cdd_mean calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddMean(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.cddMean(tMin, tMax, base)

/**
 * Calls the C hdd_met_office calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddMetOffice(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.hddMetOffice(tMin, tMax, base)

/**
 * Calls the C hdd_met_office calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddMetOffice(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.hddMetOffice(tMin, tMax, base)

/**
 * Calls the C cdd_met_office calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddMetOffice(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.cddMetOffice(tMin, tMax, base)

/**
 * Calls the C cdd_met_office calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddMetOffice(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.cddMetOffice(tMin, tMax, base)

/**
 * Calls the C hdd_single_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddSingleSine(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.hddSingleSine(tMin, tMax, base)

/**
 * Calls the C hdd_single_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddSingleSine(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.hddSingleSine(tMin, tMax, base)

/**
 * Calls the C cdd_single_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddSingleSine(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.cddSingleSine(tMin, tMax, base)

/**
 * Calls the C cdd_single_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddSingleSine(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.cddSingleSine(tMin, tMax, base)

/**
 * Calls the C hdd_double_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun hddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double): Double =
    JavaEnergyBasic.hddDoubleSine(tMin, tMax, tMinNext, base)

/**
 * Calls the C hdd_double_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun hddDoubleSine(tMin: Float, tMax: Float, tMinNext: Float, base: Float): Float =
    JavaEnergyBasic.hddDoubleSine(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_double_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun cddDoubleSine(tMin: Double, tMax: Double, tMinNext: Double, base: Double): Double =
    JavaEnergyBasic.cddDoubleSine(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_double_sine calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun cddDoubleSine(tMin: Float, tMax: Float, tMinNext: Float, base: Float): Float =
    JavaEnergyBasic.cddDoubleSine(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_single_sine_horizontal calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddSingleSineHorizontal(tMin: Double, tMax: Double, base: Double, upper: Double): Double =
    JavaEnergyBasic.cddSingleSineHorizontal(tMin, tMax, base, upper)

/**
 * Calls the C cdd_single_sine_horizontal calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddSingleSineHorizontal(tMin: Float, tMax: Float, base: Float, upper: Float): Float =
    JavaEnergyBasic.cddSingleSineHorizontal(tMin, tMax, base, upper)

/**
 * Calls the C cdd_single_sine_vertical calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddSingleSineVertical(tMin: Double, tMax: Double, base: Double, upper: Double): Double =
    JavaEnergyBasic.cddSingleSineVertical(tMin, tMax, base, upper)

/**
 * Calls the C cdd_single_sine_vertical calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddSingleSineVertical(tMin: Float, tMax: Float, base: Float, upper: Float): Float =
    JavaEnergyBasic.cddSingleSineVertical(tMin, tMax, base, upper)

/**
 * Calls the C cdd_double_sine_horizontal calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddDoubleSineHorizontal(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double): Double =
    JavaEnergyBasic.cddDoubleSineHorizontal(tMin, tMax, tMinNext, base, upper)

/**
 * Calls the C cdd_double_sine_horizontal calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddDoubleSineHorizontal(tMin: Float, tMax: Float, tMinNext: Float, base: Float, upper: Float): Float =
    JavaEnergyBasic.cddDoubleSineHorizontal(tMin, tMax, tMinNext, base, upper)

/**
 * Calls the C cdd_double_sine_vertical calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddDoubleSineVertical(tMin: Double, tMax: Double, tMinNext: Double, base: Double, upper: Double): Double =
    JavaEnergyBasic.cddDoubleSineVertical(tMin, tMax, tMinNext, base, upper)

/**
 * Calls the C cdd_double_sine_vertical calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @param upper the upper input
 * @return the calculation result
 */
fun cddDoubleSineVertical(tMin: Float, tMax: Float, tMinNext: Float, base: Float, upper: Float): Float =
    JavaEnergyBasic.cddDoubleSineVertical(tMin, tMax, tMinNext, base, upper)

/**
 * Calls the C hdd_monthly_erbs calculation in caller units.
 * @param tMean the tMean input
 * @param sigma the sigma input
 * @param base the base input
 * @param days the days input
 * @return the calculation result
 */
fun hddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double): Double =
    JavaEnergyBasic.hddMonthlyErbs(tMean, sigma, base, days)

/**
 * Calls the C hdd_monthly_erbs calculation in caller units.
 * @param tMean the tMean input
 * @param sigma the sigma input
 * @param base the base input
 * @param days the days input
 * @return the calculation result
 */
fun hddMonthlyErbs(tMean: Float, sigma: Float, base: Float, days: Float): Float =
    JavaEnergyBasic.hddMonthlyErbs(tMean, sigma, base, days)

/**
 * Calls the C cdd_monthly_erbs calculation in caller units.
 * @param tMean the tMean input
 * @param sigma the sigma input
 * @param base the base input
 * @param days the days input
 * @return the calculation result
 */
fun cddMonthlyErbs(tMean: Double, sigma: Double, base: Double, days: Double): Double =
    JavaEnergyBasic.cddMonthlyErbs(tMean, sigma, base, days)

/**
 * Calls the C cdd_monthly_erbs calculation in caller units.
 * @param tMean the tMean input
 * @param sigma the sigma input
 * @param base the base input
 * @param days the days input
 * @return the calculation result
 */
fun cddMonthlyErbs(tMean: Float, sigma: Float, base: Float, days: Float): Float =
    JavaEnergyBasic.cddMonthlyErbs(tMean, sigma, base, days)

/**
 * Calls the C balance_point calculation in caller units.
 * @param tSet the tSet input
 * @param gains the gains input
 * @param ua the ua input
 * @return the calculation result
 */
fun balancePoint(tSet: Double, gains: Double, ua: Double): Double =
    JavaEnergyBasic.balancePoint(tSet, gains, ua)

/**
 * Calls the C balance_point calculation in caller units.
 * @param tSet the tSet input
 * @param gains the gains input
 * @param ua the ua input
 * @return the calculation result
 */
fun balancePoint(tSet: Float, gains: Float, ua: Float): Float =
    JavaEnergyBasic.balancePoint(tSet, gains, ua)

/**
 * Calls the C degree_day_energy calculation in caller units.
 * @param ua the ua input
 * @param degreeDays the degreeDays input
 * @param efficiency the efficiency input
 * @return the calculation result
 */
fun degreeDayEnergy(ua: Double, degreeDays: Double, efficiency: Double): Double =
    JavaEnergyBasic.degreeDayEnergy(ua, degreeDays, efficiency)

/**
 * Calls the C degree_day_energy calculation in caller units.
 * @param ua the ua input
 * @param degreeDays the degreeDays input
 * @param efficiency the efficiency input
 * @return the calculation result
 */
fun degreeDayEnergy(ua: Float, degreeDays: Float, efficiency: Float): Float =
    JavaEnergyBasic.degreeDayEnergy(ua, degreeDays, efficiency)

/**
 * Calls the C ua_from_energy calculation in caller units.
 * @param energy the energy input
 * @param degreeDays the degreeDays input
 * @param efficiency the efficiency input
 * @return the calculation result
 */
fun uaFromEnergy(energy: Double, degreeDays: Double, efficiency: Double): Double =
    JavaEnergyBasic.uaFromEnergy(energy, degreeDays, efficiency)

/**
 * Calls the C ua_from_energy calculation in caller units.
 * @param energy the energy input
 * @param degreeDays the degreeDays input
 * @param efficiency the efficiency input
 * @return the calculation result
 */
fun uaFromEnergy(energy: Float, degreeDays: Float, efficiency: Float): Float =
    JavaEnergyBasic.uaFromEnergy(energy, degreeDays, efficiency)

/**
 * Calls the C rc1_time_constant calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @return the calculation result
 */
fun rc1TimeConstant(r: Double, c: Double): Double =
    JavaEnergyBasic.rc1TimeConstant(r, c)

/**
 * Calls the C rc1_time_constant calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @return the calculation result
 */
fun rc1TimeConstant(r: Float, c: Float): Float =
    JavaEnergyBasic.rc1TimeConstant(r, c)

/**
 * Calls the C rc1_steady calculation in caller units.
 * @param r the r input
 * @param tOut the tOut input
 * @param q the q input
 * @return the calculation result
 */
fun rc1Steady(r: Double, tOut: Double, q: Double): Double =
    JavaEnergyBasic.rc1Steady(r, tOut, q)

/**
 * Calls the C rc1_steady calculation in caller units.
 * @param r the r input
 * @param tOut the tOut input
 * @param q the q input
 * @return the calculation result
 */
fun rc1Steady(r: Float, tOut: Float, q: Float): Float =
    JavaEnergyBasic.rc1Steady(r, tOut, q)

/**
 * Calls the C rc1_step calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param q the q input
 * @return the calculation result
 */
fun rc1Step(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, q: Double): Double =
    JavaEnergyBasic.rc1Step(r, c, dt, t0, tOut, q)

/**
 * Calls the C rc1_step calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param q the q input
 * @return the calculation result
 */
fun rc1Step(r: Float, c: Float, dt: Float, t0: Float, tOut: Float, q: Float): Float =
    JavaEnergyBasic.rc1Step(r, c, dt, t0, tOut, q)

/**
 * Calls the C rc1_heat_for_setpoint calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param tSet the tSet input
 * @return the calculation result
 */
fun rc1HeatForSetpoint(r: Double, c: Double, dt: Double, t0: Double, tOut: Double, tSet: Double): Double =
    JavaEnergyBasic.rc1HeatForSetpoint(r, c, dt, t0, tOut, tSet)

/**
 * Calls the C rc1_heat_for_setpoint calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param tSet the tSet input
 * @return the calculation result
 */
fun rc1HeatForSetpoint(r: Float, c: Float, dt: Float, t0: Float, tOut: Float, tSet: Float): Float =
    JavaEnergyBasic.rc1HeatForSetpoint(r, c, dt, t0, tOut, tSet)

/**
 * Calls the C sherman_grimsrud_flow calculation in caller units.
 * @param ela the ela input
 * @param dt the dt input
 * @param wind the wind input
 * @param cStack the cStack input
 * @param cWind the cWind input
 * @return the calculation result
 */
fun shermanGrimsrudFlow(ela: Double, dt: Double, wind: Double, cStack: Double, cWind: Double): Double =
    JavaEnergyBasic.shermanGrimsrudFlow(ela, dt, wind, cStack, cWind)

/**
 * Calls the C sherman_grimsrud_flow calculation in caller units.
 * @param ela the ela input
 * @param dt the dt input
 * @param wind the wind input
 * @param cStack the cStack input
 * @param cWind the cWind input
 * @return the calculation result
 */
fun shermanGrimsrudFlow(ela: Float, dt: Float, wind: Float, cStack: Float, cWind: Float): Float =
    JavaEnergyBasic.shermanGrimsrudFlow(ela, dt, wind, cStack, cWind)

/**
 * Calls the C enhanced_flow calculation in caller units.
 * @param c the c input
 * @param n the n input
 * @param dt the dt input
 * @param wind the wind input
 * @param cStack the cStack input
 * @param cWind the cWind input
 * @param shelter the shelter input
 * @return the calculation result
 */
fun enhancedFlow(c: Double, n: Double, dt: Double, wind: Double, cStack: Double, cWind: Double, shelter: Double): Double =
    JavaEnergyBasic.enhancedFlow(c, n, dt, wind, cStack, cWind, shelter)

/**
 * Calls the C enhanced_flow calculation in caller units.
 * @param c the c input
 * @param n the n input
 * @param dt the dt input
 * @param wind the wind input
 * @param cStack the cStack input
 * @param cWind the cWind input
 * @param shelter the shelter input
 * @return the calculation result
 */
fun enhancedFlow(c: Float, n: Float, dt: Float, wind: Float, cStack: Float, cWind: Float, shelter: Float): Float =
    JavaEnergyBasic.enhancedFlow(c, n, dt, wind, cStack, cWind, shelter)

/**
 * Calls the C air_changes_per_hour calculation in caller units.
 * @param flow the flow input
 * @param volume the volume input
 * @return the calculation result
 */
fun airChangesPerHour(flow: Double, volume: Double): Double =
    JavaEnergyBasic.airChangesPerHour(flow, volume)

/**
 * Calls the C air_changes_per_hour calculation in caller units.
 * @param flow the flow input
 * @param volume the volume input
 * @return the calculation result
 */
fun airChangesPerHour(flow: Float, volume: Float): Float =
    JavaEnergyBasic.airChangesPerHour(flow, volume)

/**
 * Calls the C stack_pressure calculation in caller units.
 * @param rhoOut the rhoOut input
 * @param g the g input
 * @param height the height input
 * @param tIn the tIn input
 * @param tOut the tOut input
 * @return the calculation result
 */
fun stackPressure(rhoOut: Double, g: Double, height: Double, tIn: Double, tOut: Double): Double =
    JavaEnergyBasic.stackPressure(rhoOut, g, height, tIn, tOut)

/**
 * Calls the C stack_pressure calculation in caller units.
 * @param rhoOut the rhoOut input
 * @param g the g input
 * @param height the height input
 * @param tIn the tIn input
 * @param tOut the tOut input
 * @return the calculation result
 */
fun stackPressure(rhoOut: Float, g: Float, height: Float, tIn: Float, tOut: Float): Float =
    JavaEnergyBasic.stackPressure(rhoOut, g, height, tIn, tOut)

/**
 * Calls the C wind_pressure calculation in caller units.
 * @param rho the rho input
 * @param cp the cp input
 * @param speed the speed input
 * @return the calculation result
 */
fun windPressure(rho: Double, cp: Double, speed: Double): Double =
    JavaEnergyBasic.windPressure(rho, cp, speed)

/**
 * Calls the C wind_pressure calculation in caller units.
 * @param rho the rho input
 * @param cp the cp input
 * @param speed the speed input
 * @return the calculation result
 */
fun windPressure(rho: Float, cp: Float, speed: Float): Float =
    JavaEnergyBasic.windPressure(rho, cp, speed)

/**
 * Calls the C power_law_flow calculation in caller units.
 * @param c the c input
 * @param n the n input
 * @param dp the dp input
 * @return the calculation result
 */
fun powerLawFlow(c: Double, n: Double, dp: Double): Double =
    JavaEnergyBasic.powerLawFlow(c, n, dp)

/**
 * Calls the C power_law_flow calculation in caller units.
 * @param c the c input
 * @param n the n input
 * @param dp the dp input
 * @return the calculation result
 */
fun powerLawFlow(c: Float, n: Float, dp: Float): Float =
    JavaEnergyBasic.powerLawFlow(c, n, dp)

/**
 * Calls the C leakage_area calculation in caller units.
 * @param c the c input
 * @param n the n input
 * @param dpRef the dpRef input
 * @param rho the rho input
 * @param cd the cd input
 * @return the calculation result
 */
fun leakageArea(c: Double, n: Double, dpRef: Double, rho: Double, cd: Double): Double =
    JavaEnergyBasic.leakageArea(c, n, dpRef, rho, cd)

/**
 * Calls the C leakage_area calculation in caller units.
 * @param c the c input
 * @param n the n input
 * @param dpRef the dpRef input
 * @param rho the rho input
 * @param cd the cd input
 * @return the calculation result
 */
fun leakageArea(c: Float, n: Float, dpRef: Float, rho: Float, cd: Float): Float =
    JavaEnergyBasic.leakageArea(c, n, dpRef, rho, cd)

/**
 * Calls the C superpose_flows calculation in caller units.
 * @param qStack the qStack input
 * @param qWind the qWind input
 * @param n the n input
 * @param b the b input
 * @return the calculation result
 */
fun superposeFlows(qStack: Double, qWind: Double, n: Double, b: Double): Double =
    JavaEnergyBasic.superposeFlows(qStack, qWind, n, b)

/**
 * Calls the C superpose_flows calculation in caller units.
 * @param qStack the qStack input
 * @param qWind the qWind input
 * @param n the n input
 * @param b the b input
 * @return the calculation result
 */
fun superposeFlows(qStack: Float, qWind: Float, n: Float, b: Float): Float =
    JavaEnergyBasic.superposeFlows(qStack, qWind, n, b)

/**
 * Calls the C hdd_single_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddSingleTriangle(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.hddSingleTriangle(tMin, tMax, base)

/**
 * Calls the C hdd_single_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun hddSingleTriangle(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.hddSingleTriangle(tMin, tMax, base)

/**
 * Calls the C hdd_double_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun hddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double): Double =
    JavaEnergyBasic.hddDoubleTriangle(tMin, tMax, tMinNext, base)

/**
 * Calls the C hdd_double_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun hddDoubleTriangle(tMin: Float, tMax: Float, tMinNext: Float, base: Float): Float =
    JavaEnergyBasic.hddDoubleTriangle(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_single_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddSingleTriangle(tMin: Double, tMax: Double, base: Double): Double =
    JavaEnergyBasic.cddSingleTriangle(tMin, tMax, base)

/**
 * Calls the C cdd_single_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param base the base input
 * @return the calculation result
 */
fun cddSingleTriangle(tMin: Float, tMax: Float, base: Float): Float =
    JavaEnergyBasic.cddSingleTriangle(tMin, tMax, base)

/**
 * Calls the C cdd_double_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun cddDoubleTriangle(tMin: Double, tMax: Double, tMinNext: Double, base: Double): Double =
    JavaEnergyBasic.cddDoubleTriangle(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_double_triangle calculation in caller units.
 * @param tMin the tMin input
 * @param tMax the tMax input
 * @param tMinNext the tMinNext input
 * @param base the base input
 * @return the calculation result
 */
fun cddDoubleTriangle(tMin: Float, tMax: Float, tMinNext: Float, base: Float): Float =
    JavaEnergyBasic.cddDoubleTriangle(tMin, tMax, tMinNext, base)

/**
 * Calls the C ach_from_decay calculation in caller units.
 * @param c0 the c0 input
 * @param c1 the c1 input
 * @param cOut the cOut input
 * @param dt the dt input
 * @return the calculation result
 */
fun achFromDecay(c0: Double, c1: Double, cOut: Double, dt: Double): Double =
    JavaEnergyBasic.achFromDecay(c0, c1, cOut, dt)

/**
 * Calls the C ach_from_decay calculation in caller units.
 * @param c0 the c0 input
 * @param c1 the c1 input
 * @param cOut the cOut input
 * @param dt the dt input
 * @return the calculation result
 */
fun achFromDecay(c0: Float, c1: Float, cOut: Float, dt: Float): Float =
    JavaEnergyBasic.achFromDecay(c0, c1, cOut, dt)

/**
 * Calls the C ach_from_constant_injection calculation in caller units.
 * @param rate the rate input
 * @param conc the conc input
 * @param cOut the cOut input
 * @param volume the volume input
 * @return the calculation result
 */
fun achFromConstantInjection(rate: Double, conc: Double, cOut: Double, volume: Double): Double =
    JavaEnergyBasic.achFromConstantInjection(rate, conc, cOut, volume)

/**
 * Calls the C ach_from_constant_injection calculation in caller units.
 * @param rate the rate input
 * @param conc the conc input
 * @param cOut the cOut input
 * @param volume the volume input
 * @return the calculation result
 */
fun achFromConstantInjection(rate: Float, conc: Float, cOut: Float, volume: Float): Float =
    JavaEnergyBasic.achFromConstantInjection(rate, conc, cOut, volume)

/**
 * Calls the C hdd_monthly_hitchin calculation in caller units.
 * @param tMean the tMean input
 * @param base the base input
 * @param k the k input
 * @param days the days input
 * @return the calculation result
 */
fun hddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double): Double =
    JavaEnergyBasic.hddMonthlyHitchin(tMean, base, k, days)

/**
 * Calls the C hdd_monthly_hitchin calculation in caller units.
 * @param tMean the tMean input
 * @param base the base input
 * @param k the k input
 * @param days the days input
 * @return the calculation result
 */
fun hddMonthlyHitchin(tMean: Float, base: Float, k: Float, days: Float): Float =
    JavaEnergyBasic.hddMonthlyHitchin(tMean, base, k, days)

/**
 * Calls the C cdd_monthly_hitchin calculation in caller units.
 * @param tMean the tMean input
 * @param base the base input
 * @param k the k input
 * @param days the days input
 * @return the calculation result
 */
fun cddMonthlyHitchin(tMean: Double, base: Double, k: Double, days: Double): Double =
    JavaEnergyBasic.cddMonthlyHitchin(tMean, base, k, days)

/**
 * Calls the C cdd_monthly_hitchin calculation in caller units.
 * @param tMean the tMean input
 * @param base the base input
 * @param k the k input
 * @param days the days input
 * @return the calculation result
 */
fun cddMonthlyHitchin(tMean: Float, base: Float, k: Float, days: Float): Float =
    JavaEnergyBasic.cddMonthlyHitchin(tMean, base, k, days)

/**
 * Calls the C iso13790_5r1c_step_cn calculation in caller units.
 * @param building the building input
 * @param dt the dt input
 * @param mass the mass input
 * @param input the input input
 * @return the calculation result
 */
fun iso137905r1cStepCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput): FiveROneCState =
    JavaEnergyBasic.iso137905r1cStepCn(building, dt, mass, input)

/**
 * Calls the C iso13790_5r1c_step_cn calculation in caller units.
 * @param building the building input
 * @param dt the dt input
 * @param mass the mass input
 * @param input the input input
 * @return the calculation result
 */
fun iso137905r1cStepCn(building: FiveROneCF32, dt: Float, mass: Float, input: FiveROneCInputF32): FiveROneCStateF32 =
    JavaEnergyBasic.iso137905r1cStepCn(building, dt, mass, input)

/**
 * Calls the C iso13790_5r1c_step_exact calculation in caller units.
 * @param building the building input
 * @param dt the dt input
 * @param mass the mass input
 * @param input the input input
 * @return the calculation result
 */
fun iso137905r1cStepExact(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput): FiveROneCState =
    JavaEnergyBasic.iso137905r1cStepExact(building, dt, mass, input)

/**
 * Calls the C iso13790_5r1c_step_exact calculation in caller units.
 * @param building the building input
 * @param dt the dt input
 * @param mass the mass input
 * @param input the input input
 * @return the calculation result
 */
fun iso137905r1cStepExact(building: FiveROneCF32, dt: Float, mass: Float, input: FiveROneCInputF32): FiveROneCStateF32 =
    JavaEnergyBasic.iso137905r1cStepExact(building, dt, mass, input)

/**
 * Calls the C iso13790_5r1c_demand_cn calculation in caller units.
 * @param building the building input
 * @param dt the dt input
 * @param mass the mass input
 * @param input the input input
 * @param setAir the setAir input
 * @return the calculation result
 */
fun iso137905r1cDemandCn(building: FiveROneC, dt: Double, mass: Double, input: FiveROneCInput, setAir: Double): Double =
    JavaEnergyBasic.iso137905r1cDemandCn(building, dt, mass, input, setAir)

/**
 * Calls the C iso13790_5r1c_demand_cn calculation in caller units.
 * @param building the building input
 * @param dt the dt input
 * @param mass the mass input
 * @param input the input input
 * @param setAir the setAir input
 * @return the calculation result
 */
fun iso137905r1cDemandCn(building: FiveROneCF32, dt: Float, mass: Float, input: FiveROneCInputF32, setAir: Float): Float =
    JavaEnergyBasic.iso137905r1cDemandCn(building, dt, mass, input, setAir)

/**
 * Calls the C iso13790_gain_split calculation in caller units.
 * @param phiInt the phiInt input
 * @param phiSol the phiSol input
 * @param airFraction the airFraction input
 * @param aM the aM input
 * @param aT the aT input
 * @param hW the hW input
 * @param hSurface the hSurface input
 * @param out the out input
 */
fun iso13790GainSplit(phiInt: Double, phiSol: Double, airFraction: Double, aM: Double, aT: Double, hW: Double, hSurface: Double, out: DoubleArray): Unit =
    JavaEnergyBasic.iso13790GainSplit(phiInt, phiSol, airFraction, aM, aT, hW, hSurface, out)

/**
 * Calls the C iso13790_gain_split calculation in caller units.
 * @param phiInt the phiInt input
 * @param phiSol the phiSol input
 * @param airFraction the airFraction input
 * @param aM the aM input
 * @param aT the aT input
 * @param hW the hW input
 * @param hSurface the hSurface input
 * @param out the out input
 */
fun iso13790GainSplit(phiInt: Float, phiSol: Float, airFraction: Float, aM: Float, aT: Float, hW: Float, hSurface: Float, out: FloatArray): Unit =
    JavaEnergyBasic.iso13790GainSplit(phiInt, phiSol, airFraction, aM, aT, hW, hSurface, out)

/**
 * Calls the C heating_energy_year calculation in caller units.
 * @param meanTemperatures the meanTemperatures input, 12 monthly means
 * @param dailySigmas the dailySigmas input, 12 values
 * @param leapYear true for a leap year
 * @param tSet the tSet input
 * @param gains the gains input
 * @param ua the ua input
 * @param efficiency the efficiency input
 * @param out the out input, 29 values in header field order
 */
fun heatingEnergyYear(meanTemperatures: DoubleArray, dailySigmas: DoubleArray, leapYear: Boolean, tSet: Double, gains: Double, ua: Double, efficiency: Double, out: DoubleArray): Unit =
    JavaEnergyBasic.heatingEnergyYear(meanTemperatures, dailySigmas, leapYear, tSet, gains, ua, efficiency, out)

/**
 * Calls the C heating_energy_from_degree_days calculation in caller units.
 * @param degreeDaysYear the degreeDaysYear input
 * @param ua the ua input
 * @param efficiency the efficiency input
 * @param out the out input, heat then energy
 */
fun heatingEnergyFromDegreeDays(degreeDaysYear: Double, ua: Double, efficiency: Double, out: DoubleArray): Unit =
    JavaEnergyBasic.heatingEnergyFromDegreeDays(degreeDaysYear, ua, efficiency, out)

/**
 * Calls the C heating_energy_year calculation in caller units.
 * @param meanTemperatures the meanTemperatures input, 12 monthly means
 * @param dailySigmas the dailySigmas input, 12 values
 * @param leapYear true for a leap year
 * @param tSet the tSet input
 * @param gains the gains input
 * @param ua the ua input
 * @param efficiency the efficiency input
 * @param out the out input, 29 values in header field order
 */
fun heatingEnergyYear(meanTemperatures: FloatArray, dailySigmas: FloatArray, leapYear: Boolean, tSet: Float, gains: Float, ua: Float, efficiency: Float, out: FloatArray): Unit =
    JavaEnergyBasic.heatingEnergyYear(meanTemperatures, dailySigmas, leapYear, tSet, gains, ua, efficiency, out)

/**
 * Calls the C heating_energy_from_degree_days calculation in caller units.
 * @param degreeDaysYear the degreeDaysYear input
 * @param ua the ua input
 * @param efficiency the efficiency input
 * @param out the out input, heat then energy
 */
fun heatingEnergyFromDegreeDays(degreeDaysYear: Float, ua: Float, efficiency: Float, out: FloatArray): Unit =
    JavaEnergyBasic.heatingEnergyFromDegreeDays(degreeDaysYear, ua, efficiency, out)

/**
 * Calls the C rc_network_steady calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param tOut the tOut input
 * @param heat the heat input
 * @param out the out input
 */
fun rcNetworkSteady(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.rcNetworkSteady(capacitance, gOut, g, tOut, heat, out)

/**
 * Calls the C rc_network_steady calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param tOut the tOut input
 * @param heat the heat input
 * @param out the out input
 */
fun rcNetworkSteady(capacitance: FloatArray, gOut: FloatArray, g: FloatArray, tOut: Float, heat: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.rcNetworkSteady(capacitance, gOut, g, tOut, heat, out)

/**
 * Calls the C rc_network_time_constants calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param out the out input
 */
fun rcNetworkTimeConstants(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.rcNetworkTimeConstants(capacitance, gOut, g, out)

/**
 * Calls the C rc_network_time_constants calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param out the out input
 */
fun rcNetworkTimeConstants(capacitance: FloatArray, gOut: FloatArray, g: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.rcNetworkTimeConstants(capacitance, gOut, g, out)

/**
 * Calls the C rc_network_step_exact calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param heat the heat input
 * @param out the out input
 */
fun rcNetworkStepExact(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, dt: Double, state: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.rcNetworkStepExact(capacitance, gOut, g, dt, state, tOut, heat, out)

/**
 * Calls the C rc_network_step_exact calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param heat the heat input
 * @param out the out input
 */
fun rcNetworkStepExact(capacitance: FloatArray, gOut: FloatArray, g: FloatArray, dt: Float, state: FloatArray, tOut: Float, heat: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.rcNetworkStepExact(capacitance, gOut, g, dt, state, tOut, heat, out)

/**
 * Calls the C rc_network_step_cn calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param heat the heat input
 * @param out the out input
 */
fun rcNetworkStepCn(capacitance: DoubleArray, gOut: DoubleArray, g: DoubleArray, dt: Double, state: DoubleArray, tOut: Double, heat: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.rcNetworkStepCn(capacitance, gOut, g, dt, state, tOut, heat, out)

/**
 * Calls the C rc_network_step_cn calculation in caller units.
 * @param capacitance the capacitance input
 * @param gOut the gOut input
 * @param g the g input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param heat the heat input
 * @param out the out input
 */
fun rcNetworkStepCn(capacitance: FloatArray, gOut: FloatArray, g: FloatArray, dt: Float, state: FloatArray, tOut: Float, heat: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.rcNetworkStepCn(capacitance, gOut, g, dt, state, tOut, heat, out)

/**
 * Calls the C wind_speed_power_law calculation in caller units.
 * @param speedRef the speedRef input
 * @param zRef the zRef input
 * @param z the z input
 * @param alpha the alpha input
 * @return the calculation result
 */
fun windSpeedPowerLaw(speedRef: Double, zRef: Double, z: Double, alpha: Double): Double =
    JavaEnergyBasic.windSpeedPowerLaw(speedRef, zRef, z, alpha)

/**
 * Calls the C wind_speed_power_law calculation in caller units.
 * @param speedRef the speedRef input
 * @param zRef the zRef input
 * @param z the z input
 * @param alpha the alpha input
 * @return the calculation result
 */
fun windSpeedPowerLaw(speedRef: Float, zRef: Float, z: Float, alpha: Float): Float =
    JavaEnergyBasic.windSpeedPowerLaw(speedRef, zRef, z, alpha)

/**
 * Calls the C wind_speed_log_law calculation in caller units.
 * @param speedRef the speedRef input
 * @param zRef the zRef input
 * @param z the z input
 * @param z0 the z0 input
 * @return the calculation result
 */
fun windSpeedLogLaw(speedRef: Double, zRef: Double, z: Double, z0: Double): Double =
    JavaEnergyBasic.windSpeedLogLaw(speedRef, zRef, z, z0)

/**
 * Calls the C wind_speed_log_law calculation in caller units.
 * @param speedRef the speedRef input
 * @param zRef the zRef input
 * @param z the z input
 * @param z0 the z0 input
 * @return the calculation result
 */
fun windSpeedLogLaw(speedRef: Float, zRef: Float, z: Float, z0: Float): Float =
    JavaEnergyBasic.windSpeedLogLaw(speedRef, zRef, z, z0)

/**
 * Calls the C wind_speed_site calculation in caller units.
 * @param speedMet the speedMet input
 * @param zMet the zMet input
 * @param alphaMet the alphaMet input
 * @param deltaMet the deltaMet input
 * @param z the z input
 * @param alpha the alpha input
 * @param delta the delta input
 * @return the calculation result
 */
fun windSpeedSite(speedMet: Double, zMet: Double, alphaMet: Double, deltaMet: Double, z: Double, alpha: Double, delta: Double): Double =
    JavaEnergyBasic.windSpeedSite(speedMet, zMet, alphaMet, deltaMet, z, alpha, delta)

/**
 * Calls the C wind_speed_site calculation in caller units.
 * @param speedMet the speedMet input
 * @param zMet the zMet input
 * @param alphaMet the alphaMet input
 * @param deltaMet the deltaMet input
 * @param z the z input
 * @param alpha the alpha input
 * @param delta the delta input
 * @return the calculation result
 */
fun windSpeedSite(speedMet: Float, zMet: Float, alphaMet: Float, deltaMet: Float, z: Float, alpha: Float, delta: Float): Float =
    JavaEnergyBasic.windSpeedSite(speedMet, zMet, alphaMet, deltaMet, z, alpha, delta)

/**
 * Calls the C wind_pressure_at_height calculation in caller units.
 * @param rho the rho input
 * @param cp the cp input
 * @param speedRef the speedRef input
 * @param zRef the zRef input
 * @param z the z input
 * @param alpha the alpha input
 * @return the calculation result
 */
fun windPressureAtHeight(rho: Double, cp: Double, speedRef: Double, zRef: Double, z: Double, alpha: Double): Double =
    JavaEnergyBasic.windPressureAtHeight(rho, cp, speedRef, zRef, z, alpha)

/**
 * Calls the C wind_pressure_at_height calculation in caller units.
 * @param rho the rho input
 * @param cp the cp input
 * @param speedRef the speedRef input
 * @param zRef the zRef input
 * @param z the z input
 * @param alpha the alpha input
 * @return the calculation result
 */
fun windPressureAtHeight(rho: Float, cp: Float, speedRef: Float, zRef: Float, z: Float, alpha: Float): Float =
    JavaEnergyBasic.windPressureAtHeight(rho, cp, speedRef, zRef, z, alpha)

/**
 * Calls the C neutral_level calculation in caller units.
 * @param leaks the leaks input
 * @param rhoOut the rhoOut input
 * @param g the g input
 * @param tIn the tIn input
 * @param tOut the tOut input
 * @return the calculation result
 */
fun neutralLevel(leaks: DoubleArray, rhoOut: Double, g: Double, tIn: Double, tOut: Double): Double =
    JavaEnergyBasic.neutralLevel(leaks, rhoOut, g, tIn, tOut)

/**
 * Calls the C neutral_level calculation in caller units.
 * @param leaks the leaks input
 * @param rhoOut the rhoOut input
 * @param g the g input
 * @param tIn the tIn input
 * @param tOut the tOut input
 * @return the calculation result
 */
fun neutralLevel(leaks: FloatArray, rhoOut: Float, g: Float, tIn: Float, tOut: Float): Float =
    JavaEnergyBasic.neutralLevel(leaks, rhoOut, g, tIn, tOut)

/**
 * Calls the C degree_days_from_bins calculation in caller units.
 * @param binTemps the binTemps input
 * @param hours the hours input
 * @param base the base input
 * @param kind the kind input
 * @return the calculation result
 */
fun degreeDaysFromBins(binTemps: DoubleArray, hours: DoubleArray, base: Double, kind: Int): Double =
    JavaEnergyBasic.degreeDaysFromBins(binTemps, hours, base, kind)

/**
 * Calls the C degree_days_from_bins calculation in caller units.
 * @param binTemps the binTemps input
 * @param hours the hours input
 * @param base the base input
 * @param kind the kind input
 * @return the calculation result
 */
fun degreeDaysFromBins(binTemps: FloatArray, hours: FloatArray, base: Float, kind: Int): Float =
    JavaEnergyBasic.degreeDaysFromBins(binTemps, hours, base, kind)

/**
 * Calls the C bin_energy calculation in caller units.
 * @param binTemps the binTemps input
 * @param hours the hours input
 * @param ua the ua input
 * @param balance the balance input
 * @param efficiency the efficiency input
 * @return the calculation result
 */
fun binEnergy(binTemps: DoubleArray, hours: DoubleArray, ua: Double, balance: Double, efficiency: Double): Double =
    JavaEnergyBasic.binEnergy(binTemps, hours, ua, balance, efficiency)

/**
 * Calls the C bin_energy calculation in caller units.
 * @param binTemps the binTemps input
 * @param hours the hours input
 * @param ua the ua input
 * @param balance the balance input
 * @param efficiency the efficiency input
 * @return the calculation result
 */
fun binEnergy(binTemps: FloatArray, hours: FloatArray, ua: Float, balance: Float, efficiency: Float): Float =
    JavaEnergyBasic.binEnergy(binTemps, hours, ua, balance, efficiency)

/**
 * Calls the C rc1_simulate calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param q the q input
 * @param out the out input
 */
fun rc1Simulate(r: Double, c: Double, dt: Double, t0: Double, tOut: DoubleArray, q: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.rc1Simulate(r, c, dt, t0, tOut, q, out)

/**
 * Calls the C rc1_simulate calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param q the q input
 * @param out the out input
 */
fun rc1Simulate(r: Float, c: Float, dt: Float, t0: Float, tOut: FloatArray, q: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.rc1Simulate(r, c, dt, t0, tOut, q, out)

/**
 * Calls the C rc1_heat_for_setpoints calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param tSet the tSet input
 * @param out the out input
 */
fun rc1HeatForSetpoints(r: Double, c: Double, dt: Double, t0: Double, tOut: DoubleArray, tSet: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.rc1HeatForSetpoints(r, c, dt, t0, tOut, tSet, out)

/**
 * Calls the C rc1_heat_for_setpoints calculation in caller units.
 * @param r the r input
 * @param c the c input
 * @param dt the dt input
 * @param t0 the t0 input
 * @param tOut the tOut input
 * @param tSet the tSet input
 * @param out the out input
 */
fun rc1HeatForSetpoints(r: Float, c: Float, dt: Float, t0: Float, tOut: FloatArray, tSet: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.rc1HeatForSetpoints(r, c, dt, t0, tOut, tSet, out)

/**
 * Calls the C temperature_bins calculation in caller units.
 * @param temps the temps input
 * @param lowest the lowest input
 * @param width the width input
 * @param out the out input
 */
fun temperatureBins(temps: DoubleArray, lowest: Double, width: Double, out: DoubleArray): Unit =
    JavaEnergyBasic.temperatureBins(temps, lowest, width, out)

/**
 * Calls the C temperature_bins calculation in caller units.
 * @param temps the temps input
 * @param lowest the lowest input
 * @param width the width input
 * @param out the out input
 */
fun temperatureBins(temps: FloatArray, lowest: Float, width: Float, out: FloatArray): Unit =
    JavaEnergyBasic.temperatureBins(temps, lowest, width, out)

/**
 * Calls the C stack_flows calculation in caller units.
 * @param leaks the leaks input
 * @param rhoOut the rhoOut input
 * @param g the g input
 * @param tIn the tIn input
 * @param tOut the tOut input
 * @param out the out input
 * @return the calculation result
 */
fun stackFlows(leaks: DoubleArray, rhoOut: Double, g: Double, tIn: Double, tOut: Double, out: DoubleArray): Double =
    JavaEnergyBasic.stackFlows(leaks, rhoOut, g, tIn, tOut, out)

/**
 * Calls the C stack_flows calculation in caller units.
 * @param leaks the leaks input
 * @param rhoOut the rhoOut input
 * @param g the g input
 * @param tIn the tIn input
 * @param tOut the tOut input
 * @param out the out input
 * @return the calculation result
 */
fun stackFlows(leaks: FloatArray, rhoOut: Float, g: Float, tIn: Float, tOut: Float, out: FloatArray): Float =
    JavaEnergyBasic.stackFlows(leaks, rhoOut, g, tIn, tOut, out)

/**
 * Calls the C two_node_simulate calculation in caller units.
 * @param net the net input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param qAir the qAir input
 * @param qMass the qMass input
 * @param out the out input
 */
fun twoNodeSimulate(net: TwoNode, dt: Double, state: DoubleArray, tOut: DoubleArray, qAir: DoubleArray, qMass: DoubleArray, out: DoubleArray): Unit =
    JavaEnergyBasic.twoNodeSimulate(net, dt, state, tOut, qAir, qMass, out)

/**
 * Calls the C two_node_simulate calculation in caller units.
 * @param net the net input
 * @param dt the dt input
 * @param state the state input
 * @param tOut the tOut input
 * @param qAir the qAir input
 * @param qMass the qMass input
 * @param out the out input
 */
fun twoNodeSimulate(net: TwoNodeF32, dt: Float, state: FloatArray, tOut: FloatArray, qAir: FloatArray, qMass: FloatArray, out: FloatArray): Unit =
    JavaEnergyBasic.twoNodeSimulate(net, dt, state, tOut, qAir, qMass, out)

/**
 * Return the library version.
 * @return the version text
 */
fun version(): String =
    JavaEnergyBasic.version()

/**
 * Decode an error code.
 * @param code C detail code
 * @return the error kind
 */
fun errorKind(code: Int): ErrorKind =
    JavaEnergyBasic.errorKind(code)

/**
 * Decode an error name.
 * @param code C detail code
 * @return the error name
 */
fun errorKindName(code: Int): String =
    JavaEnergyBasic.errorKindName(code)

/**
 * Calls the C hdd_mean propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddMean(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.hddMean(tMin, tMax, base)

/**
 * Calls the C hdd_mean_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddMeanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddMeanPropagate(value, stdDev, corr)

/**
 * Calls the C cdd_mean propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddMean(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.cddMean(tMin, tMax, base)

/**
 * Calls the C cdd_mean_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddMeanPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddMeanPropagate(value, stdDev, corr)

/**
 * Calls the C hdd_met_office propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddMetOffice(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.hddMetOffice(tMin, tMax, base)

/**
 * Calls the C hdd_met_office_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddMetOfficePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddMetOfficePropagate(value, stdDev, corr)

/**
 * Calls the C cdd_met_office propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddMetOffice(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.cddMetOffice(tMin, tMax, base)

/**
 * Calls the C cdd_met_office_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddMetOfficePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddMetOfficePropagate(value, stdDev, corr)

/**
 * Calls the C hdd_single_sine propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddSingleSine(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.hddSingleSine(tMin, tMax, base)

/**
 * Calls the C hdd_single_sine_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddSingleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddSingleSinePropagate(value, stdDev, corr)

/**
 * Calls the C cdd_single_sine propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddSingleSine(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.cddSingleSine(tMin, tMax, base)

/**
 * Calls the C cdd_single_sine_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddSingleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddSingleSinePropagate(value, stdDev, corr)

/**
 * Calls the C hdd_double_sine propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param tMinNext the tMinNext input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddDoubleSine(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.hddDoubleSine(tMin, tMax, tMinNext, base)

/**
 * Calls the C hdd_double_sine_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddDoubleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddDoubleSinePropagate(value, stdDev, corr)

/**
 * Calls the C cdd_double_sine propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param tMinNext the tMinNext input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddDoubleSine(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.cddDoubleSine(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_double_sine_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddDoubleSinePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddDoubleSinePropagate(value, stdDev, corr)

/**
 * Calls the C cdd_single_sine_horizontal propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @param upper the upper input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddSingleSineHorizontal(tMin: Measured, tMax: Measured, base: Measured, upper: Measured): MeasuredResult =
    JavaEnergyBasic.cddSingleSineHorizontal(tMin, tMax, base, upper)

/**
 * Calls the C cdd_single_sine_horizontal_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddSingleSineHorizontalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddSingleSineHorizontalPropagate(value, stdDev, corr)

/**
 * Calls the C cdd_single_sine_vertical propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @param upper the upper input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddSingleSineVertical(tMin: Measured, tMax: Measured, base: Measured, upper: Measured): MeasuredResult =
    JavaEnergyBasic.cddSingleSineVertical(tMin, tMax, base, upper)

/**
 * Calls the C cdd_single_sine_vertical_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddSingleSineVerticalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddSingleSineVerticalPropagate(value, stdDev, corr)

/**
 * Calls the C cdd_double_sine_horizontal propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param tMinNext the tMinNext input with its standard deviation
 * @param base the base input with its standard deviation
 * @param upper the upper input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddDoubleSineHorizontal(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured, upper: Measured): MeasuredResult =
    JavaEnergyBasic.cddDoubleSineHorizontal(tMin, tMax, tMinNext, base, upper)

/**
 * Calls the C cdd_double_sine_horizontal_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddDoubleSineHorizontalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddDoubleSineHorizontalPropagate(value, stdDev, corr)

/**
 * Calls the C cdd_double_sine_vertical propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param tMinNext the tMinNext input with its standard deviation
 * @param base the base input with its standard deviation
 * @param upper the upper input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddDoubleSineVertical(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured, upper: Measured): MeasuredResult =
    JavaEnergyBasic.cddDoubleSineVertical(tMin, tMax, tMinNext, base, upper)

/**
 * Calls the C cdd_double_sine_vertical_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddDoubleSineVerticalPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddDoubleSineVerticalPropagate(value, stdDev, corr)

/**
 * Calls the C hdd_monthly_erbs propagation with one measured input per plain input.
 * @param tMean the tMean input with its standard deviation
 * @param sigma the sigma input with its standard deviation
 * @param base the base input with its standard deviation
 * @param days the days input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddMonthlyErbs(tMean: Measured, sigma: Measured, base: Measured, days: Measured): MeasuredResult =
    JavaEnergyBasic.hddMonthlyErbs(tMean, sigma, base, days)

/**
 * Calls the C hdd_monthly_erbs_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddMonthlyErbsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddMonthlyErbsPropagate(value, stdDev, corr)

/**
 * Calls the C cdd_monthly_erbs propagation with one measured input per plain input.
 * @param tMean the tMean input with its standard deviation
 * @param sigma the sigma input with its standard deviation
 * @param base the base input with its standard deviation
 * @param days the days input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddMonthlyErbs(tMean: Measured, sigma: Measured, base: Measured, days: Measured): MeasuredResult =
    JavaEnergyBasic.cddMonthlyErbs(tMean, sigma, base, days)

/**
 * Calls the C cdd_monthly_erbs_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddMonthlyErbsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddMonthlyErbsPropagate(value, stdDev, corr)

/**
 * Calls the C balance_point propagation with one measured input per plain input.
 * @param tSet the tSet input with its standard deviation
 * @param gains the gains input with its standard deviation
 * @param ua the ua input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun balancePoint(tSet: Measured, gains: Measured, ua: Measured): MeasuredResult =
    JavaEnergyBasic.balancePoint(tSet, gains, ua)

/**
 * Calls the C balance_point_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun balancePointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.balancePointPropagate(value, stdDev, corr)

/**
 * Calls the C degree_day_energy propagation with one measured input per plain input.
 * @param ua the ua input with its standard deviation
 * @param degreeDays the degreeDays input with its standard deviation
 * @param efficiency the efficiency input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun degreeDayEnergy(ua: Measured, degreeDays: Measured, efficiency: Measured): MeasuredResult =
    JavaEnergyBasic.degreeDayEnergy(ua, degreeDays, efficiency)

/**
 * Calls the C degree_day_energy_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun degreeDayEnergyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.degreeDayEnergyPropagate(value, stdDev, corr)

/**
 * Calls the C ua_from_energy propagation with one measured input per plain input.
 * @param energy the energy input with its standard deviation
 * @param degreeDays the degreeDays input with its standard deviation
 * @param efficiency the efficiency input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun uaFromEnergy(energy: Measured, degreeDays: Measured, efficiency: Measured): MeasuredResult =
    JavaEnergyBasic.uaFromEnergy(energy, degreeDays, efficiency)

/**
 * Calls the C ua_from_energy_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun uaFromEnergyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.uaFromEnergyPropagate(value, stdDev, corr)

/**
 * Calls the C rc1_time_constant propagation with one measured input per plain input.
 * @param r the r input with its standard deviation
 * @param c the c input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun rc1TimeConstant(r: Measured, c: Measured): MeasuredResult =
    JavaEnergyBasic.rc1TimeConstant(r, c)

/**
 * Calls the C rc1_time_constant_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun rc1TimeConstantPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.rc1TimeConstantPropagate(value, stdDev, corr)

/**
 * Calls the C rc1_steady propagation with one measured input per plain input.
 * @param r the r input with its standard deviation
 * @param tOut the tOut input with its standard deviation
 * @param q the q input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun rc1Steady(r: Measured, tOut: Measured, q: Measured): MeasuredResult =
    JavaEnergyBasic.rc1Steady(r, tOut, q)

/**
 * Calls the C rc1_steady_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun rc1SteadyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.rc1SteadyPropagate(value, stdDev, corr)

/**
 * Calls the C rc1_step propagation with one measured input per plain input.
 * @param r the r input with its standard deviation
 * @param c the c input with its standard deviation
 * @param dt the dt input with its standard deviation
 * @param t0 the t0 input with its standard deviation
 * @param tOut the tOut input with its standard deviation
 * @param q the q input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun rc1Step(r: Measured, c: Measured, dt: Measured, t0: Measured, tOut: Measured, q: Measured): MeasuredResult =
    JavaEnergyBasic.rc1Step(r, c, dt, t0, tOut, q)

/**
 * Calls the C rc1_step_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun rc1StepPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.rc1StepPropagate(value, stdDev, corr)

/**
 * Calls the C rc1_heat_for_setpoint propagation with one measured input per plain input.
 * @param r the r input with its standard deviation
 * @param c the c input with its standard deviation
 * @param dt the dt input with its standard deviation
 * @param t0 the t0 input with its standard deviation
 * @param tOut the tOut input with its standard deviation
 * @param tSet the tSet input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun rc1HeatForSetpoint(r: Measured, c: Measured, dt: Measured, t0: Measured, tOut: Measured, tSet: Measured): MeasuredResult =
    JavaEnergyBasic.rc1HeatForSetpoint(r, c, dt, t0, tOut, tSet)

/**
 * Calls the C rc1_heat_for_setpoint_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun rc1HeatForSetpointPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.rc1HeatForSetpointPropagate(value, stdDev, corr)

/**
 * Calls the C sherman_grimsrud_flow propagation with one measured input per plain input.
 * @param ela the ela input with its standard deviation
 * @param dt the dt input with its standard deviation
 * @param wind the wind input with its standard deviation
 * @param cStack the cStack input with its standard deviation
 * @param cWind the cWind input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun shermanGrimsrudFlow(ela: Measured, dt: Measured, wind: Measured, cStack: Measured, cWind: Measured): MeasuredResult =
    JavaEnergyBasic.shermanGrimsrudFlow(ela, dt, wind, cStack, cWind)

/**
 * Calls the C sherman_grimsrud_flow_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun shermanGrimsrudFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.shermanGrimsrudFlowPropagate(value, stdDev, corr)

/**
 * Calls the C enhanced_flow propagation with one measured input per plain input.
 * @param c the c input with its standard deviation
 * @param n the n input with its standard deviation
 * @param dt the dt input with its standard deviation
 * @param wind the wind input with its standard deviation
 * @param cStack the cStack input with its standard deviation
 * @param cWind the cWind input with its standard deviation
 * @param shelter the shelter input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun enhancedFlow(c: Measured, n: Measured, dt: Measured, wind: Measured, cStack: Measured, cWind: Measured, shelter: Measured): MeasuredResult =
    JavaEnergyBasic.enhancedFlow(c, n, dt, wind, cStack, cWind, shelter)

/**
 * Calls the C enhanced_flow_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun enhancedFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.enhancedFlowPropagate(value, stdDev, corr)

/**
 * Calls the C air_changes_per_hour propagation with one measured input per plain input.
 * @param flow the flow input with its standard deviation
 * @param volume the volume input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun airChangesPerHour(flow: Measured, volume: Measured): MeasuredResult =
    JavaEnergyBasic.airChangesPerHour(flow, volume)

/**
 * Calls the C air_changes_per_hour_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun airChangesPerHourPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.airChangesPerHourPropagate(value, stdDev, corr)

/**
 * Calls the C stack_pressure propagation with one measured input per plain input.
 * @param rhoOut the rhoOut input with its standard deviation
 * @param g the g input with its standard deviation
 * @param height the height input with its standard deviation
 * @param tIn the tIn input with its standard deviation
 * @param tOut the tOut input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun stackPressure(rhoOut: Measured, g: Measured, height: Measured, tIn: Measured, tOut: Measured): MeasuredResult =
    JavaEnergyBasic.stackPressure(rhoOut, g, height, tIn, tOut)

/**
 * Calls the C stack_pressure_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun stackPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.stackPressurePropagate(value, stdDev, corr)

/**
 * Calls the C wind_pressure propagation with one measured input per plain input.
 * @param rho the rho input with its standard deviation
 * @param cp the cp input with its standard deviation
 * @param speed the speed input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun windPressure(rho: Measured, cp: Measured, speed: Measured): MeasuredResult =
    JavaEnergyBasic.windPressure(rho, cp, speed)

/**
 * Calls the C wind_pressure_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun windPressurePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.windPressurePropagate(value, stdDev, corr)

/**
 * Calls the C power_law_flow propagation with one measured input per plain input.
 * @param c the c input with its standard deviation
 * @param n the n input with its standard deviation
 * @param dp the dp input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun powerLawFlow(c: Measured, n: Measured, dp: Measured): MeasuredResult =
    JavaEnergyBasic.powerLawFlow(c, n, dp)

/**
 * Calls the C power_law_flow_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun powerLawFlowPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.powerLawFlowPropagate(value, stdDev, corr)

/**
 * Calls the C leakage_area propagation with one measured input per plain input.
 * @param c the c input with its standard deviation
 * @param n the n input with its standard deviation
 * @param dpRef the dpRef input with its standard deviation
 * @param rho the rho input with its standard deviation
 * @param cd the cd input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun leakageArea(c: Measured, n: Measured, dpRef: Measured, rho: Measured, cd: Measured): MeasuredResult =
    JavaEnergyBasic.leakageArea(c, n, dpRef, rho, cd)

/**
 * Calls the C leakage_area_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun leakageAreaPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.leakageAreaPropagate(value, stdDev, corr)

/**
 * Calls the C superpose_flows propagation with one measured input per plain input.
 * @param qStack the qStack input with its standard deviation
 * @param qWind the qWind input with its standard deviation
 * @param n the n input with its standard deviation
 * @param b the b input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun superposeFlows(qStack: Measured, qWind: Measured, n: Measured, b: Measured): MeasuredResult =
    JavaEnergyBasic.superposeFlows(qStack, qWind, n, b)

/**
 * Calls the C superpose_flows_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun superposeFlowsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.superposeFlowsPropagate(value, stdDev, corr)

/**
 * Calls the C hdd_single_triangle propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddSingleTriangle(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.hddSingleTriangle(tMin, tMax, base)

/**
 * Calls the C hdd_single_triangle_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddSingleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddSingleTrianglePropagate(value, stdDev, corr)

/**
 * Calls the C hdd_double_triangle propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param tMinNext the tMinNext input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddDoubleTriangle(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.hddDoubleTriangle(tMin, tMax, tMinNext, base)

/**
 * Calls the C hdd_double_triangle_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddDoubleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddDoubleTrianglePropagate(value, stdDev, corr)

/**
 * Calls the C cdd_single_triangle propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddSingleTriangle(tMin: Measured, tMax: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.cddSingleTriangle(tMin, tMax, base)

/**
 * Calls the C cdd_single_triangle_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddSingleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddSingleTrianglePropagate(value, stdDev, corr)

/**
 * Calls the C cdd_double_triangle propagation with one measured input per plain input.
 * @param tMin the tMin input with its standard deviation
 * @param tMax the tMax input with its standard deviation
 * @param tMinNext the tMinNext input with its standard deviation
 * @param base the base input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddDoubleTriangle(tMin: Measured, tMax: Measured, tMinNext: Measured, base: Measured): MeasuredResult =
    JavaEnergyBasic.cddDoubleTriangle(tMin, tMax, tMinNext, base)

/**
 * Calls the C cdd_double_triangle_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddDoubleTrianglePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddDoubleTrianglePropagate(value, stdDev, corr)

/**
 * Calls the C ach_from_decay propagation with one measured input per plain input.
 * @param c0 the c0 input with its standard deviation
 * @param c1 the c1 input with its standard deviation
 * @param cOut the cOut input with its standard deviation
 * @param dt the dt input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun achFromDecay(c0: Measured, c1: Measured, cOut: Measured, dt: Measured): MeasuredResult =
    JavaEnergyBasic.achFromDecay(c0, c1, cOut, dt)

/**
 * Calls the C ach_from_decay_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun achFromDecayPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.achFromDecayPropagate(value, stdDev, corr)

/**
 * Calls the C ach_from_constant_injection propagation with one measured input per plain input.
 * @param rate the rate input with its standard deviation
 * @param conc the conc input with its standard deviation
 * @param cOut the cOut input with its standard deviation
 * @param volume the volume input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun achFromConstantInjection(rate: Measured, conc: Measured, cOut: Measured, volume: Measured): MeasuredResult =
    JavaEnergyBasic.achFromConstantInjection(rate, conc, cOut, volume)

/**
 * Calls the C ach_from_constant_injection_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun achFromConstantInjectionPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.achFromConstantInjectionPropagate(value, stdDev, corr)

/**
 * Calls the C hdd_monthly_hitchin propagation with one measured input per plain input.
 * @param tMean the tMean input with its standard deviation
 * @param base the base input with its standard deviation
 * @param k the k input with its standard deviation
 * @param days the days input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun hddMonthlyHitchin(tMean: Measured, base: Measured, k: Measured, days: Measured): MeasuredResult =
    JavaEnergyBasic.hddMonthlyHitchin(tMean, base, k, days)

/**
 * Calls the C hdd_monthly_hitchin_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun hddMonthlyHitchinPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.hddMonthlyHitchinPropagate(value, stdDev, corr)

/**
 * Calls the C cdd_monthly_hitchin propagation with one measured input per plain input.
 * @param tMean the tMean input with its standard deviation
 * @param base the base input with its standard deviation
 * @param k the k input with its standard deviation
 * @param days the days input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun cddMonthlyHitchin(tMean: Measured, base: Measured, k: Measured, days: Measured): MeasuredResult =
    JavaEnergyBasic.cddMonthlyHitchin(tMean, base, k, days)

/**
 * Calls the C cdd_monthly_hitchin_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun cddMonthlyHitchinPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.cddMonthlyHitchinPropagate(value, stdDev, corr)

/**
 * Calls the C wind_speed_power_law propagation with one measured input per plain input.
 * @param speedRef the speedRef input with its standard deviation
 * @param zRef the zRef input with its standard deviation
 * @param z the z input with its standard deviation
 * @param alpha the alpha input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun windSpeedPowerLaw(speedRef: Measured, zRef: Measured, z: Measured, alpha: Measured): MeasuredResult =
    JavaEnergyBasic.windSpeedPowerLaw(speedRef, zRef, z, alpha)

/**
 * Calls the C wind_speed_power_law_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun windSpeedPowerLawPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.windSpeedPowerLawPropagate(value, stdDev, corr)

/**
 * Calls the C wind_speed_log_law propagation with one measured input per plain input.
 * @param speedRef the speedRef input with its standard deviation
 * @param zRef the zRef input with its standard deviation
 * @param z the z input with its standard deviation
 * @param z0 the z0 input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun windSpeedLogLaw(speedRef: Measured, zRef: Measured, z: Measured, z0: Measured): MeasuredResult =
    JavaEnergyBasic.windSpeedLogLaw(speedRef, zRef, z, z0)

/**
 * Calls the C wind_speed_log_law_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun windSpeedLogLawPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.windSpeedLogLawPropagate(value, stdDev, corr)

/**
 * Calls the C wind_speed_site propagation with one measured input per plain input.
 * @param speedMet the speedMet input with its standard deviation
 * @param zMet the zMet input with its standard deviation
 * @param alphaMet the alphaMet input with its standard deviation
 * @param deltaMet the deltaMet input with its standard deviation
 * @param z the z input with its standard deviation
 * @param alpha the alpha input with its standard deviation
 * @param delta the delta input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun windSpeedSite(speedMet: Measured, zMet: Measured, alphaMet: Measured, deltaMet: Measured, z: Measured, alpha: Measured, delta: Measured): MeasuredResult =
    JavaEnergyBasic.windSpeedSite(speedMet, zMet, alphaMet, deltaMet, z, alpha, delta)

/**
 * Calls the C wind_speed_site_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun windSpeedSitePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.windSpeedSitePropagate(value, stdDev, corr)

/**
 * Calls the C wind_pressure_at_height propagation with one measured input per plain input.
 * @param rho the rho input with its standard deviation
 * @param cp the cp input with its standard deviation
 * @param speedRef the speedRef input with its standard deviation
 * @param zRef the zRef input with its standard deviation
 * @param z the z input with its standard deviation
 * @param alpha the alpha input with its standard deviation
 * @return the result with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun windPressureAtHeight(rho: Measured, cp: Measured, speedRef: Measured, zRef: Measured, z: Measured, alpha: Measured): MeasuredResult =
    JavaEnergyBasic.windPressureAtHeight(rho, cp, speedRef, zRef, z, alpha)

/**
 * Calls the C wind_pressure_at_height_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, one per output with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun windPressureAtHeightPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.windPressureAtHeightPropagate(value, stdDev, corr)

/**
 * Calls the C iso13790_gain_split propagation with one measured input per plain input.
 * @param phiInt the phiInt input with its standard deviation
 * @param phiSol the phiSol input with its standard deviation
 * @param airFraction the airFraction input with its standard deviation
 * @param aM the aM input with its standard deviation
 * @param aT the aT input with its standard deviation
 * @param hW the hW input with its standard deviation
 * @param hSurface the hSurface input with its standard deviation
 * @return the results, in output order with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input or when no output is available
 */
fun iso13790GainSplit(phiInt: Measured, phiSol: Measured, airFraction: Measured, aM: Measured, aT: Measured, hW: Measured, hSurface: Measured): Array<MeasuredResult> =
    JavaEnergyBasic.iso13790GainSplit(phiInt, phiSol, airFraction, aM, aT, hW, hSurface)

/**
 * Calls the C iso13790_gain_split_propagate function with arrays and a correlation matrix.
 * @param value the input values, in plain order
 * @param stdDev the input standard deviations, in plain order
 * @param corr the correlation matrix by row, or null for the identity
 * @return the results, in output order with standard deviation and gradient
 * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available
 */
fun iso13790GainSplitPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<MeasuredResult> =
    JavaEnergyBasic.iso13790GainSplitPropagate(value, stdDev, corr)

/**
 * Calls the C heating_energy_year calculation in caller units.
 * @param meanTemperatures the 12 monthly mean temperatures in degC
 * @param dailySigmas the 12 daily sigmas in K
 * @param leapYear true for a leap year
 * @param tSet the set temperature in degC
 * @param gains the gains in W
 * @param ua the heat loss coefficient in W/K
 * @param efficiency the efficiency
 * @return the heating record of the year
 */
fun heatingEnergyYear(meanTemperatures: DoubleArray, dailySigmas: DoubleArray, leapYear: Boolean, tSet: Double, gains: Double, ua: Double, efficiency: Double): HeatingYear =
    JavaEnergyBasic.heatingEnergyYear(meanTemperatures, dailySigmas, leapYear, tSet, gains, ua, efficiency)

/**
 * Calls the C heating_energy_year_f32 calculation in caller units.
 * @param meanTemperatures the 12 monthly mean temperatures in degC
 * @param dailySigmas the 12 daily sigmas in K
 * @param leapYear true for a leap year
 * @param tSet the set temperature in degC
 * @param gains the gains in W
 * @param ua the heat loss coefficient in W/K
 * @param efficiency the efficiency
 * @return the heating record of the year
 */
fun heatingEnergyYear(meanTemperatures: FloatArray, dailySigmas: FloatArray, leapYear: Boolean, tSet: Float, gains: Float, ua: Float, efficiency: Float): HeatingYearF32 =
    JavaEnergyBasic.heatingEnergyYear(meanTemperatures, dailySigmas, leapYear, tSet, gains, ua, efficiency)

/**
 * Calls the C heating_energy_from_degree_days calculation in caller units.
 * @param degreeDaysYear the degree days of the year in K day
 * @param ua the heat loss coefficient in W/K
 * @param efficiency the efficiency
 * @return heat and energy in kWh
 */
fun heatingEnergyFromDegreeDays(degreeDaysYear: Double, ua: Double, efficiency: Double): HeatingDegreeDays =
    JavaEnergyBasic.heatingEnergyFromDegreeDays(degreeDaysYear, ua, efficiency)

/**
 * Calls the C heating_energy_from_degree_days_f32 calculation in caller units.
 * @param degreeDaysYear the degree days of the year in K day
 * @param ua the heat loss coefficient in W/K
 * @param efficiency the efficiency
 * @return heat and energy in kWh
 */
fun heatingEnergyFromDegreeDays(degreeDaysYear: Float, ua: Float, efficiency: Float): HeatingDegreeDaysF32 =
    JavaEnergyBasic.heatingEnergyFromDegreeDays(degreeDaysYear, ua, efficiency)
