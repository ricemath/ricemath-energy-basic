package com.ricemath.energybasic;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Measured inputs, results, warnings and errors; needs no native library. */
public final class MeasuredTest {
    private MeasuredTest() {}
    static void check(boolean value, String message) {
        if (!value) throw new AssertionError(message);
    }
    static void construct() {
        var m = new Measured(3.5, 0.25);
        check(m.value() == 3.5 && m.stdDev() == 0.25, "record keeps value and std dev");
        check(Measured.exact(2.0).stdDev() == 0.0 && Measured.exact(2.0).value() == 2.0, "exact");
    }
    static void reject() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                check(false, "accepted " + bad);
            } catch (EnergyBasicException e) {
                check(e.field().equals("std_dev"), "field");
                check(e.kind() == EnergyBasicException.Kind.INVALID_STD_DEV, "kind");
            }
        }
    }
    static void warning() {
        var seen = new ArrayList<LogRecord>();
        var logger = java.util.logging.Logger.getLogger("com.ricemath.energybasic");
        Handler handler = new Handler() {
            @Override public void publish(LogRecord r) { seen.add(r); }
            @Override public void flush() {}
            @Override public void close() {}
        };
        logger.addHandler(handler);
        try {
            var r = new MeasuredResult("flow", 4.0, 0.5, 1 + 256 * 2, new double[] {1.0, 2.0, 3.0},
                List.of("c", "n", "dp"), null);
            check(r.value() == 4.0 && r.stdDev() == 0.5 && r.gradient()[2] == 3.0, "readable");
            check(r.isAvailable(), "available");
            check(r.warnings().size() == 1 && r.warnings().get(0).inputName().equals("dp"), "warnings");
            check(r.toString().contains("dp"), "toString names input");
            long count = seen.stream().filter(x -> x.getLevel() == Level.WARNING).count();
            check(seen.size() == 1 && count == 1, "one WARNING, saw " + seen.size());
        } finally {
            logger.removeHandler(handler);
        }
    }
    static void unavailable() {
        var bad = new MeasuredResult("q", Double.NaN, Double.NaN, 2 + 256, null, List.of("a", "b"), "no root");
        check(!bad.isAvailable(), "not available");
        try {
            bad.value();
            check(false, "read succeeded");
        } catch (EnergyBasicException e) {
            check(e.kind() == EnergyBasicException.Kind.OUTPUT_UNAVAILABLE, "kind");
            check(e.field().equals("q") && e.reason().equals("no root"), "output and reason");
        }
        var good = new MeasuredResult("p", 1.0, 0.1, 0, null, List.of("a", "b"), null);
        check(good.value() == 1.0 && good.warnings().isEmpty(), "other output readable");
    }
    /** Run the checks.
     * @param args unused */
    public static void main(String[] args) {
        construct(); reject(); warning(); unavailable();
        System.out.println("MeasuredTest ok");
    }
}
