package com.ricemath.energybasic;

import java.lang.foreign.*;

/** Building energy calculations. Keep one consistent set of units in each call.
 * Arrays use the C header's flat record order; output buffers are updated in place.
 * Every call owns a confined arena and releases it before returning.
 */
public final class EnergyBasic {
    private EnergyBasic() {}
    /** C record in header field order.
     * @param cAir the c air value in caller units
     * @param cMass the c mass value in caller units
     * @param gAirOut the g air out value in caller units
     * @param gAirMass the g air mass value in caller units
     * @param gMassOut the g mass out value in caller units
     */
    public record TwoNode(double cAir, double cMass, double gAirOut, double gAirMass, double gMassOut) {}
    /** C record in header field order.
     * @param cAir the c air value in caller units
     * @param cMass the c mass value in caller units
     * @param gAirOut the g air out value in caller units
     * @param gAirMass the g air mass value in caller units
     * @param gMassOut the g mass out value in caller units
     */
    public record TwoNodeF32(float cAir, float cMass, float gAirOut, float gAirMass, float gMassOut) {}
    /** C record in header field order.
     * @param c the c value in caller units
     * @param n the n value in caller units
     * @param rSquared the r squared value in caller units
     */
    public record FitResult(double c, double n, double rSquared) {}
    /** C record in header field order.
     * @param c the c value in caller units
     * @param n the n value in caller units
     * @param rSquared the r squared value in caller units
     */
    public record FitResultF32(float c, float n, float rSquared) {}
    /** C record in header field order.
     * @param hVe the h ve value in caller units
     * @param hIs the h is value in caller units
     * @param hW the h w value in caller units
     * @param hMs the h ms value in caller units
     * @param hEm the h em value in caller units
     * @param cM the c m value in caller units
     */
    public record FiveROneC(double hVe, double hIs, double hW, double hMs, double hEm, double cM) {}
    /** C record in header field order.
     * @param hVe the h ve value in caller units
     * @param hIs the h is value in caller units
     * @param hW the h w value in caller units
     * @param hMs the h ms value in caller units
     * @param hEm the h em value in caller units
     * @param cM the c m value in caller units
     */
    public record FiveROneCF32(float hVe, float hIs, float hW, float hMs, float hEm, float cM) {}
    /** C record in header field order.
     * @param tSup the t sup value in caller units
     * @param tExt the t ext value in caller units
     * @param phiAir the phi air value in caller units
     * @param phiSurface the phi surface value in caller units
     * @param phiMass the phi mass value in caller units
     */
    public record FiveROneCInput(double tSup, double tExt, double phiAir, double phiSurface, double phiMass) {}
    /** C record in header field order.
     * @param tSup the t sup value in caller units
     * @param tExt the t ext value in caller units
     * @param phiAir the phi air value in caller units
     * @param phiSurface the phi surface value in caller units
     * @param phiMass the phi mass value in caller units
     */
    public record FiveROneCInputF32(float tSup, float tExt, float phiAir, float phiSurface, float phiMass) {}
    /** C record in header field order.
     * @param massEnd the mass end value in caller units
     * @param massMean the mass mean value in caller units
     * @param surface the surface value in caller units
     * @param air the air value in caller units
     */
    public record FiveROneCState(double massEnd, double massMean, double surface, double air) {}
    /** C record in header field order.
     * @param massEnd the mass end value in caller units
     * @param massMean the mass mean value in caller units
     * @param surface the surface value in caller units
     * @param air the air value in caller units
     */
    public record FiveROneCStateF32(float massEnd, float massMean, float surface, float air) {}
    /** Calculation results.
     * @param intercept the intercept result in caller units
     * @param slope the slope result in caller units
     * @param rSquared the rSquared result in caller units
     */
    public record DegreeDayRegressionResult(double intercept, double slope, double rSquared) {}
    /** Calls the C degree_day_regression calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static DegreeDayRegressionResult degreeDayRegression(double[] tMean, double[] energy, double base, int kind) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tMeanMemory = NativeAccess.array(arena, tMean);
            MemorySegment energyMemory = NativeAccess.array(arena, energy);
            MemorySegment interceptMemory = arena.allocate(8, 8);
            MemorySegment slopeMemory = arena.allocate(8, 8);
            MemorySegment rSquaredMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_day_regression", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMeanMemory, (long) (tMean.length / 1), energyMemory, (long) (energy.length / 1), base, kind, interceptMemory, slopeMemory, rSquaredMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new DegreeDayRegressionResult(interceptMemory.get(ValueLayout.JAVA_DOUBLE, 0), slopeMemory.get(ValueLayout.JAVA_DOUBLE, 0), rSquaredMemory.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }
    /** Calculation results.
     * @param intercept the intercept result in caller units
     * @param slope the slope result in caller units
     * @param rSquared the rSquared result in caller units
     */
    public record DegreeDayRegressionF32(float intercept, float slope, float rSquared) {}
    /** Calls the C degree_day_regression calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static DegreeDayRegressionF32 degreeDayRegression(float[] tMean, float[] energy, float base, int kind) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tMeanMemory = NativeAccess.array(arena, tMean);
            MemorySegment energyMemory = NativeAccess.array(arena, energy);
            MemorySegment interceptMemory = arena.allocate(4, 4);
            MemorySegment slopeMemory = arena.allocate(4, 4);
            MemorySegment rSquaredMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_day_regression_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMeanMemory, (long) (tMean.length / 1), energyMemory, (long) (energy.length / 1), base, kind, interceptMemory, slopeMemory, rSquaredMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new DegreeDayRegressionF32(interceptMemory.get(ValueLayout.JAVA_FLOAT, 0), slopeMemory.get(ValueLayout.JAVA_FLOAT, 0), rSquaredMemory.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }
    /** Calculation results.
     * @param baseOut the baseOut result in caller units
     * @param intercept the intercept result in caller units
     * @param slope the slope result in caller units
     * @param rSquared the rSquared result in caller units
     */
    public record VariableBaseFitResult(double baseOut, double intercept, double slope, double rSquared) {}
    /** Calls the C variable_base_fit calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param kind the kind input
     * @param baseLo the baseLo input
     * @param baseHi the baseHi input
     * @param steps the steps input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static VariableBaseFitResult variableBaseFit(double[] tMean, double[] energy, int kind, double baseLo, double baseHi, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tMeanMemory = NativeAccess.array(arena, tMean);
            MemorySegment energyMemory = NativeAccess.array(arena, energy);
            if (steps < 0) throw new IllegalArgumentException("steps must not be negative");
            MemorySegment baseOutMemory = arena.allocate(8, 8);
            MemorySegment interceptMemory = arena.allocate(8, 8);
            MemorySegment slopeMemory = arena.allocate(8, 8);
            MemorySegment rSquaredMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("variable_base_fit", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMeanMemory, (long) (tMean.length / 1), energyMemory, (long) (energy.length / 1), kind, baseLo, baseHi, steps, baseOutMemory, interceptMemory, slopeMemory, rSquaredMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new VariableBaseFitResult(baseOutMemory.get(ValueLayout.JAVA_DOUBLE, 0), interceptMemory.get(ValueLayout.JAVA_DOUBLE, 0), slopeMemory.get(ValueLayout.JAVA_DOUBLE, 0), rSquaredMemory.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }
    /** Calculation results.
     * @param baseOut the baseOut result in caller units
     * @param intercept the intercept result in caller units
     * @param slope the slope result in caller units
     * @param rSquared the rSquared result in caller units
     */
    public record VariableBaseFitF32(float baseOut, float intercept, float slope, float rSquared) {}
    /** Calls the C variable_base_fit calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param kind the kind input
     * @param baseLo the baseLo input
     * @param baseHi the baseHi input
     * @param steps the steps input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static VariableBaseFitF32 variableBaseFit(float[] tMean, float[] energy, int kind, float baseLo, float baseHi, long steps) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tMeanMemory = NativeAccess.array(arena, tMean);
            MemorySegment energyMemory = NativeAccess.array(arena, energy);
            if (steps < 0) throw new IllegalArgumentException("steps must not be negative");
            MemorySegment baseOutMemory = arena.allocate(4, 4);
            MemorySegment interceptMemory = arena.allocate(4, 4);
            MemorySegment slopeMemory = arena.allocate(4, 4);
            MemorySegment rSquaredMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("variable_base_fit_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMeanMemory, (long) (tMean.length / 1), energyMemory, (long) (energy.length / 1), kind, baseLo, baseHi, steps, baseOutMemory, interceptMemory, slopeMemory, rSquaredMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new VariableBaseFitF32(baseOutMemory.get(ValueLayout.JAVA_FLOAT, 0), interceptMemory.get(ValueLayout.JAVA_FLOAT, 0), slopeMemory.get(ValueLayout.JAVA_FLOAT, 0), rSquaredMemory.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }
    /** Calls the C ach_from_decay_series calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param times the times input
     * @param conc the conc input
     * @param cOut the cOut input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double achFromDecaySeries(double[] times, double[] conc, double cOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment timesMemory = NativeAccess.array(arena, times);
            MemorySegment concMemory = NativeAccess.array(arena, conc);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ach_from_decay_series", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, timesMemory, (long) (times.length / 1), concMemory, (long) (conc.length / 1), cOut, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C ach_from_decay_series calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param times the times input
     * @param conc the conc input
     * @param cOut the cOut input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float achFromDecaySeries(float[] times, float[] conc, float cOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment timesMemory = NativeAccess.array(arena, times);
            MemorySegment concMemory = NativeAccess.array(arena, conc);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ach_from_decay_series_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, timesMemory, (long) (times.length / 1), concMemory, (long) (conc.length / 1), cOut, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C degree_days_hitchin_months calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param months the months input
     * @param base the base input
     * @param k the k input
     * @param kind the kind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double degreeDaysHitchinMonths(double[] months, double base, double k, int kind) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(months.length, 2, "months");
            MemorySegment monthsMemory = NativeAccess.array(arena, months);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_days_hitchin_months", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, monthsMemory, (long) (months.length / 2), base, k, kind, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C degree_days_hitchin_months calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param months the months input
     * @param base the base input
     * @param k the k input
     * @param kind the kind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float degreeDaysHitchinMonths(float[] months, float base, float k, int kind) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(months.length, 2, "months");
            MemorySegment monthsMemory = NativeAccess.array(arena, months);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_days_hitchin_months_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, monthsMemory, (long) (months.length / 2), base, k, kind, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C two_node_steady calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeSteady(TwoNode net, double tOut, double qAir, double qMass, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new double[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_steady", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, netMemory, tOut, qAir, qMass, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C two_node_steady calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeSteady(TwoNodeF32 net, float tOut, float qAir, float qMass, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new float[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_steady_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, netMemory, tOut, qAir, qMass, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C two_node_time_constants calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeTimeConstants(TwoNode net, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new double[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_time_constants", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, netMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C two_node_time_constants calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeTimeConstants(TwoNodeF32 net, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new float[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_time_constants_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, netMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C two_node_step calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeStep(TwoNode net, double dt, double[] state, double tOut, double qAir, double qMass, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new double[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(state.length, 2, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_step", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, netMemory, dt, stateMemory, tOut, qAir, qMass, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C two_node_step calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeStep(TwoNodeF32 net, float dt, float[] state, float tOut, float qAir, float qMass, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new float[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(state.length, 2, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_step_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, netMemory, dt, stateMemory, tOut, qAir, qMass, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C power_law_fit calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param dp the dp input
     * @param q the q input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static FitResult powerLawFit(double[] dp, double[] q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment dpMemory = NativeAccess.array(arena, dp);
            MemorySegment qMemory = NativeAccess.array(arena, q);
            MemorySegment outMemory = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("power_law_fit", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, dpMemory, (long) (dp.length / 1), qMemory, (long) (q.length / 1), outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new FitResult(outMemory.get(ValueLayout.JAVA_DOUBLE, 0), outMemory.get(ValueLayout.JAVA_DOUBLE, 8), outMemory.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }
    /** Calls the C power_law_fit calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param dp the dp input
     * @param q the q input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static FitResultF32 powerLawFit(float[] dp, float[] q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment dpMemory = NativeAccess.array(arena, dp);
            MemorySegment qMemory = NativeAccess.array(arena, q);
            MemorySegment outMemory = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("power_law_fit_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, dpMemory, (long) (dp.length / 1), qMemory, (long) (q.length / 1), outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new FitResultF32(outMemory.get(ValueLayout.JAVA_FLOAT, 0), outMemory.get(ValueLayout.JAVA_FLOAT, 4), outMemory.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }
    /** Calls the C hdd_hourly calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddHourly(double[] temps, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tempsMemory = NativeAccess.array(arena, temps);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_hourly", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tempsMemory, (long) (temps.length / 1), base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_hourly calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddHourly(float[] temps, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tempsMemory = NativeAccess.array(arena, temps);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_hourly_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tempsMemory, (long) (temps.length / 1), base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_hourly calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddHourly(double[] temps, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tempsMemory = NativeAccess.array(arena, temps);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_hourly", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tempsMemory, (long) (temps.length / 1), base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_hourly calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddHourly(float[] temps, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tempsMemory = NativeAccess.array(arena, temps);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_hourly_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tempsMemory, (long) (temps.length / 1), base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C degree_day_sum calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param days the days input
     * @param base the base input
     * @param kind the kind input
     * @param method the method input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double degreeDaySum(double[] days, double base, int kind, int method) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(days.length, 2, "days");
            MemorySegment daysMemory = NativeAccess.array(arena, days);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_day_sum", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, daysMemory, (long) (days.length / 2), base, kind, method, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C degree_day_sum calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param days the days input
     * @param base the base input
     * @param kind the kind input
     * @param method the method input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float degreeDaySum(float[] days, float base, int kind, int method) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(days.length, 2, "days");
            MemorySegment daysMemory = NativeAccess.array(arena, days);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_day_sum_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, daysMemory, (long) (days.length / 2), base, kind, method, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_mean calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddMean(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_mean", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_mean calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddMean(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_mean_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_mean calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddMean(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_mean", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_mean calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddMean(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_mean_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_met_office calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddMetOffice(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_met_office", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_met_office calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddMetOffice(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_met_office_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_met_office calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddMetOffice(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_met_office", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_met_office calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddMetOffice(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_met_office_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_single_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddSingleSine(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_single_sine", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_single_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddSingleSine(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_single_sine_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_single_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddSingleSine(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_sine", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_single_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddSingleSine(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_sine_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_double_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddDoubleSine(double tMin, double tMax, double tMinNext, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_double_sine", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_double_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddDoubleSine(float tMin, float tMax, float tMinNext, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_double_sine_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_double_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddDoubleSine(double tMin, double tMax, double tMinNext, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_sine", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_double_sine calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddDoubleSine(float tMin, float tMax, float tMinNext, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_sine_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_single_sine_horizontal calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddSingleSineHorizontal(double tMin, double tMax, double base, double upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_sine_horizontal", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_single_sine_horizontal calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddSingleSineHorizontal(float tMin, float tMax, float base, float upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_sine_horizontal_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_single_sine_vertical calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddSingleSineVertical(double tMin, double tMax, double base, double upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_sine_vertical", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_single_sine_vertical calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddSingleSineVertical(float tMin, float tMax, float base, float upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_sine_vertical_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_double_sine_horizontal calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddDoubleSineHorizontal(double tMin, double tMax, double tMinNext, double base, double upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_sine_horizontal", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_double_sine_horizontal calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddDoubleSineHorizontal(float tMin, float tMax, float tMinNext, float base, float upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_sine_horizontal_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_double_sine_vertical calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddDoubleSineVertical(double tMin, double tMax, double tMinNext, double base, double upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_sine_vertical", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_double_sine_vertical calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddDoubleSineVertical(float tMin, float tMax, float tMinNext, float base, float upper) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_sine_vertical_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, upper, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_monthly_erbs calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddMonthlyErbs(double tMean, double sigma, double base, double days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_monthly_erbs", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, sigma, base, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_monthly_erbs calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddMonthlyErbs(float tMean, float sigma, float base, float days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_monthly_erbs_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, sigma, base, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_monthly_erbs calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddMonthlyErbs(double tMean, double sigma, double base, double days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_monthly_erbs", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, sigma, base, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_monthly_erbs calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddMonthlyErbs(float tMean, float sigma, float base, float days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_monthly_erbs_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, sigma, base, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C balance_point calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tSet the tSet input
     * @param gains the gains input
     * @param ua the ua input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double balancePoint(double tSet, double gains, double ua) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("balance_point", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tSet, gains, ua, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C balance_point calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tSet the tSet input
     * @param gains the gains input
     * @param ua the ua input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float balancePoint(float tSet, float gains, float ua) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("balance_point_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tSet, gains, ua, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C degree_day_energy calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param ua the ua input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double degreeDayEnergy(double ua, double degreeDays, double efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_day_energy", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, ua, degreeDays, efficiency, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C degree_day_energy calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param ua the ua input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float degreeDayEnergy(float ua, float degreeDays, float efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_day_energy_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, ua, degreeDays, efficiency, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C ua_from_energy calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param energy the energy input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double uaFromEnergy(double energy, double degreeDays, double efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ua_from_energy", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, energy, degreeDays, efficiency, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C ua_from_energy calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param energy the energy input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float uaFromEnergy(float energy, float degreeDays, float efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ua_from_energy_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, energy, degreeDays, efficiency, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C rc1_time_constant calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double rc1TimeConstant(double r, double c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_time_constant", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, c, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C rc1_time_constant calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float rc1TimeConstant(float r, float c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_time_constant_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, c, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C rc1_steady calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double rc1Steady(double r, double tOut, double q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_steady", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, tOut, q, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C rc1_steady calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float rc1Steady(float r, float tOut, float q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_steady_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, tOut, q, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C rc1_step calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double rc1Step(double r, double c, double dt, double t0, double tOut, double q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_step", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, c, dt, t0, tOut, q, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C rc1_step calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float rc1Step(float r, float c, float dt, float t0, float tOut, float q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_step_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, c, dt, t0, tOut, q, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C rc1_heat_for_setpoint calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double rc1HeatForSetpoint(double r, double c, double dt, double t0, double tOut, double tSet) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_heat_for_setpoint", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, c, dt, t0, tOut, tSet, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C rc1_heat_for_setpoint calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float rc1HeatForSetpoint(float r, float c, float dt, float t0, float tOut, float tSet) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_heat_for_setpoint_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, r, c, dt, t0, tOut, tSet, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C sherman_grimsrud_flow calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param ela the ela input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double shermanGrimsrudFlow(double ela, double dt, double wind, double cStack, double cWind) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("sherman_grimsrud_flow", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, ela, dt, wind, cStack, cWind, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C sherman_grimsrud_flow calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param ela the ela input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float shermanGrimsrudFlow(float ela, float dt, float wind, float cStack, float cWind) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("sherman_grimsrud_flow_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, ela, dt, wind, cStack, cWind, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C enhanced_flow calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c the c input
     * @param n the n input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @param shelter the shelter input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double enhancedFlow(double c, double n, double dt, double wind, double cStack, double cWind, double shelter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("enhanced_flow", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, n, dt, wind, cStack, cWind, shelter, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C enhanced_flow calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c the c input
     * @param n the n input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @param shelter the shelter input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float enhancedFlow(float c, float n, float dt, float wind, float cStack, float cWind, float shelter) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("enhanced_flow_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, n, dt, wind, cStack, cWind, shelter, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C air_changes_per_hour calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param flow the flow input
     * @param volume the volume input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double airChangesPerHour(double flow, double volume) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("air_changes_per_hour", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, flow, volume, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C air_changes_per_hour calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param flow the flow input
     * @param volume the volume input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float airChangesPerHour(float flow, float volume) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("air_changes_per_hour_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, flow, volume, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C stack_pressure calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param height the height input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double stackPressure(double rhoOut, double g, double height, double tIn, double tOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("stack_pressure", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rhoOut, g, height, tIn, tOut, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C stack_pressure calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param height the height input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float stackPressure(float rhoOut, float g, float height, float tIn, float tOut) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("stack_pressure_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rhoOut, g, height, tIn, tOut, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C wind_pressure calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rho the rho input
     * @param cp the cp input
     * @param speed the speed input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double windPressure(double rho, double cp, double speed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_pressure", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rho, cp, speed, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C wind_pressure calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rho the rho input
     * @param cp the cp input
     * @param speed the speed input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float windPressure(float rho, float cp, float speed) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_pressure_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rho, cp, speed, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C power_law_flow calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c the c input
     * @param n the n input
     * @param dp the dp input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double powerLawFlow(double c, double n, double dp) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("power_law_flow", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, n, dp, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C power_law_flow calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c the c input
     * @param n the n input
     * @param dp the dp input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float powerLawFlow(float c, float n, float dp) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("power_law_flow_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, n, dp, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C leakage_area calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c the c input
     * @param n the n input
     * @param dpRef the dpRef input
     * @param rho the rho input
     * @param cd the cd input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double leakageArea(double c, double n, double dpRef, double rho, double cd) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("leakage_area", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, n, dpRef, rho, cd, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C leakage_area calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c the c input
     * @param n the n input
     * @param dpRef the dpRef input
     * @param rho the rho input
     * @param cd the cd input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float leakageArea(float c, float n, float dpRef, float rho, float cd) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("leakage_area_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c, n, dpRef, rho, cd, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C superpose_flows calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param qStack the qStack input
     * @param qWind the qWind input
     * @param n the n input
     * @param b the b input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double superposeFlows(double qStack, double qWind, double n, double b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("superpose_flows", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, qStack, qWind, n, b, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C superpose_flows calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param qStack the qStack input
     * @param qWind the qWind input
     * @param n the n input
     * @param b the b input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float superposeFlows(float qStack, float qWind, float n, float b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("superpose_flows_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, qStack, qWind, n, b, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_single_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddSingleTriangle(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_single_triangle", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_single_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddSingleTriangle(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_single_triangle_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_double_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddDoubleTriangle(double tMin, double tMax, double tMinNext, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_double_triangle", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_double_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddDoubleTriangle(float tMin, float tMax, float tMinNext, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_double_triangle_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_single_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddSingleTriangle(double tMin, double tMax, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_triangle", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_single_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddSingleTriangle(float tMin, float tMax, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_single_triangle_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_double_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddDoubleTriangle(double tMin, double tMax, double tMinNext, double base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_triangle", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_double_triangle calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddDoubleTriangle(float tMin, float tMax, float tMinNext, float base) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_double_triangle_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMin, tMax, tMinNext, base, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C ach_from_decay calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c0 the c0 input
     * @param c1 the c1 input
     * @param cOut the cOut input
     * @param dt the dt input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double achFromDecay(double c0, double c1, double cOut, double dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ach_from_decay", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c0, c1, cOut, dt, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C ach_from_decay calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param c0 the c0 input
     * @param c1 the c1 input
     * @param cOut the cOut input
     * @param dt the dt input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float achFromDecay(float c0, float c1, float cOut, float dt) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ach_from_decay_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, c0, c1, cOut, dt, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C ach_from_constant_injection calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rate the rate input
     * @param conc the conc input
     * @param cOut the cOut input
     * @param volume the volume input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double achFromConstantInjection(double rate, double conc, double cOut, double volume) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ach_from_constant_injection", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rate, conc, cOut, volume, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C ach_from_constant_injection calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rate the rate input
     * @param conc the conc input
     * @param cOut the cOut input
     * @param volume the volume input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float achFromConstantInjection(float rate, float conc, float cOut, float volume) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("ach_from_constant_injection_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rate, conc, cOut, volume, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C hdd_monthly_hitchin calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double hddMonthlyHitchin(double tMean, double base, double k, double days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_monthly_hitchin", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, base, k, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C hdd_monthly_hitchin calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float hddMonthlyHitchin(float tMean, float base, float k, float days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("hdd_monthly_hitchin_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, base, k, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C cdd_monthly_hitchin calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double cddMonthlyHitchin(double tMean, double base, double k, double days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_monthly_hitchin", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, base, k, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C cdd_monthly_hitchin calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float cddMonthlyHitchin(float tMean, float base, float k, float days) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("cdd_monthly_hitchin_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, tMean, base, k, days, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C iso13790_5r1c_step_cn calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static FiveROneCState iso137905r1cStepCn(FiveROneC building, double dt, double mass, FiveROneCInput input) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buildingMemory = NativeAccess.array(arena, new double[] {building.hVe(), building.hIs(), building.hW(), building.hMs(), building.hEm(), building.cM()});
            MemorySegment inputMemory = NativeAccess.array(arena, new double[] {input.tSup(), input.tExt(), input.phiAir(), input.phiSurface(), input.phiMass()});
            MemorySegment outMemory = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_5r1c_step_cn", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, buildingMemory, dt, mass, inputMemory, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new FiveROneCState(outMemory.get(ValueLayout.JAVA_DOUBLE, 0), outMemory.get(ValueLayout.JAVA_DOUBLE, 8), outMemory.get(ValueLayout.JAVA_DOUBLE, 16), outMemory.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }
    /** Calls the C iso13790_5r1c_step_cn calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static FiveROneCStateF32 iso137905r1cStepCn(FiveROneCF32 building, float dt, float mass, FiveROneCInputF32 input) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buildingMemory = NativeAccess.array(arena, new float[] {building.hVe(), building.hIs(), building.hW(), building.hMs(), building.hEm(), building.cM()});
            MemorySegment inputMemory = NativeAccess.array(arena, new float[] {input.tSup(), input.tExt(), input.phiAir(), input.phiSurface(), input.phiMass()});
            MemorySegment outMemory = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_5r1c_step_cn_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, buildingMemory, dt, mass, inputMemory, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new FiveROneCStateF32(outMemory.get(ValueLayout.JAVA_FLOAT, 0), outMemory.get(ValueLayout.JAVA_FLOAT, 4), outMemory.get(ValueLayout.JAVA_FLOAT, 8), outMemory.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }
    /** Calls the C iso13790_5r1c_step_exact calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static FiveROneCState iso137905r1cStepExact(FiveROneC building, double dt, double mass, FiveROneCInput input) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buildingMemory = NativeAccess.array(arena, new double[] {building.hVe(), building.hIs(), building.hW(), building.hMs(), building.hEm(), building.cM()});
            MemorySegment inputMemory = NativeAccess.array(arena, new double[] {input.tSup(), input.tExt(), input.phiAir(), input.phiSurface(), input.phiMass()});
            MemorySegment outMemory = arena.allocate(32, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_5r1c_step_exact", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, buildingMemory, dt, mass, inputMemory, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new FiveROneCState(outMemory.get(ValueLayout.JAVA_DOUBLE, 0), outMemory.get(ValueLayout.JAVA_DOUBLE, 8), outMemory.get(ValueLayout.JAVA_DOUBLE, 16), outMemory.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }
    /** Calls the C iso13790_5r1c_step_exact calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static FiveROneCStateF32 iso137905r1cStepExact(FiveROneCF32 building, float dt, float mass, FiveROneCInputF32 input) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buildingMemory = NativeAccess.array(arena, new float[] {building.hVe(), building.hIs(), building.hW(), building.hMs(), building.hEm(), building.cM()});
            MemorySegment inputMemory = NativeAccess.array(arena, new float[] {input.tSup(), input.tExt(), input.phiAir(), input.phiSurface(), input.phiMass()});
            MemorySegment outMemory = arena.allocate(16, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_5r1c_step_exact_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, buildingMemory, dt, mass, inputMemory, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new FiveROneCStateF32(outMemory.get(ValueLayout.JAVA_FLOAT, 0), outMemory.get(ValueLayout.JAVA_FLOAT, 4), outMemory.get(ValueLayout.JAVA_FLOAT, 8), outMemory.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }
    /** Calls the C iso13790_5r1c_demand_cn calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @param setAir the setAir input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double iso137905r1cDemandCn(FiveROneC building, double dt, double mass, FiveROneCInput input, double setAir) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buildingMemory = NativeAccess.array(arena, new double[] {building.hVe(), building.hIs(), building.hW(), building.hMs(), building.hEm(), building.cM()});
            MemorySegment inputMemory = NativeAccess.array(arena, new double[] {input.tSup(), input.tExt(), input.phiAir(), input.phiSurface(), input.phiMass()});
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_5r1c_demand_cn", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, buildingMemory, dt, mass, inputMemory, setAir, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C iso13790_5r1c_demand_cn calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @param setAir the setAir input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float iso137905r1cDemandCn(FiveROneCF32 building, float dt, float mass, FiveROneCInputF32 input, float setAir) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment buildingMemory = NativeAccess.array(arena, new float[] {building.hVe(), building.hIs(), building.hW(), building.hMs(), building.hEm(), building.cM()});
            MemorySegment inputMemory = NativeAccess.array(arena, new float[] {input.tSup(), input.tExt(), input.phiAir(), input.phiSurface(), input.phiMass()});
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_5r1c_demand_cn_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, buildingMemory, dt, mass, inputMemory, setAir, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C iso13790_gain_split calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param phiInt the phiInt input
     * @param phiSol the phiSol input
     * @param airFraction the airFraction input
     * @param aM the aM input
     * @param aT the aT input
     * @param hW the hW input
     * @param hSurface the hSurface input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void iso13790GainSplit(double phiInt, double phiSol, double airFraction, double aM, double aT, double hW, double hSurface, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.minimum(out.length, 3, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_gain_split", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, phiInt, phiSol, airFraction, aM, aT, hW, hSurface, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C iso13790_gain_split calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param phiInt the phiInt input
     * @param phiSol the phiSol input
     * @param airFraction the airFraction input
     * @param aM the aM input
     * @param aT the aT input
     * @param hW the hW input
     * @param hSurface the hSurface input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void iso13790GainSplit(float phiInt, float phiSol, float airFraction, float aM, float aT, float hW, float hSurface, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.minimum(out.length, 3, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("iso13790_gain_split_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, phiInt, phiSol, airFraction, aM, aT, hW, hSurface, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_steady calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkSteady(double[] capacitance, double[] gOut, double[] g, double tOut, double[] heat, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(heat.length, n, "heat");
            MemorySegment heatMemory = NativeAccess.array(arena, heat);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_steady", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, tOut, heatMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_steady calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkSteady(float[] capacitance, float[] gOut, float[] g, float tOut, float[] heat, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(heat.length, n, "heat");
            MemorySegment heatMemory = NativeAccess.array(arena, heat);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_steady_f32", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, tOut, heatMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_time_constants calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkTimeConstants(double[] capacitance, double[] gOut, double[] g, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_time_constants", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_time_constants calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkTimeConstants(float[] capacitance, float[] gOut, float[] g, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_time_constants_f32", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_step_exact calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkStepExact(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(state.length, n, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            NativeAccess.minimum(heat.length, n, "heat");
            MemorySegment heatMemory = NativeAccess.array(arena, heat);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_step_exact", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, dt, stateMemory, tOut, heatMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_step_exact calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkStepExact(float[] capacitance, float[] gOut, float[] g, float dt, float[] state, float tOut, float[] heat, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(state.length, n, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            NativeAccess.minimum(heat.length, n, "heat");
            MemorySegment heatMemory = NativeAccess.array(arena, heat);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_step_exact_f32", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, dt, stateMemory, tOut, heatMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_step_cn calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkStepCn(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(state.length, n, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            NativeAccess.minimum(heat.length, n, "heat");
            MemorySegment heatMemory = NativeAccess.array(arena, heat);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_step_cn", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, dt, stateMemory, tOut, heatMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_step_cn calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rcNetworkStepCn(float[] capacitance, float[] gOut, float[] g, float dt, float[] state, float tOut, float[] heat, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
            NativeAccess.minimum(gOut.length, n, "gOut");
            NativeAccess.minimum(g.length, n * n, "g");
            NativeAccess.minimum(capacitance.length, n, "capacitance");
            MemorySegment capacitanceMemory = NativeAccess.array(arena, capacitance);
            NativeAccess.minimum(gOut.length, n, "gOut");
            MemorySegment gOutMemory = NativeAccess.array(arena, gOut);
            NativeAccess.minimum(g.length, n * n, "g");
            MemorySegment gMemory = NativeAccess.array(arena, g);
            NativeAccess.minimum(state.length, n, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            NativeAccess.minimum(heat.length, n, "heat");
            MemorySegment heatMemory = NativeAccess.array(arena, heat);
            NativeAccess.minimum(out.length, n, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc_network_step_cn_f32", new MemoryLayout[] {NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, (long) n, capacitanceMemory, gOutMemory, gMemory, dt, stateMemory, tOut, heatMemory, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C wind_speed_power_law calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double windSpeedPowerLaw(double speedRef, double zRef, double z, double alpha) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_speed_power_law", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, speedRef, zRef, z, alpha, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C wind_speed_power_law calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float windSpeedPowerLaw(float speedRef, float zRef, float z, float alpha) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_speed_power_law_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, speedRef, zRef, z, alpha, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C wind_speed_log_law calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param z0 the z0 input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double windSpeedLogLaw(double speedRef, double zRef, double z, double z0) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_speed_log_law", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, speedRef, zRef, z, z0, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C wind_speed_log_law calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param z0 the z0 input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float windSpeedLogLaw(float speedRef, float zRef, float z, float z0) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_speed_log_law_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, speedRef, zRef, z, z0, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C wind_speed_site calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param speedMet the speedMet input
     * @param zMet the zMet input
     * @param alphaMet the alphaMet input
     * @param deltaMet the deltaMet input
     * @param z the z input
     * @param alpha the alpha input
     * @param delta the delta input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double windSpeedSite(double speedMet, double zMet, double alphaMet, double deltaMet, double z, double alpha, double delta) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_speed_site", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, speedMet, zMet, alphaMet, deltaMet, z, alpha, delta, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C wind_speed_site calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param speedMet the speedMet input
     * @param zMet the zMet input
     * @param alphaMet the alphaMet input
     * @param deltaMet the deltaMet input
     * @param z the z input
     * @param alpha the alpha input
     * @param delta the delta input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float windSpeedSite(float speedMet, float zMet, float alphaMet, float deltaMet, float z, float alpha, float delta) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_speed_site_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, speedMet, zMet, alphaMet, deltaMet, z, alpha, delta, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C wind_pressure_at_height calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rho the rho input
     * @param cp the cp input
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double windPressureAtHeight(double rho, double cp, double speedRef, double zRef, double z, double alpha) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_pressure_at_height", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rho, cp, speedRef, zRef, z, alpha, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C wind_pressure_at_height calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param rho the rho input
     * @param cp the cp input
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float windPressureAtHeight(float rho, float cp, float speedRef, float zRef, float z, float alpha) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("wind_pressure_at_height_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rho, cp, speedRef, zRef, z, alpha, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C neutral_level calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double neutralLevel(double[] leaks, double rhoOut, double g, double tIn, double tOut) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(leaks.length, 3, "leaks");
            MemorySegment leaksMemory = NativeAccess.array(arena, leaks);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("neutral_level", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, leaksMemory, (long) (leaks.length / 3), rhoOut, g, tIn, tOut, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C neutral_level calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float neutralLevel(float[] leaks, float rhoOut, float g, float tIn, float tOut) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(leaks.length, 3, "leaks");
            MemorySegment leaksMemory = NativeAccess.array(arena, leaks);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("neutral_level_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, leaksMemory, (long) (leaks.length / 3), rhoOut, g, tIn, tOut, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C degree_days_from_bins calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double degreeDaysFromBins(double[] binTemps, double[] hours, double base, int kind) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment binTempsMemory = NativeAccess.array(arena, binTemps);
            MemorySegment hoursMemory = NativeAccess.array(arena, hours);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_days_from_bins", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, binTempsMemory, (long) (binTemps.length / 1), hoursMemory, (long) (hours.length / 1), base, kind, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C degree_days_from_bins calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float degreeDaysFromBins(float[] binTemps, float[] hours, float base, int kind) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment binTempsMemory = NativeAccess.array(arena, binTemps);
            MemorySegment hoursMemory = NativeAccess.array(arena, hours);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("degree_days_from_bins_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, binTempsMemory, (long) (binTemps.length / 1), hoursMemory, (long) (hours.length / 1), base, kind, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C bin_energy calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param ua the ua input
     * @param balance the balance input
     * @param efficiency the efficiency input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double binEnergy(double[] binTemps, double[] hours, double ua, double balance, double efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment binTempsMemory = NativeAccess.array(arena, binTemps);
            MemorySegment hoursMemory = NativeAccess.array(arena, hours);
            MemorySegment outMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("bin_energy", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, binTempsMemory, (long) (binTemps.length / 1), hoursMemory, (long) (hours.length / 1), ua, balance, efficiency, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C bin_energy calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param ua the ua input
     * @param balance the balance input
     * @param efficiency the efficiency input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float binEnergy(float[] binTemps, float[] hours, float ua, float balance, float efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment binTempsMemory = NativeAccess.array(arena, binTemps);
            MemorySegment hoursMemory = NativeAccess.array(arena, hours);
            MemorySegment outMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("bin_energy_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, binTempsMemory, (long) (binTemps.length / 1), hoursMemory, (long) (hours.length / 1), ua, balance, efficiency, outMemory, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return outMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C rc1_simulate calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rc1Simulate(double r, double c, double dt, double t0, double[] tOut, double[] q, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tOutMemory = NativeAccess.array(arena, tOut);
            MemorySegment qMemory = NativeAccess.array(arena, q);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_simulate", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, r, c, dt, t0, tOutMemory, (long) (tOut.length / 1), qMemory, (long) (q.length / 1), outMemory, (long) (out.length / 1), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc1_simulate calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rc1Simulate(float r, float c, float dt, float t0, float[] tOut, float[] q, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tOutMemory = NativeAccess.array(arena, tOut);
            MemorySegment qMemory = NativeAccess.array(arena, q);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_simulate_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, r, c, dt, t0, tOutMemory, (long) (tOut.length / 1), qMemory, (long) (q.length / 1), outMemory, (long) (out.length / 1), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc1_heat_for_setpoints calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rc1HeatForSetpoints(double r, double c, double dt, double t0, double[] tOut, double[] tSet, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tOutMemory = NativeAccess.array(arena, tOut);
            MemorySegment tSetMemory = NativeAccess.array(arena, tSet);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_heat_for_setpoints", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, r, c, dt, t0, tOutMemory, (long) (tOut.length / 1), tSetMemory, (long) (tSet.length / 1), outMemory, (long) (out.length / 1), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc1_heat_for_setpoints calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void rc1HeatForSetpoints(float r, float c, float dt, float t0, float[] tOut, float[] tSet, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tOutMemory = NativeAccess.array(arena, tOut);
            MemorySegment tSetMemory = NativeAccess.array(arena, tSet);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("rc1_heat_for_setpoints_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, r, c, dt, t0, tOutMemory, (long) (tOut.length / 1), tSetMemory, (long) (tSet.length / 1), outMemory, (long) (out.length / 1), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C temperature_bins calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param temps the temps input
     * @param lowest the lowest input
     * @param width the width input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void temperatureBins(double[] temps, double lowest, double width, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tempsMemory = NativeAccess.array(arena, temps);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("temperature_bins", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, tempsMemory, (long) (temps.length / 1), lowest, width, outMemory, (long) (out.length / 1), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C temperature_bins calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param temps the temps input
     * @param lowest the lowest input
     * @param width the width input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void temperatureBins(float[] temps, float lowest, float width, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment tempsMemory = NativeAccess.array(arena, temps);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("temperature_bins_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, tempsMemory, (long) (temps.length / 1), lowest, width, outMemory, (long) (out.length / 1), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C stack_flows calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @param out the out input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static double stackFlows(double[] leaks, double rhoOut, double g, double tIn, double tOut, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(leaks.length, 3, "leaks");
            MemorySegment leaksMemory = NativeAccess.array(arena, leaks);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment inflowMemory = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("stack_flows", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, leaksMemory, (long) (leaks.length / 3), rhoOut, g, tIn, tOut, outMemory, (long) (out.length / 1), inflowMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
            return inflowMemory.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    /** Calls the C stack_flows calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @param out the out input
     * @return the calculation result
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static float stackFlows(float[] leaks, float rhoOut, float g, float tIn, float tOut, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.multiple(leaks.length, 3, "leaks");
            MemorySegment leaksMemory = NativeAccess.array(arena, leaks);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment inflowMemory = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("stack_flows_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, leaksMemory, (long) (leaks.length / 3), rhoOut, g, tIn, tOut, outMemory, (long) (out.length / 1), inflowMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
            return inflowMemory.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Calls the C two_node_simulate calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeSimulate(TwoNode net, double dt, double[] state, double[] tOut, double[] qAir, double[] qMass, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new double[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(state.length, 2, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            MemorySegment tOutMemory = NativeAccess.array(arena, tOut);
            MemorySegment qAirMemory = NativeAccess.array(arena, qAir);
            MemorySegment qMassMemory = NativeAccess.array(arena, qMass);
            NativeAccess.minimum(out.length, 2, "out");
            NativeAccess.multiple(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_simulate", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, netMemory, dt, stateMemory, tOutMemory, (long) (tOut.length / 1), qAirMemory, (long) (qAir.length / 1), qMassMemory, (long) (qMass.length / 1), outMemory, (long) (out.length / 2), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C two_node_simulate calculation in caller units.
     * See the Java user page for inputs, units and result.
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input
     * @throws EnergyBasicException if the C library rejects the call
     */
    public static void twoNodeSimulate(TwoNodeF32 net, float dt, float[] state, float[] tOut, float[] qAir, float[] qMass, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment netMemory = NativeAccess.array(arena, new float[] {net.cAir(), net.cMass(), net.gAirOut(), net.gAirMass(), net.gMassOut()});
            NativeAccess.minimum(state.length, 2, "state");
            MemorySegment stateMemory = NativeAccess.array(arena, state);
            MemorySegment tOutMemory = NativeAccess.array(arena, tOut);
            MemorySegment qAirMemory = NativeAccess.array(arena, qAir);
            MemorySegment qMassMemory = NativeAccess.array(arena, qMass);
            NativeAccess.minimum(out.length, 2, "out");
            NativeAccess.multiple(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("two_node_simulate_f32", new MemoryLayout[] {ValueLayout.ADDRESS, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS}, netMemory, dt, stateMemory, tOutMemory, (long) (tOut.length / 1), qAirMemory, (long) (qAir.length / 1), qMassMemory, (long) (qMass.length / 1), outMemory, (long) (out.length / 2), detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Return the library version.
     * @return the version text
     */
    public static String version() { return NativeAccess.textCall("version"); }
    /** Decode an error code.
     * @param code C detail code
     * @return the error kind
     */
    public static EnergyBasicException.Kind errorKind(int code) { return EnergyBasicException.Kind.fromCode(NativeAccess.call("error_kind", new MemoryLayout[] {ValueLayout.JAVA_INT}, code)); }
    /** Decode an error name.
     * @param code C detail code
     * @return the error name
     */
    public static String errorKindName(int code) { return NativeAccess.textCall("error_kind_name", code); }
}
