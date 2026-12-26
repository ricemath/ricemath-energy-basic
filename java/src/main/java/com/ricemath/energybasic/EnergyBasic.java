package com.ricemath.energybasic;

import java.lang.foreign.*;

/** Building energy calculations. Keep one consistent set of units in each call.
 * Arrays use the C header's flat record order; output buffers are updated in place.
 * Every call owns a confined arena and releases it before returning.
 */
public final class EnergyBasic {
    private EnergyBasic() {}
    /** C record in header field order.
     * @param cAir the cAir input
     * @param cMass the cMass input
     * @param gAirOut the gAirOut input
     * @param gAirMass the gAirMass input
     * @param gMassOut the gMassOut input */
    public record TwoNode(double cAir, double cMass, double gAirOut, double gAirMass, double gMassOut) {}
    /** C record in header field order.
     * @param cAir the cAir input
     * @param cMass the cMass input
     * @param gAirOut the gAirOut input
     * @param gAirMass the gAirMass input
     * @param gMassOut the gMassOut input */
    public record TwoNodeF32(float cAir, float cMass, float gAirOut, float gAirMass, float gMassOut) {}
    /** C record in header field order.
     * @param c the c input
     * @param n the n input
     * @param rSquared the rSquared input */
    public record FitResult(double c, double n, double rSquared) {}
    /** C record in header field order.
     * @param c the c input
     * @param n the n input
     * @param rSquared the rSquared input */
    public record FitResultF32(float c, float n, float rSquared) {}
    /** C record in header field order.
     * @param hVe the hVe input
     * @param hIs the hIs input
     * @param hW the hW input
     * @param hMs the hMs input
     * @param hEm the hEm input
     * @param cM the cM input */
    public record FiveROneC(double hVe, double hIs, double hW, double hMs, double hEm, double cM) {}
    /** C record in header field order.
     * @param hVe the hVe input
     * @param hIs the hIs input
     * @param hW the hW input
     * @param hMs the hMs input
     * @param hEm the hEm input
     * @param cM the cM input */
    public record FiveROneCF32(float hVe, float hIs, float hW, float hMs, float hEm, float cM) {}
    /** C record in header field order.
     * @param tSup the tSup input
     * @param tExt the tExt input
     * @param phiAir the phiAir input
     * @param phiSurface the phiSurface input
     * @param phiMass the phiMass input */
    public record FiveROneCInput(double tSup, double tExt, double phiAir, double phiSurface, double phiMass) {}
    /** C record in header field order.
     * @param tSup the tSup input
     * @param tExt the tExt input
     * @param phiAir the phiAir input
     * @param phiSurface the phiSurface input
     * @param phiMass the phiMass input */
    public record FiveROneCInputF32(float tSup, float tExt, float phiAir, float phiSurface, float phiMass) {}
    /** C record in header field order.
     * @param massEnd the massEnd input
     * @param massMean the massMean input
     * @param surface the surface input
     * @param air the air input */
    public record FiveROneCState(double massEnd, double massMean, double surface, double air) {}
    /** C record in header field order.
     * @param massEnd the massEnd input
     * @param massMean the massMean input
     * @param surface the surface input
     * @param air the air input */
    public record FiveROneCStateF32(float massEnd, float massMean, float surface, float air) {}
    /** C record in header field order.
     * @param intercept the intercept input
     * @param slope the slope input
     * @param rSquared the rSquared input */
    public record DegreeDayRegressionResult(double intercept, double slope, double rSquared) {}
    /** Calls the C degree_day_regression calculation in caller units.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result */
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
    /** C record in header field order.
     * @param intercept the intercept input
     * @param slope the slope input
     * @param rSquared the rSquared input */
    public record DegreeDayRegressionF32(float intercept, float slope, float rSquared) {}
    /** Calls the C degree_day_regression calculation in caller units.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result */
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
    /** C record in header field order.
     * @param baseOut the baseOut input
     * @param intercept the intercept input
     * @param slope the slope input
     * @param rSquared the rSquared input */
    public record VariableBaseFitResult(double baseOut, double intercept, double slope, double rSquared) {}
    /** Calls the C variable_base_fit calculation in caller units.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param kind the kind input
     * @param baseLo the baseLo input
     * @param baseHi the baseHi input
     * @param steps the steps input
     * @return the calculation result */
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
    /** C record in header field order.
     * @param baseOut the baseOut input
     * @param intercept the intercept input
     * @param slope the slope input
     * @param rSquared the rSquared input */
    public record VariableBaseFitF32(float baseOut, float intercept, float slope, float rSquared) {}
    /** Calls the C variable_base_fit calculation in caller units.
     * @param tMean the tMean input
     * @param energy the energy input
     * @param kind the kind input
     * @param baseLo the baseLo input
     * @param baseHi the baseHi input
     * @param steps the steps input
     * @return the calculation result */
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
     * @param times the times input
     * @param conc the conc input
     * @param cOut the cOut input
     * @return the calculation result */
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
     * @param times the times input
     * @param conc the conc input
     * @param cOut the cOut input
     * @return the calculation result */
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
     * @param months the months input
     * @param base the base input
     * @param k the k input
     * @param kind the kind input
     * @return the calculation result */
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
     * @param months the months input
     * @param base the base input
     * @param k the k input
     * @param kind the kind input
     * @return the calculation result */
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
     * @param net the net input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input */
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
     * @param net the net input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input */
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
     * @param net the net input
     * @param out the out input */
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
     * @param net the net input
     * @param out the out input */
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
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input */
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
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input */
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
     * @param dp the dp input
     * @param q the q input
     * @return the calculation result */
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
     * @param dp the dp input
     * @param q the q input
     * @return the calculation result */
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
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result */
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
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result */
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
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result */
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
     * @param temps the temps input
     * @param base the base input
     * @return the calculation result */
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
     * @param days the days input
     * @param base the base input
     * @param kind the kind input
     * @param method the method input
     * @return the calculation result */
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
     * @param days the days input
     * @param base the base input
     * @param kind the kind input
     * @param method the method input
     * @return the calculation result */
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
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double hddMean(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("hdd_mean", tMin, tMax, base);
    }
    /** Calls the C hdd_mean calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float hddMean(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("hdd_mean_f32", tMin, tMax, base);
    }
    /** Calls the C cdd_mean calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double cddMean(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("cdd_mean", tMin, tMax, base);
    }
    /** Calls the C cdd_mean calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float cddMean(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("cdd_mean_f32", tMin, tMax, base);
    }
    /** Calls the C hdd_met_office calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double hddMetOffice(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("hdd_met_office", tMin, tMax, base);
    }
    /** Calls the C hdd_met_office calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float hddMetOffice(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("hdd_met_office_f32", tMin, tMax, base);
    }
    /** Calls the C cdd_met_office calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double cddMetOffice(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("cdd_met_office", tMin, tMax, base);
    }
    /** Calls the C cdd_met_office calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float cddMetOffice(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("cdd_met_office_f32", tMin, tMax, base);
    }
    /** Calls the C hdd_single_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double hddSingleSine(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("hdd_single_sine", tMin, tMax, base);
    }
    /** Calls the C hdd_single_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float hddSingleSine(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("hdd_single_sine_f32", tMin, tMax, base);
    }
    /** Calls the C cdd_single_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double cddSingleSine(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("cdd_single_sine", tMin, tMax, base);
    }
    /** Calls the C cdd_single_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float cddSingleSine(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("cdd_single_sine_f32", tMin, tMax, base);
    }
    /** Calls the C hdd_double_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static double hddDoubleSine(double tMin, double tMax, double tMinNext, double base) {
        return NativeAccess.doubleResult("hdd_double_sine", tMin, tMax, tMinNext, base);
    }
    /** Calls the C hdd_double_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static float hddDoubleSine(float tMin, float tMax, float tMinNext, float base) {
        return NativeAccess.floatResult("hdd_double_sine_f32", tMin, tMax, tMinNext, base);
    }
    /** Calls the C cdd_double_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static double cddDoubleSine(double tMin, double tMax, double tMinNext, double base) {
        return NativeAccess.doubleResult("cdd_double_sine", tMin, tMax, tMinNext, base);
    }
    /** Calls the C cdd_double_sine calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static float cddDoubleSine(float tMin, float tMax, float tMinNext, float base) {
        return NativeAccess.floatResult("cdd_double_sine_f32", tMin, tMax, tMinNext, base);
    }
    /** Calls the C cdd_single_sine_horizontal calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static double cddSingleSineHorizontal(double tMin, double tMax, double base, double upper) {
        return NativeAccess.doubleResult("cdd_single_sine_horizontal", tMin, tMax, base, upper);
    }
    /** Calls the C cdd_single_sine_horizontal calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static float cddSingleSineHorizontal(float tMin, float tMax, float base, float upper) {
        return NativeAccess.floatResult("cdd_single_sine_horizontal_f32", tMin, tMax, base, upper);
    }
    /** Calls the C cdd_single_sine_vertical calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static double cddSingleSineVertical(double tMin, double tMax, double base, double upper) {
        return NativeAccess.doubleResult("cdd_single_sine_vertical", tMin, tMax, base, upper);
    }
    /** Calls the C cdd_single_sine_vertical calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static float cddSingleSineVertical(float tMin, float tMax, float base, float upper) {
        return NativeAccess.floatResult("cdd_single_sine_vertical_f32", tMin, tMax, base, upper);
    }
    /** Calls the C cdd_double_sine_horizontal calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static double cddDoubleSineHorizontal(double tMin, double tMax, double tMinNext, double base, double upper) {
        return NativeAccess.doubleResult("cdd_double_sine_horizontal", tMin, tMax, tMinNext, base, upper);
    }
    /** Calls the C cdd_double_sine_horizontal calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static float cddDoubleSineHorizontal(float tMin, float tMax, float tMinNext, float base, float upper) {
        return NativeAccess.floatResult("cdd_double_sine_horizontal_f32", tMin, tMax, tMinNext, base, upper);
    }
    /** Calls the C cdd_double_sine_vertical calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static double cddDoubleSineVertical(double tMin, double tMax, double tMinNext, double base, double upper) {
        return NativeAccess.doubleResult("cdd_double_sine_vertical", tMin, tMax, tMinNext, base, upper);
    }
    /** Calls the C cdd_double_sine_vertical calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @param upper the upper input
     * @return the calculation result */
    public static float cddDoubleSineVertical(float tMin, float tMax, float tMinNext, float base, float upper) {
        return NativeAccess.floatResult("cdd_double_sine_vertical_f32", tMin, tMax, tMinNext, base, upper);
    }
    /** Calls the C hdd_monthly_erbs calculation in caller units.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result */
    public static double hddMonthlyErbs(double tMean, double sigma, double base, double days) {
        return NativeAccess.doubleResult("hdd_monthly_erbs", tMean, sigma, base, days);
    }
    /** Calls the C hdd_monthly_erbs calculation in caller units.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result */
    public static float hddMonthlyErbs(float tMean, float sigma, float base, float days) {
        return NativeAccess.floatResult("hdd_monthly_erbs_f32", tMean, sigma, base, days);
    }
    /** Calls the C cdd_monthly_erbs calculation in caller units.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result */
    public static double cddMonthlyErbs(double tMean, double sigma, double base, double days) {
        return NativeAccess.doubleResult("cdd_monthly_erbs", tMean, sigma, base, days);
    }
    /** Calls the C cdd_monthly_erbs calculation in caller units.
     * @param tMean the tMean input
     * @param sigma the sigma input
     * @param base the base input
     * @param days the days input
     * @return the calculation result */
    public static float cddMonthlyErbs(float tMean, float sigma, float base, float days) {
        return NativeAccess.floatResult("cdd_monthly_erbs_f32", tMean, sigma, base, days);
    }
    /** Calls the C balance_point calculation in caller units.
     * @param tSet the tSet input
     * @param gains the gains input
     * @param ua the ua input
     * @return the calculation result */
    public static double balancePoint(double tSet, double gains, double ua) {
        return NativeAccess.doubleResult("balance_point", tSet, gains, ua);
    }
    /** Calls the C balance_point calculation in caller units.
     * @param tSet the tSet input
     * @param gains the gains input
     * @param ua the ua input
     * @return the calculation result */
    public static float balancePoint(float tSet, float gains, float ua) {
        return NativeAccess.floatResult("balance_point_f32", tSet, gains, ua);
    }
    /** Calls the C degree_day_energy calculation in caller units.
     * @param ua the ua input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result */
    public static double degreeDayEnergy(double ua, double degreeDays, double efficiency) {
        return NativeAccess.doubleResult("degree_day_energy", ua, degreeDays, efficiency);
    }
    /** Calls the C degree_day_energy calculation in caller units.
     * @param ua the ua input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result */
    public static float degreeDayEnergy(float ua, float degreeDays, float efficiency) {
        return NativeAccess.floatResult("degree_day_energy_f32", ua, degreeDays, efficiency);
    }
    /** Calls the C ua_from_energy calculation in caller units.
     * @param energy the energy input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result */
    public static double uaFromEnergy(double energy, double degreeDays, double efficiency) {
        return NativeAccess.doubleResult("ua_from_energy", energy, degreeDays, efficiency);
    }
    /** Calls the C ua_from_energy calculation in caller units.
     * @param energy the energy input
     * @param degreeDays the degreeDays input
     * @param efficiency the efficiency input
     * @return the calculation result */
    public static float uaFromEnergy(float energy, float degreeDays, float efficiency) {
        return NativeAccess.floatResult("ua_from_energy_f32", energy, degreeDays, efficiency);
    }
    /** Calls the C rc1_time_constant calculation in caller units.
     * @param r the r input
     * @param c the c input
     * @return the calculation result */
    public static double rc1TimeConstant(double r, double c) {
        return NativeAccess.doubleResult("rc1_time_constant", r, c);
    }
    /** Calls the C rc1_time_constant calculation in caller units.
     * @param r the r input
     * @param c the c input
     * @return the calculation result */
    public static float rc1TimeConstant(float r, float c) {
        return NativeAccess.floatResult("rc1_time_constant_f32", r, c);
    }
    /** Calls the C rc1_steady calculation in caller units.
     * @param r the r input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result */
    public static double rc1Steady(double r, double tOut, double q) {
        return NativeAccess.doubleResult("rc1_steady", r, tOut, q);
    }
    /** Calls the C rc1_steady calculation in caller units.
     * @param r the r input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result */
    public static float rc1Steady(float r, float tOut, float q) {
        return NativeAccess.floatResult("rc1_steady_f32", r, tOut, q);
    }
    /** Calls the C rc1_step calculation in caller units.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result */
    public static double rc1Step(double r, double c, double dt, double t0, double tOut, double q) {
        return NativeAccess.doubleResult("rc1_step", r, c, dt, t0, tOut, q);
    }
    /** Calls the C rc1_step calculation in caller units.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @return the calculation result */
    public static float rc1Step(float r, float c, float dt, float t0, float tOut, float q) {
        return NativeAccess.floatResult("rc1_step_f32", r, c, dt, t0, tOut, q);
    }
    /** Calls the C rc1_heat_for_setpoint calculation in caller units.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @return the calculation result */
    public static double rc1HeatForSetpoint(double r, double c, double dt, double t0, double tOut, double tSet) {
        return NativeAccess.doubleResult("rc1_heat_for_setpoint", r, c, dt, t0, tOut, tSet);
    }
    /** Calls the C rc1_heat_for_setpoint calculation in caller units.
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @return the calculation result */
    public static float rc1HeatForSetpoint(float r, float c, float dt, float t0, float tOut, float tSet) {
        return NativeAccess.floatResult("rc1_heat_for_setpoint_f32", r, c, dt, t0, tOut, tSet);
    }
    /** Calls the C sherman_grimsrud_flow calculation in caller units.
     * @param ela the ela input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @return the calculation result */
    public static double shermanGrimsrudFlow(double ela, double dt, double wind, double cStack, double cWind) {
        return NativeAccess.doubleResult("sherman_grimsrud_flow", ela, dt, wind, cStack, cWind);
    }
    /** Calls the C sherman_grimsrud_flow calculation in caller units.
     * @param ela the ela input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @return the calculation result */
    public static float shermanGrimsrudFlow(float ela, float dt, float wind, float cStack, float cWind) {
        return NativeAccess.floatResult("sherman_grimsrud_flow_f32", ela, dt, wind, cStack, cWind);
    }
    /** Calls the C enhanced_flow calculation in caller units.
     * @param c the c input
     * @param n the n input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @param shelter the shelter input
     * @return the calculation result */
    public static double enhancedFlow(double c, double n, double dt, double wind, double cStack, double cWind, double shelter) {
        return NativeAccess.doubleResult("enhanced_flow", c, n, dt, wind, cStack, cWind, shelter);
    }
    /** Calls the C enhanced_flow calculation in caller units.
     * @param c the c input
     * @param n the n input
     * @param dt the dt input
     * @param wind the wind input
     * @param cStack the cStack input
     * @param cWind the cWind input
     * @param shelter the shelter input
     * @return the calculation result */
    public static float enhancedFlow(float c, float n, float dt, float wind, float cStack, float cWind, float shelter) {
        return NativeAccess.floatResult("enhanced_flow_f32", c, n, dt, wind, cStack, cWind, shelter);
    }
    /** Calls the C air_changes_per_hour calculation in caller units.
     * @param flow the flow input
     * @param volume the volume input
     * @return the calculation result */
    public static double airChangesPerHour(double flow, double volume) {
        return NativeAccess.doubleResult("air_changes_per_hour", flow, volume);
    }
    /** Calls the C air_changes_per_hour calculation in caller units.
     * @param flow the flow input
     * @param volume the volume input
     * @return the calculation result */
    public static float airChangesPerHour(float flow, float volume) {
        return NativeAccess.floatResult("air_changes_per_hour_f32", flow, volume);
    }
    /** Calls the C stack_pressure calculation in caller units.
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param height the height input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result */
    public static double stackPressure(double rhoOut, double g, double height, double tIn, double tOut) {
        return NativeAccess.doubleResult("stack_pressure", rhoOut, g, height, tIn, tOut);
    }
    /** Calls the C stack_pressure calculation in caller units.
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param height the height input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result */
    public static float stackPressure(float rhoOut, float g, float height, float tIn, float tOut) {
        return NativeAccess.floatResult("stack_pressure_f32", rhoOut, g, height, tIn, tOut);
    }
    /** Calls the C wind_pressure calculation in caller units.
     * @param rho the rho input
     * @param cp the cp input
     * @param speed the speed input
     * @return the calculation result */
    public static double windPressure(double rho, double cp, double speed) {
        return NativeAccess.doubleResult("wind_pressure", rho, cp, speed);
    }
    /** Calls the C wind_pressure calculation in caller units.
     * @param rho the rho input
     * @param cp the cp input
     * @param speed the speed input
     * @return the calculation result */
    public static float windPressure(float rho, float cp, float speed) {
        return NativeAccess.floatResult("wind_pressure_f32", rho, cp, speed);
    }
    /** Calls the C power_law_flow calculation in caller units.
     * @param c the c input
     * @param n the n input
     * @param dp the dp input
     * @return the calculation result */
    public static double powerLawFlow(double c, double n, double dp) {
        return NativeAccess.doubleResult("power_law_flow", c, n, dp);
    }
    /** Calls the C power_law_flow calculation in caller units.
     * @param c the c input
     * @param n the n input
     * @param dp the dp input
     * @return the calculation result */
    public static float powerLawFlow(float c, float n, float dp) {
        return NativeAccess.floatResult("power_law_flow_f32", c, n, dp);
    }
    /** Calls the C leakage_area calculation in caller units.
     * @param c the c input
     * @param n the n input
     * @param dpRef the dpRef input
     * @param rho the rho input
     * @param cd the cd input
     * @return the calculation result */
    public static double leakageArea(double c, double n, double dpRef, double rho, double cd) {
        return NativeAccess.doubleResult("leakage_area", c, n, dpRef, rho, cd);
    }
    /** Calls the C leakage_area calculation in caller units.
     * @param c the c input
     * @param n the n input
     * @param dpRef the dpRef input
     * @param rho the rho input
     * @param cd the cd input
     * @return the calculation result */
    public static float leakageArea(float c, float n, float dpRef, float rho, float cd) {
        return NativeAccess.floatResult("leakage_area_f32", c, n, dpRef, rho, cd);
    }
    /** Calls the C superpose_flows calculation in caller units.
     * @param qStack the qStack input
     * @param qWind the qWind input
     * @param n the n input
     * @param b the b input
     * @return the calculation result */
    public static double superposeFlows(double qStack, double qWind, double n, double b) {
        return NativeAccess.doubleResult("superpose_flows", qStack, qWind, n, b);
    }
    /** Calls the C superpose_flows calculation in caller units.
     * @param qStack the qStack input
     * @param qWind the qWind input
     * @param n the n input
     * @param b the b input
     * @return the calculation result */
    public static float superposeFlows(float qStack, float qWind, float n, float b) {
        return NativeAccess.floatResult("superpose_flows_f32", qStack, qWind, n, b);
    }
    /** Calls the C hdd_single_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double hddSingleTriangle(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("hdd_single_triangle", tMin, tMax, base);
    }
    /** Calls the C hdd_single_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float hddSingleTriangle(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("hdd_single_triangle_f32", tMin, tMax, base);
    }
    /** Calls the C hdd_double_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static double hddDoubleTriangle(double tMin, double tMax, double tMinNext, double base) {
        return NativeAccess.doubleResult("hdd_double_triangle", tMin, tMax, tMinNext, base);
    }
    /** Calls the C hdd_double_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static float hddDoubleTriangle(float tMin, float tMax, float tMinNext, float base) {
        return NativeAccess.floatResult("hdd_double_triangle_f32", tMin, tMax, tMinNext, base);
    }
    /** Calls the C cdd_single_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static double cddSingleTriangle(double tMin, double tMax, double base) {
        return NativeAccess.doubleResult("cdd_single_triangle", tMin, tMax, base);
    }
    /** Calls the C cdd_single_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param base the base input
     * @return the calculation result */
    public static float cddSingleTriangle(float tMin, float tMax, float base) {
        return NativeAccess.floatResult("cdd_single_triangle_f32", tMin, tMax, base);
    }
    /** Calls the C cdd_double_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static double cddDoubleTriangle(double tMin, double tMax, double tMinNext, double base) {
        return NativeAccess.doubleResult("cdd_double_triangle", tMin, tMax, tMinNext, base);
    }
    /** Calls the C cdd_double_triangle calculation in caller units.
     * @param tMin the tMin input
     * @param tMax the tMax input
     * @param tMinNext the tMinNext input
     * @param base the base input
     * @return the calculation result */
    public static float cddDoubleTriangle(float tMin, float tMax, float tMinNext, float base) {
        return NativeAccess.floatResult("cdd_double_triangle_f32", tMin, tMax, tMinNext, base);
    }
    /** Calls the C ach_from_decay calculation in caller units.
     * @param c0 the c0 input
     * @param c1 the c1 input
     * @param cOut the cOut input
     * @param dt the dt input
     * @return the calculation result */
    public static double achFromDecay(double c0, double c1, double cOut, double dt) {
        return NativeAccess.doubleResult("ach_from_decay", c0, c1, cOut, dt);
    }
    /** Calls the C ach_from_decay calculation in caller units.
     * @param c0 the c0 input
     * @param c1 the c1 input
     * @param cOut the cOut input
     * @param dt the dt input
     * @return the calculation result */
    public static float achFromDecay(float c0, float c1, float cOut, float dt) {
        return NativeAccess.floatResult("ach_from_decay_f32", c0, c1, cOut, dt);
    }
    /** Calls the C ach_from_constant_injection calculation in caller units.
     * @param rate the rate input
     * @param conc the conc input
     * @param cOut the cOut input
     * @param volume the volume input
     * @return the calculation result */
    public static double achFromConstantInjection(double rate, double conc, double cOut, double volume) {
        return NativeAccess.doubleResult("ach_from_constant_injection", rate, conc, cOut, volume);
    }
    /** Calls the C ach_from_constant_injection calculation in caller units.
     * @param rate the rate input
     * @param conc the conc input
     * @param cOut the cOut input
     * @param volume the volume input
     * @return the calculation result */
    public static float achFromConstantInjection(float rate, float conc, float cOut, float volume) {
        return NativeAccess.floatResult("ach_from_constant_injection_f32", rate, conc, cOut, volume);
    }
    /** Calls the C hdd_monthly_hitchin calculation in caller units.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result */
    public static double hddMonthlyHitchin(double tMean, double base, double k, double days) {
        return NativeAccess.doubleResult("hdd_monthly_hitchin", tMean, base, k, days);
    }
    /** Calls the C hdd_monthly_hitchin calculation in caller units.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result */
    public static float hddMonthlyHitchin(float tMean, float base, float k, float days) {
        return NativeAccess.floatResult("hdd_monthly_hitchin_f32", tMean, base, k, days);
    }
    /** Calls the C cdd_monthly_hitchin calculation in caller units.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result */
    public static double cddMonthlyHitchin(double tMean, double base, double k, double days) {
        return NativeAccess.doubleResult("cdd_monthly_hitchin", tMean, base, k, days);
    }
    /** Calls the C cdd_monthly_hitchin calculation in caller units.
     * @param tMean the tMean input
     * @param base the base input
     * @param k the k input
     * @param days the days input
     * @return the calculation result */
    public static float cddMonthlyHitchin(float tMean, float base, float k, float days) {
        return NativeAccess.floatResult("cdd_monthly_hitchin_f32", tMean, base, k, days);
    }
    /** Calls the C iso13790_5r1c_step_cn calculation in caller units.
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result */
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
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result */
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
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result */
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
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @return the calculation result */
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
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @param setAir the setAir input
     * @return the calculation result */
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
     * @param building the building input
     * @param dt the dt input
     * @param mass the mass input
     * @param input the input input
     * @param setAir the setAir input
     * @return the calculation result */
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
     * @param phiInt the phiInt input
     * @param phiSol the phiSol input
     * @param airFraction the airFraction input
     * @param aM the aM input
     * @param aT the aT input
     * @param hW the hW input
     * @param hSurface the hSurface input
     * @param out the out input */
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
     * @param phiInt the phiInt input
     * @param phiSol the phiSol input
     * @param airFraction the airFraction input
     * @param aM the aM input
     * @param aT the aT input
     * @param hW the hW input
     * @param hSurface the hSurface input
     * @param out the out input */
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
    /** Calls the C heating_energy_year calculation in caller units.
     * @param meanTemperatures the meanTemperatures input, 12 monthly means
     * @param dailySigmas the dailySigmas input, 12 values
     * @param leapYear true for a leap year
     * @param tSet the tSet input
     * @param gains the gains input
     * @param ua the ua input
     * @param efficiency the efficiency input
     * @param out the out input, 29 values in header field order */
    public static void heatingEnergyYear(double[] meanTemperatures, double[] dailySigmas, boolean leapYear, double tSet, double gains, double ua, double efficiency, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.minimum(out.length, 29, "out");
            MemorySegment meanMemory = NativeAccess.array(arena, meanTemperatures);
            MemorySegment sigmaMemory = NativeAccess.array(arena, dailySigmas);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_year", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, meanMemory, (long) meanTemperatures.length, sigmaMemory, (long) dailySigmas.length, leapYear ? 1 : 0, tSet, gains, ua, efficiency, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C heating_energy_from_degree_days calculation in caller units.
     * @param degreeDaysYear the degreeDaysYear input
     * @param ua the ua input
     * @param efficiency the efficiency input
     * @param out the out input, heat then energy */
    public static void heatingEnergyFromDegreeDays(double degreeDaysYear, double ua, double efficiency, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_from_degree_days", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, degreeDaysYear, ua, efficiency, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C heating_energy_year calculation in caller units.
     * @param meanTemperatures the meanTemperatures input, 12 monthly means
     * @param dailySigmas the dailySigmas input, 12 values
     * @param leapYear true for a leap year
     * @param tSet the tSet input
     * @param gains the gains input
     * @param ua the ua input
     * @param efficiency the efficiency input
     * @param out the out input, 29 values in header field order */
    public static void heatingEnergyYear(float[] meanTemperatures, float[] dailySigmas, boolean leapYear, float tSet, float gains, float ua, float efficiency, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.minimum(out.length, 29, "out");
            MemorySegment meanMemory = NativeAccess.array(arena, meanTemperatures);
            MemorySegment sigmaMemory = NativeAccess.array(arena, dailySigmas);
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_year_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, meanMemory, (long) meanTemperatures.length, sigmaMemory, (long) dailySigmas.length, leapYear ? 1 : 0, tSet, gains, ua, efficiency, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C heating_energy_from_degree_days calculation in caller units.
     * @param degreeDaysYear the degreeDaysYear input
     * @param ua the ua input
     * @param efficiency the efficiency input
     * @param out the out input, heat then energy */
    public static void heatingEnergyFromDegreeDays(float degreeDaysYear, float ua, float efficiency, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            NativeAccess.minimum(out.length, 2, "out");
            MemorySegment outMemory = NativeAccess.array(arena, out);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_from_degree_days_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, degreeDaysYear, ua, efficiency, outMemory, detail);
            NativeAccess.copy(outMemory, out);
            if (code != 0) throw new EnergyBasicException(detail);
        }
    }
    /** Calls the C rc_network_steady calculation in caller units.
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input */
    public static void rcNetworkSteady(double[] capacitance, double[] gOut, double[] g, double tOut, double[] heat, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input */
    public static void rcNetworkSteady(float[] capacitance, float[] gOut, float[] g, float tOut, float[] heat, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param out the out input */
    public static void rcNetworkTimeConstants(double[] capacitance, double[] gOut, double[] g, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param out the out input */
    public static void rcNetworkTimeConstants(float[] capacitance, float[] gOut, float[] g, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input */
    public static void rcNetworkStepExact(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input */
    public static void rcNetworkStepExact(float[] capacitance, float[] gOut, float[] g, float dt, float[] state, float tOut, float[] heat, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input */
    public static void rcNetworkStepCn(double[] capacitance, double[] gOut, double[] g, double dt, double[] state, double tOut, double[] heat, double[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param capacitance the capacitance input
     * @param gOut the gOut input
     * @param g the g input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param heat the heat input
     * @param out the out input */
    public static void rcNetworkStepCn(float[] capacitance, float[] gOut, float[] g, float dt, float[] state, float tOut, float[] heat, float[] out) {
        try (Arena arena = Arena.ofConfined()) {
            if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");
            int n = capacitance.length;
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
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result */
    public static double windSpeedPowerLaw(double speedRef, double zRef, double z, double alpha) {
        return NativeAccess.doubleResult("wind_speed_power_law", speedRef, zRef, z, alpha);
    }
    /** Calls the C wind_speed_power_law calculation in caller units.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result */
    public static float windSpeedPowerLaw(float speedRef, float zRef, float z, float alpha) {
        return NativeAccess.floatResult("wind_speed_power_law_f32", speedRef, zRef, z, alpha);
    }
    /** Calls the C wind_speed_log_law calculation in caller units.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param z0 the z0 input
     * @return the calculation result */
    public static double windSpeedLogLaw(double speedRef, double zRef, double z, double z0) {
        return NativeAccess.doubleResult("wind_speed_log_law", speedRef, zRef, z, z0);
    }
    /** Calls the C wind_speed_log_law calculation in caller units.
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param z0 the z0 input
     * @return the calculation result */
    public static float windSpeedLogLaw(float speedRef, float zRef, float z, float z0) {
        return NativeAccess.floatResult("wind_speed_log_law_f32", speedRef, zRef, z, z0);
    }
    /** Calls the C wind_speed_site calculation in caller units.
     * @param speedMet the speedMet input
     * @param zMet the zMet input
     * @param alphaMet the alphaMet input
     * @param deltaMet the deltaMet input
     * @param z the z input
     * @param alpha the alpha input
     * @param delta the delta input
     * @return the calculation result */
    public static double windSpeedSite(double speedMet, double zMet, double alphaMet, double deltaMet, double z, double alpha, double delta) {
        return NativeAccess.doubleResult("wind_speed_site", speedMet, zMet, alphaMet, deltaMet, z, alpha, delta);
    }
    /** Calls the C wind_speed_site calculation in caller units.
     * @param speedMet the speedMet input
     * @param zMet the zMet input
     * @param alphaMet the alphaMet input
     * @param deltaMet the deltaMet input
     * @param z the z input
     * @param alpha the alpha input
     * @param delta the delta input
     * @return the calculation result */
    public static float windSpeedSite(float speedMet, float zMet, float alphaMet, float deltaMet, float z, float alpha, float delta) {
        return NativeAccess.floatResult("wind_speed_site_f32", speedMet, zMet, alphaMet, deltaMet, z, alpha, delta);
    }
    /** Calls the C wind_pressure_at_height calculation in caller units.
     * @param rho the rho input
     * @param cp the cp input
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result */
    public static double windPressureAtHeight(double rho, double cp, double speedRef, double zRef, double z, double alpha) {
        return NativeAccess.doubleResult("wind_pressure_at_height", rho, cp, speedRef, zRef, z, alpha);
    }
    /** Calls the C wind_pressure_at_height calculation in caller units.
     * @param rho the rho input
     * @param cp the cp input
     * @param speedRef the speedRef input
     * @param zRef the zRef input
     * @param z the z input
     * @param alpha the alpha input
     * @return the calculation result */
    public static float windPressureAtHeight(float rho, float cp, float speedRef, float zRef, float z, float alpha) {
        return NativeAccess.floatResult("wind_pressure_at_height_f32", rho, cp, speedRef, zRef, z, alpha);
    }
    /** Calls the C neutral_level calculation in caller units.
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result */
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
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @return the calculation result */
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
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result */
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
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param base the base input
     * @param kind the kind input
     * @return the calculation result */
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
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param ua the ua input
     * @param balance the balance input
     * @param efficiency the efficiency input
     * @return the calculation result */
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
     * @param binTemps the binTemps input
     * @param hours the hours input
     * @param ua the ua input
     * @param balance the balance input
     * @param efficiency the efficiency input
     * @return the calculation result */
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
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @param out the out input */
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
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param q the q input
     * @param out the out input */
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
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @param out the out input */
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
     * @param r the r input
     * @param c the c input
     * @param dt the dt input
     * @param t0 the t0 input
     * @param tOut the tOut input
     * @param tSet the tSet input
     * @param out the out input */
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
     * @param temps the temps input
     * @param lowest the lowest input
     * @param width the width input
     * @param out the out input */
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
     * @param temps the temps input
     * @param lowest the lowest input
     * @param width the width input
     * @param out the out input */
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
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @param out the out input
     * @return the calculation result */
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
     * @param leaks the leaks input
     * @param rhoOut the rhoOut input
     * @param g the g input
     * @param tIn the tIn input
     * @param tOut the tOut input
     * @param out the out input
     * @return the calculation result */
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
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input */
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
     * @param net the net input
     * @param dt the dt input
     * @param state the state input
     * @param tOut the tOut input
     * @param qAir the qAir input
     * @param qMass the qMass input
     * @param out the out input */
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
     * @return the version text */
    public static String version() { return NativeAccess.textCall("version"); }
    /** Decode an error code.
     * @param code C detail code
     * @return the error kind */
    public static EnergyBasicException.Kind errorKind(int code) { return EnergyBasicException.Kind.fromCode(NativeAccess.call("error_kind", new MemoryLayout[] {ValueLayout.JAVA_INT}, code)); }
    /** Decode an error name.
     * @param code C detail code
     * @return the error name */
    public static String errorKindName(int code) { return NativeAccess.textCall("error_kind_name", code); }
    // BEGIN propagate (generated by tools/gen_java_uncertain.py)
    /** Calls the C hdd_mean propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddMean(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return hddMeanPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_mean_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddMeanPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_mean_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_mean propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddMean(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return cddMeanPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_mean_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddMeanPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_mean_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C hdd_met_office propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddMetOffice(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return hddMetOfficePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_met_office_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddMetOfficePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_met_office_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_met_office propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddMetOffice(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return cddMetOfficePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_met_office_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddMetOfficePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_met_office_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C hdd_single_sine propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddSingleSine(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return hddSingleSinePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_single_sine_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddSingleSinePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_single_sine_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_single_sine propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddSingleSine(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return cddSingleSinePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_single_sine_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddSingleSinePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_single_sine_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C hdd_double_sine propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param tMinNext the tMinNext input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddDoubleSine(Measured tMin, Measured tMax, Measured tMinNext, Measured base) {
        Measured[] inputs = {tMin, tMax, tMinNext, base};
        return hddDoubleSinePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_double_sine_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddDoubleSinePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_double_sine_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "t_min_next", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_double_sine propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param tMinNext the tMinNext input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddDoubleSine(Measured tMin, Measured tMax, Measured tMinNext, Measured base) {
        Measured[] inputs = {tMin, tMax, tMinNext, base};
        return cddDoubleSinePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_double_sine_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddDoubleSinePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_double_sine_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "t_min_next", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_single_sine_horizontal propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @param upper the upper input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddSingleSineHorizontal(Measured tMin, Measured tMax, Measured base, Measured upper) {
        Measured[] inputs = {tMin, tMax, base, upper};
        return cddSingleSineHorizontalPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_single_sine_horizontal_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddSingleSineHorizontalPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_single_sine_horizontal_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base", "upper"}, value, stdDev, corr);
    }
    /** Calls the C cdd_single_sine_vertical propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @param upper the upper input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddSingleSineVertical(Measured tMin, Measured tMax, Measured base, Measured upper) {
        Measured[] inputs = {tMin, tMax, base, upper};
        return cddSingleSineVerticalPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_single_sine_vertical_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddSingleSineVerticalPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_single_sine_vertical_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base", "upper"}, value, stdDev, corr);
    }
    /** Calls the C cdd_double_sine_horizontal propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param tMinNext the tMinNext input with its standard deviation
     * @param base the base input with its standard deviation
     * @param upper the upper input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddDoubleSineHorizontal(Measured tMin, Measured tMax, Measured tMinNext, Measured base, Measured upper) {
        Measured[] inputs = {tMin, tMax, tMinNext, base, upper};
        return cddDoubleSineHorizontalPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_double_sine_horizontal_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddDoubleSineHorizontalPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_double_sine_horizontal_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "t_min_next", "base", "upper"}, value, stdDev, corr);
    }
    /** Calls the C cdd_double_sine_vertical propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param tMinNext the tMinNext input with its standard deviation
     * @param base the base input with its standard deviation
     * @param upper the upper input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddDoubleSineVertical(Measured tMin, Measured tMax, Measured tMinNext, Measured base, Measured upper) {
        Measured[] inputs = {tMin, tMax, tMinNext, base, upper};
        return cddDoubleSineVerticalPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_double_sine_vertical_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddDoubleSineVerticalPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_double_sine_vertical_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "t_min_next", "base", "upper"}, value, stdDev, corr);
    }
    /** Calls the C hdd_monthly_erbs propagation with one measured input per plain input.
     * @param tMean the tMean input with its standard deviation
     * @param sigma the sigma input with its standard deviation
     * @param base the base input with its standard deviation
     * @param days the days input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddMonthlyErbs(Measured tMean, Measured sigma, Measured base, Measured days) {
        Measured[] inputs = {tMean, sigma, base, days};
        return hddMonthlyErbsPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_monthly_erbs_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddMonthlyErbsPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_monthly_erbs_propagate", new String[] {"value"}, new String[] {"t_mean", "sigma", "base", "days"}, value, stdDev, corr);
    }
    /** Calls the C cdd_monthly_erbs propagation with one measured input per plain input.
     * @param tMean the tMean input with its standard deviation
     * @param sigma the sigma input with its standard deviation
     * @param base the base input with its standard deviation
     * @param days the days input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddMonthlyErbs(Measured tMean, Measured sigma, Measured base, Measured days) {
        Measured[] inputs = {tMean, sigma, base, days};
        return cddMonthlyErbsPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_monthly_erbs_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddMonthlyErbsPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_monthly_erbs_propagate", new String[] {"value"}, new String[] {"t_mean", "sigma", "base", "days"}, value, stdDev, corr);
    }
    /** Calls the C balance_point propagation with one measured input per plain input.
     * @param tSet the tSet input with its standard deviation
     * @param gains the gains input with its standard deviation
     * @param ua the ua input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult balancePoint(Measured tSet, Measured gains, Measured ua) {
        Measured[] inputs = {tSet, gains, ua};
        return balancePointPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C balance_point_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] balancePointPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("balance_point_propagate", new String[] {"value"}, new String[] {"t_set", "gains", "ua"}, value, stdDev, corr);
    }
    /** Calls the C degree_day_energy propagation with one measured input per plain input.
     * @param ua the ua input with its standard deviation
     * @param degreeDays the degreeDays input with its standard deviation
     * @param efficiency the efficiency input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult degreeDayEnergy(Measured ua, Measured degreeDays, Measured efficiency) {
        Measured[] inputs = {ua, degreeDays, efficiency};
        return degreeDayEnergyPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C degree_day_energy_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] degreeDayEnergyPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("degree_day_energy_propagate", new String[] {"value"}, new String[] {"ua", "degree_days", "efficiency"}, value, stdDev, corr);
    }
    /** Calls the C ua_from_energy propagation with one measured input per plain input.
     * @param energy the energy input with its standard deviation
     * @param degreeDays the degreeDays input with its standard deviation
     * @param efficiency the efficiency input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult uaFromEnergy(Measured energy, Measured degreeDays, Measured efficiency) {
        Measured[] inputs = {energy, degreeDays, efficiency};
        return uaFromEnergyPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C ua_from_energy_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] uaFromEnergyPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("ua_from_energy_propagate", new String[] {"value"}, new String[] {"energy", "degree_days", "efficiency"}, value, stdDev, corr);
    }
    /** Calls the C rc1_time_constant propagation with one measured input per plain input.
     * @param r the r input with its standard deviation
     * @param c the c input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult rc1TimeConstant(Measured r, Measured c) {
        Measured[] inputs = {r, c};
        return rc1TimeConstantPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C rc1_time_constant_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] rc1TimeConstantPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rc1_time_constant_propagate", new String[] {"value"}, new String[] {"r", "c"}, value, stdDev, corr);
    }
    /** Calls the C rc1_steady propagation with one measured input per plain input.
     * @param r the r input with its standard deviation
     * @param tOut the tOut input with its standard deviation
     * @param q the q input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult rc1Steady(Measured r, Measured tOut, Measured q) {
        Measured[] inputs = {r, tOut, q};
        return rc1SteadyPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C rc1_steady_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] rc1SteadyPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rc1_steady_propagate", new String[] {"value"}, new String[] {"r", "t_out", "q"}, value, stdDev, corr);
    }
    /** Calls the C rc1_step propagation with one measured input per plain input.
     * @param r the r input with its standard deviation
     * @param c the c input with its standard deviation
     * @param dt the dt input with its standard deviation
     * @param t0 the t0 input with its standard deviation
     * @param tOut the tOut input with its standard deviation
     * @param q the q input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult rc1Step(Measured r, Measured c, Measured dt, Measured t0, Measured tOut, Measured q) {
        Measured[] inputs = {r, c, dt, t0, tOut, q};
        return rc1StepPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C rc1_step_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] rc1StepPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rc1_step_propagate", new String[] {"value"}, new String[] {"r", "c", "dt", "t0", "t_out", "q"}, value, stdDev, corr);
    }
    /** Calls the C rc1_heat_for_setpoint propagation with one measured input per plain input.
     * @param r the r input with its standard deviation
     * @param c the c input with its standard deviation
     * @param dt the dt input with its standard deviation
     * @param t0 the t0 input with its standard deviation
     * @param tOut the tOut input with its standard deviation
     * @param tSet the tSet input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult rc1HeatForSetpoint(Measured r, Measured c, Measured dt, Measured t0, Measured tOut, Measured tSet) {
        Measured[] inputs = {r, c, dt, t0, tOut, tSet};
        return rc1HeatForSetpointPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C rc1_heat_for_setpoint_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] rc1HeatForSetpointPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rc1_heat_for_setpoint_propagate", new String[] {"value"}, new String[] {"r", "c", "dt", "t0", "t_out", "t_set"}, value, stdDev, corr);
    }
    /** Calls the C sherman_grimsrud_flow propagation with one measured input per plain input.
     * @param ela the ela input with its standard deviation
     * @param dt the dt input with its standard deviation
     * @param wind the wind input with its standard deviation
     * @param cStack the cStack input with its standard deviation
     * @param cWind the cWind input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult shermanGrimsrudFlow(Measured ela, Measured dt, Measured wind, Measured cStack, Measured cWind) {
        Measured[] inputs = {ela, dt, wind, cStack, cWind};
        return shermanGrimsrudFlowPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C sherman_grimsrud_flow_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] shermanGrimsrudFlowPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("sherman_grimsrud_flow_propagate", new String[] {"value"}, new String[] {"ela", "dt", "wind", "c_stack", "c_wind"}, value, stdDev, corr);
    }
    /** Calls the C enhanced_flow propagation with one measured input per plain input.
     * @param c the c input with its standard deviation
     * @param n the n input with its standard deviation
     * @param dt the dt input with its standard deviation
     * @param wind the wind input with its standard deviation
     * @param cStack the cStack input with its standard deviation
     * @param cWind the cWind input with its standard deviation
     * @param shelter the shelter input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult enhancedFlow(Measured c, Measured n, Measured dt, Measured wind, Measured cStack, Measured cWind, Measured shelter) {
        Measured[] inputs = {c, n, dt, wind, cStack, cWind, shelter};
        return enhancedFlowPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C enhanced_flow_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] enhancedFlowPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("enhanced_flow_propagate", new String[] {"value"}, new String[] {"c", "n", "dt", "wind", "c_stack", "c_wind", "shelter"}, value, stdDev, corr);
    }
    /** Calls the C air_changes_per_hour propagation with one measured input per plain input.
     * @param flow the flow input with its standard deviation
     * @param volume the volume input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult airChangesPerHour(Measured flow, Measured volume) {
        Measured[] inputs = {flow, volume};
        return airChangesPerHourPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C air_changes_per_hour_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] airChangesPerHourPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("air_changes_per_hour_propagate", new String[] {"value"}, new String[] {"flow", "volume"}, value, stdDev, corr);
    }
    /** Calls the C stack_pressure propagation with one measured input per plain input.
     * @param rhoOut the rhoOut input with its standard deviation
     * @param g the g input with its standard deviation
     * @param height the height input with its standard deviation
     * @param tIn the tIn input with its standard deviation
     * @param tOut the tOut input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult stackPressure(Measured rhoOut, Measured g, Measured height, Measured tIn, Measured tOut) {
        Measured[] inputs = {rhoOut, g, height, tIn, tOut};
        return stackPressurePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C stack_pressure_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] stackPressurePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("stack_pressure_propagate", new String[] {"value"}, new String[] {"rho_out", "g", "height", "t_in", "t_out"}, value, stdDev, corr);
    }
    /** Calls the C wind_pressure propagation with one measured input per plain input.
     * @param rho the rho input with its standard deviation
     * @param cp the cp input with its standard deviation
     * @param speed the speed input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult windPressure(Measured rho, Measured cp, Measured speed) {
        Measured[] inputs = {rho, cp, speed};
        return windPressurePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C wind_pressure_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] windPressurePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("wind_pressure_propagate", new String[] {"value"}, new String[] {"rho", "cp", "speed"}, value, stdDev, corr);
    }
    /** Calls the C power_law_flow propagation with one measured input per plain input.
     * @param c the c input with its standard deviation
     * @param n the n input with its standard deviation
     * @param dp the dp input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult powerLawFlow(Measured c, Measured n, Measured dp) {
        Measured[] inputs = {c, n, dp};
        return powerLawFlowPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C power_law_flow_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] powerLawFlowPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("power_law_flow_propagate", new String[] {"value"}, new String[] {"c", "n", "dp"}, value, stdDev, corr);
    }
    /** Calls the C leakage_area propagation with one measured input per plain input.
     * @param c the c input with its standard deviation
     * @param n the n input with its standard deviation
     * @param dpRef the dpRef input with its standard deviation
     * @param rho the rho input with its standard deviation
     * @param cd the cd input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult leakageArea(Measured c, Measured n, Measured dpRef, Measured rho, Measured cd) {
        Measured[] inputs = {c, n, dpRef, rho, cd};
        return leakageAreaPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C leakage_area_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] leakageAreaPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("leakage_area_propagate", new String[] {"value"}, new String[] {"c", "n", "dp_ref", "rho", "cd"}, value, stdDev, corr);
    }
    /** Calls the C superpose_flows propagation with one measured input per plain input.
     * @param qStack the qStack input with its standard deviation
     * @param qWind the qWind input with its standard deviation
     * @param n the n input with its standard deviation
     * @param b the b input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult superposeFlows(Measured qStack, Measured qWind, Measured n, Measured b) {
        Measured[] inputs = {qStack, qWind, n, b};
        return superposeFlowsPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C superpose_flows_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] superposeFlowsPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("superpose_flows_propagate", new String[] {"value"}, new String[] {"q_stack", "q_wind", "n", "b"}, value, stdDev, corr);
    }
    /** Calls the C hdd_single_triangle propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddSingleTriangle(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return hddSingleTrianglePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_single_triangle_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddSingleTrianglePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_single_triangle_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C hdd_double_triangle propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param tMinNext the tMinNext input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddDoubleTriangle(Measured tMin, Measured tMax, Measured tMinNext, Measured base) {
        Measured[] inputs = {tMin, tMax, tMinNext, base};
        return hddDoubleTrianglePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_double_triangle_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddDoubleTrianglePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_double_triangle_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "t_min_next", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_single_triangle propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddSingleTriangle(Measured tMin, Measured tMax, Measured base) {
        Measured[] inputs = {tMin, tMax, base};
        return cddSingleTrianglePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_single_triangle_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddSingleTrianglePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_single_triangle_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "base"}, value, stdDev, corr);
    }
    /** Calls the C cdd_double_triangle propagation with one measured input per plain input.
     * @param tMin the tMin input with its standard deviation
     * @param tMax the tMax input with its standard deviation
     * @param tMinNext the tMinNext input with its standard deviation
     * @param base the base input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddDoubleTriangle(Measured tMin, Measured tMax, Measured tMinNext, Measured base) {
        Measured[] inputs = {tMin, tMax, tMinNext, base};
        return cddDoubleTrianglePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_double_triangle_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddDoubleTrianglePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_double_triangle_propagate", new String[] {"value"}, new String[] {"t_min", "t_max", "t_min_next", "base"}, value, stdDev, corr);
    }
    /** Calls the C ach_from_decay propagation with one measured input per plain input.
     * @param c0 the c0 input with its standard deviation
     * @param c1 the c1 input with its standard deviation
     * @param cOut the cOut input with its standard deviation
     * @param dt the dt input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult achFromDecay(Measured c0, Measured c1, Measured cOut, Measured dt) {
        Measured[] inputs = {c0, c1, cOut, dt};
        return achFromDecayPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C ach_from_decay_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] achFromDecayPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("ach_from_decay_propagate", new String[] {"value"}, new String[] {"c0", "c1", "c_out", "dt"}, value, stdDev, corr);
    }
    /** Calls the C ach_from_constant_injection propagation with one measured input per plain input.
     * @param rate the rate input with its standard deviation
     * @param conc the conc input with its standard deviation
     * @param cOut the cOut input with its standard deviation
     * @param volume the volume input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult achFromConstantInjection(Measured rate, Measured conc, Measured cOut, Measured volume) {
        Measured[] inputs = {rate, conc, cOut, volume};
        return achFromConstantInjectionPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C ach_from_constant_injection_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] achFromConstantInjectionPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("ach_from_constant_injection_propagate", new String[] {"value"}, new String[] {"rate", "conc", "c_out", "volume"}, value, stdDev, corr);
    }
    /** Calls the C hdd_monthly_hitchin propagation with one measured input per plain input.
     * @param tMean the tMean input with its standard deviation
     * @param base the base input with its standard deviation
     * @param k the k input with its standard deviation
     * @param days the days input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult hddMonthlyHitchin(Measured tMean, Measured base, Measured k, Measured days) {
        Measured[] inputs = {tMean, base, k, days};
        return hddMonthlyHitchinPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C hdd_monthly_hitchin_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] hddMonthlyHitchinPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("hdd_monthly_hitchin_propagate", new String[] {"value"}, new String[] {"t_mean", "base", "k", "days"}, value, stdDev, corr);
    }
    /** Calls the C cdd_monthly_hitchin propagation with one measured input per plain input.
     * @param tMean the tMean input with its standard deviation
     * @param base the base input with its standard deviation
     * @param k the k input with its standard deviation
     * @param days the days input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult cddMonthlyHitchin(Measured tMean, Measured base, Measured k, Measured days) {
        Measured[] inputs = {tMean, base, k, days};
        return cddMonthlyHitchinPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C cdd_monthly_hitchin_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] cddMonthlyHitchinPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("cdd_monthly_hitchin_propagate", new String[] {"value"}, new String[] {"t_mean", "base", "k", "days"}, value, stdDev, corr);
    }
    /** Calls the C wind_speed_power_law propagation with one measured input per plain input.
     * @param speedRef the speedRef input with its standard deviation
     * @param zRef the zRef input with its standard deviation
     * @param z the z input with its standard deviation
     * @param alpha the alpha input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult windSpeedPowerLaw(Measured speedRef, Measured zRef, Measured z, Measured alpha) {
        Measured[] inputs = {speedRef, zRef, z, alpha};
        return windSpeedPowerLawPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C wind_speed_power_law_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] windSpeedPowerLawPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("wind_speed_power_law_propagate", new String[] {"value"}, new String[] {"speed_ref", "z_ref", "z", "alpha"}, value, stdDev, corr);
    }
    /** Calls the C wind_speed_log_law propagation with one measured input per plain input.
     * @param speedRef the speedRef input with its standard deviation
     * @param zRef the zRef input with its standard deviation
     * @param z the z input with its standard deviation
     * @param z0 the z0 input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult windSpeedLogLaw(Measured speedRef, Measured zRef, Measured z, Measured z0) {
        Measured[] inputs = {speedRef, zRef, z, z0};
        return windSpeedLogLawPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C wind_speed_log_law_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] windSpeedLogLawPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("wind_speed_log_law_propagate", new String[] {"value"}, new String[] {"speed_ref", "z_ref", "z", "z0"}, value, stdDev, corr);
    }
    /** Calls the C wind_speed_site propagation with one measured input per plain input.
     * @param speedMet the speedMet input with its standard deviation
     * @param zMet the zMet input with its standard deviation
     * @param alphaMet the alphaMet input with its standard deviation
     * @param deltaMet the deltaMet input with its standard deviation
     * @param z the z input with its standard deviation
     * @param alpha the alpha input with its standard deviation
     * @param delta the delta input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult windSpeedSite(Measured speedMet, Measured zMet, Measured alphaMet, Measured deltaMet, Measured z, Measured alpha, Measured delta) {
        Measured[] inputs = {speedMet, zMet, alphaMet, deltaMet, z, alpha, delta};
        return windSpeedSitePropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C wind_speed_site_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] windSpeedSitePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("wind_speed_site_propagate", new String[] {"value"}, new String[] {"speed_met", "z_met", "alpha_met", "delta_met", "z", "alpha", "delta"}, value, stdDev, corr);
    }
    /** Calls the C wind_pressure_at_height propagation with one measured input per plain input.
     * @param rho the rho input with its standard deviation
     * @param cp the cp input with its standard deviation
     * @param speedRef the speedRef input with its standard deviation
     * @param zRef the zRef input with its standard deviation
     * @param z the z input with its standard deviation
     * @param alpha the alpha input with its standard deviation
     * @return the result with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult windPressureAtHeight(Measured rho, Measured cp, Measured speedRef, Measured zRef, Measured z, Measured alpha) {
        Measured[] inputs = {rho, cp, speedRef, zRef, z, alpha};
        return windPressureAtHeightPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null)[0];
    }
    /** Calls the C wind_pressure_at_height_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, one per output with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] windPressureAtHeightPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("wind_pressure_at_height_propagate", new String[] {"value"}, new String[] {"rho", "cp", "speed_ref", "z_ref", "z", "alpha"}, value, stdDev, corr);
    }
    /** Calls the C iso13790_gain_split propagation with one measured input per plain input.
     * @param phiInt the phiInt input with its standard deviation
     * @param phiSol the phiSol input with its standard deviation
     * @param airFraction the airFraction input with its standard deviation
     * @param aM the aM input with its standard deviation
     * @param aT the aT input with its standard deviation
     * @param hW the hW input with its standard deviation
     * @param hSurface the hSurface input with its standard deviation
     * @return the results, in output order with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input or when no output is available */
    public static MeasuredResult[] iso13790GainSplit(Measured phiInt, Measured phiSol, Measured airFraction, Measured aM, Measured aT, Measured hW, Measured hSurface) {
        Measured[] inputs = {phiInt, phiSol, airFraction, aM, aT, hW, hSurface};
        return iso13790GainSplitPropagate(Propagation.values(inputs), Propagation.deviations(inputs), null);
    }
    /** Calls the C iso13790_gain_split_propagate function with arrays and a correlation matrix.
     * @param value the input values, in plain order
     * @param stdDev the input standard deviations, in plain order
     * @param corr the correlation matrix by row, or null for the identity
     * @return the results, in output order with standard deviation and gradient
     * @throws EnergyBasicException for an invalid input, standard deviation or matrix, or when no output is available */
    public static MeasuredResult[] iso13790GainSplitPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("iso13790_gain_split_propagate", new String[] {"phi_air", "phi_surface", "phi_mass"}, new String[] {"phi_int", "phi_sol", "air_fraction", "a_m", "a_t", "h_w", "h_surface"}, value, stdDev, corr);
    }
    // END propagate (generated)
    /** C record of the heating energy of a year, in header field order.
     * @param baseTemperature balance temperature in degC
     * @param degreeDays degree days of the 12 months
     * @param degreeDaysYear degree days of the year
     * @param energyKwhMonths energy of the 12 months in kWh
     * @param energyKwhYear energy of the year in kWh
     * @param heatKwhYear heat of the year in kWh
     * @param meanPowerW mean heat power in W */
    public record HeatingYear(double baseTemperature, double[] degreeDays, double degreeDaysYear, double[] energyKwhMonths, double energyKwhYear, double heatKwhYear, double meanPowerW) {}
    /** C record of the heating energy of a year, single precision.
     * @param baseTemperature balance temperature in degC
     * @param degreeDays degree days of the 12 months
     * @param degreeDaysYear degree days of the year
     * @param energyKwhMonths energy of the 12 months in kWh
     * @param energyKwhYear energy of the year in kWh
     * @param heatKwhYear heat of the year in kWh
     * @param meanPowerW mean heat power in W */
    public record HeatingYearF32(float baseTemperature, float[] degreeDays, float degreeDaysYear, float[] energyKwhMonths, float energyKwhYear, float heatKwhYear, float meanPowerW) {}
    /** C record of heat and energy from the degree days of a year.
     * @param heatKwh heat in kWh
     * @param energyKwh energy in kWh */
    public record HeatingDegreeDays(double heatKwh, double energyKwh) {}
    /** C record of heat and energy from the degree days of a year, single precision.
     * @param heatKwh heat in kWh
     * @param energyKwh energy in kWh */
    public record HeatingDegreeDaysF32(float heatKwh, float energyKwh) {}
    /** Calls the C heating_energy_year calculation in caller units.
     * @param meanTemperatures the 12 monthly mean temperatures in degC
     * @param dailySigmas the 12 daily sigmas in K
     * @param leapYear true for a leap year
     * @param tSet the set temperature in degC
     * @param gains the gains in W
     * @param ua the heat loss coefficient in W/K
     * @param efficiency the efficiency
     * @return the heating record of the year */
    public static HeatingYear heatingEnergyYear(double[] meanTemperatures, double[] dailySigmas, boolean leapYear, double tSet, double gains, double ua, double efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(232, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_year", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, NativeAccess.array(arena, meanTemperatures), (long) meanTemperatures.length, NativeAccess.array(arena, dailySigmas), (long) dailySigmas.length, leapYear ? 1 : 0, tSet, gains, ua, efficiency, out, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            double[] days = new double[12];
            double[] months = new double[12];
            MemorySegment.copy(out, ValueLayout.JAVA_DOUBLE, 8, days, 0, 12);
            MemorySegment.copy(out, ValueLayout.JAVA_DOUBLE, 112, months, 0, 12);
            return new HeatingYear(out.get(ValueLayout.JAVA_DOUBLE, 0), days, out.get(ValueLayout.JAVA_DOUBLE, 104), months, out.get(ValueLayout.JAVA_DOUBLE, 208), out.get(ValueLayout.JAVA_DOUBLE, 216), out.get(ValueLayout.JAVA_DOUBLE, 224));
        }
    }
    /** Calls the C heating_energy_year_f32 calculation in caller units.
     * @param meanTemperatures the 12 monthly mean temperatures in degC
     * @param dailySigmas the 12 daily sigmas in K
     * @param leapYear true for a leap year
     * @param tSet the set temperature in degC
     * @param gains the gains in W
     * @param ua the heat loss coefficient in W/K
     * @param efficiency the efficiency
     * @return the heating record of the year */
    public static HeatingYearF32 heatingEnergyYear(float[] meanTemperatures, float[] dailySigmas, boolean leapYear, float tSet, float gains, float ua, float efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(116, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_year_f32", new MemoryLayout[] {ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.ADDRESS, NativeAccess.SIZE_T, ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, NativeAccess.array(arena, meanTemperatures), (long) meanTemperatures.length, NativeAccess.array(arena, dailySigmas), (long) dailySigmas.length, leapYear ? 1 : 0, tSet, gains, ua, efficiency, out, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            float[] days = new float[12];
            float[] months = new float[12];
            MemorySegment.copy(out, ValueLayout.JAVA_FLOAT, 4, days, 0, 12);
            MemorySegment.copy(out, ValueLayout.JAVA_FLOAT, 56, months, 0, 12);
            return new HeatingYearF32(out.get(ValueLayout.JAVA_FLOAT, 0), days, out.get(ValueLayout.JAVA_FLOAT, 52), months, out.get(ValueLayout.JAVA_FLOAT, 104), out.get(ValueLayout.JAVA_FLOAT, 108), out.get(ValueLayout.JAVA_FLOAT, 112));
        }
    }
    /** Calls the C heating_energy_from_degree_days calculation in caller units.
     * @param degreeDaysYear the degree days of the year in K day
     * @param ua the heat loss coefficient in W/K
     * @param efficiency the efficiency
     * @return heat and energy in kWh */
    public static HeatingDegreeDays heatingEnergyFromDegreeDays(double degreeDaysYear, double ua, double efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_from_degree_days", new MemoryLayout[] {ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, degreeDaysYear, ua, efficiency, out, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new HeatingDegreeDays(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }
    /** Calls the C heating_energy_from_degree_days_f32 calculation in caller units.
     * @param degreeDaysYear the degree days of the year in K day
     * @param ua the heat loss coefficient in W/K
     * @param efficiency the efficiency
     * @return heat and energy in kWh */
    public static HeatingDegreeDaysF32 heatingEnergyFromDegreeDays(float degreeDaysYear, float ua, float efficiency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = NativeAccess.call("heating_energy_from_degree_days_f32", new MemoryLayout[] {ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, degreeDaysYear, ua, efficiency, out, detail);
            if (code != 0) throw new EnergyBasicException(detail);
            return new HeatingDegreeDaysF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }
}
