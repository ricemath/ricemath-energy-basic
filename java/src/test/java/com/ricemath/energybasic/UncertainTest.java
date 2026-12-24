package com.ricemath.energybasic;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Uncertainty overloads against the native library and tests/data/uncertain_reference.tsv. */
public final class UncertainTest {
    private UncertainTest() {}
    static void check(boolean value, String message) {
        if (!value) throw new AssertionError(message);
    }
    static void close(double actual, double expected, String message) {
        check(Math.abs(actual - expected) <= 1e-12 + 1e-9 * Math.abs(expected), message + ": " + actual + " != " + expected);
    }
    static String camel(String name) {
        StringBuilder text = new StringBuilder();
        boolean up = false;
        for (char c : name.toCharArray()) {
            if (c == '_') up = true;
            else { text.append(up ? Character.toUpperCase(c) : c); up = false; }
        }
        return text.toString();
    }
    static double[] numbers(String list) {
        String[] parts = list.split(",");
        double[] values = new double[parts.length];
        for (int i = 0; i < parts.length; i++) values[i] = Double.parseDouble(parts[i]);
        return values;
    }
    static Method find(String name, int arguments, Class<?> type) {
        for (Method m : EnergyBasic.class.getMethods()) {
            if (m.getName().equals(name) && m.getParameterCount() == arguments
                && (arguments == 0 || m.getParameterTypes()[0] == type)) return m;
        }
        throw new AssertionError("no method " + name);
    }
    static MeasuredResult[] invoke(Method m, Object... arguments) throws Exception {
        try {
            Object result = m.invoke(null, arguments);
            return result instanceof MeasuredResult one ? new MeasuredResult[] {one} : (MeasuredResult[]) result;
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) throw r;
            throw e;
        }
    }
    /** Scenario: Preserve plain Java calls. */
    static void plainCalls() {
        // Callers compile without casts: overload resolution picks the plain methods.
        double d = EnergyBasic.balancePoint(21.0, 600.0, 200.0);
        float f = EnergyBasic.balancePoint(21.0f, 600.0f, 200.0f);
        check(Double.doubleToLongBits(d) == Double.doubleToLongBits(18.0), "plain double result");
        check(Float.floatToIntBits(f) == Float.floatToIntBits(18.0f), "plain float result");
        MeasuredResult r = EnergyBasic.balancePoint(Measured.exact(21.0), Measured.exact(600.0), Measured.exact(200.0));
        check(Double.doubleToLongBits(r.value()) == Double.doubleToLongBits(d), "nominal bits equal plain bits");
        check(r.stdDev() == 0.0, "all exact inputs give zero deviation");
        try {
            EnergyBasic.hddMean(5.0, 1.0, 1.0);
            check(false, "plain error expected");
        } catch (EnergyBasicException e) {
            check(e.kind() == EnergyBasicException.Kind.INVALID_INPUT, "plain error kind");
        }
    }
    /** Scenario: Replay Java uncertainty references. */
    static int replay(Path table) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(table)) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] f = line.split("\t");
            String function = f[0];
            int output = 0;
            for (String suffix : new String[] {"_air", "_surface", "_mass"}) {
                if (function.startsWith("iso13790_gain_split") && function.endsWith(suffix)) {
                    output = suffix.equals("_air") ? 0 : suffix.equals("_surface") ? 1 : 2;
                    function = "iso13790_gain_split";
                }
            }
            double[] v = numbers(f[1]);
            double[] u = numbers(f[2]);
            double[] g = numbers(f[3]);
            Measured[] inputs = new Measured[v.length];
            Object[] arguments = new Object[v.length];
            for (int i = 0; i < v.length; i++) arguments[i] = inputs[i] = new Measured(v[i], u[i]);
            Method m = find(camel(function), v.length, Measured.class);
            MeasuredResult result = invoke(m, arguments)[output];
            check(result.gradient().length == g.length, function + " gradient length");
            for (int i = 0; i < g.length; i++) close(result.gradient()[i], g[i], function + " gradient " + i);
            close(result.stdDev(), Double.parseDouble(f[4]), function + " stdDev");
            rows++;
        }
        return rows;
    }
    /** Scenario: Propagate correlated and exact inputs. */
    static void correlation() {
        double[] v = {21.0, 600.0, 200.0};
        double[] u = {0.0021, 0.06, 0.02};
        double[][] r = {{1.0, 0.3, 0.0}, {0.3, 1.0, -0.2}, {0.0, -0.2, 1.0}};
        MeasuredResult[] out = EnergyBasic.balancePointPropagate(v, u, r);
        double[] g = out[0].gradient();
        double variance = 0.0;
        for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) variance += g[i] * g[j] * u[i] * u[j] * r[i][j];
        close(out[0].stdDev(), Math.sqrt(variance), "correlated deviation");
        double[][] identity = {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}};
        close(EnergyBasic.balancePointPropagate(v, u, null)[0].stdDev(),
            EnergyBasic.balancePointPropagate(v, u, identity)[0].stdDev(), "omitted matrix is the identity");
        MeasuredResult[] exact = EnergyBasic.balancePointPropagate(v, new double[3], null);
        check(exact[0].stdDev() == 0.0 && exact[0].gradient()[0] == 1.0, "exact inputs: zero deviation, gradient kept");
        double[] partly = {0.0, 0.06, 0.0};
        close(EnergyBasic.balancePointPropagate(v, partly, null)[0].stdDev(), Math.abs(g[1]) * 0.06, "partly exact");
        boolean threw = false;
        try {
            EnergyBasic.balancePointPropagate(v, u, new double[][] {{1.0, 0.3, 0.0}, {0.2, 1.0, 0.0}, {0.0, 0.0, 1.0}});
        } catch (EnergyBasicException e) {
            threw = e.field().equals("corr");
        }
        check(threw, "an asymmetric matrix names corr");
    }
    /** Scenario: Distinguish invalid and near-limit inputs. */
    static void limits() {
        List<LogRecord> records = new ArrayList<>();
        java.util.logging.Logger logger = java.util.logging.Logger.getLogger("com.ricemath.energybasic");
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) { records.add(record); }
            @Override public void flush() { /* nothing to flush */ }
            @Override public void close() { /* nothing to close */ }
        };
        logger.addHandler(handler);
        try {
            try {
                EnergyBasic.degreeDayEnergy(Measured.exact(200.0), Measured.exact(2000.0), Measured.exact(-1.0));
                check(false, "an efficiency out of range must raise");
            } catch (EnergyBasicException e) {
                check(e.kind() == EnergyBasicException.Kind.INVALID_INPUT && e.field().equals("efficiency"), "invalid input names the field");
            }
            check(records.isEmpty(), "no warning for an invalid input");
            MeasuredResult edge = EnergyBasic.degreeDayEnergy(new Measured(200.0, 1.0), new Measured(2000.0, 10.0), new Measured(0.05, 0.04));
            check(edge.warnings().size() == 1 && edge.warnings().get(0).kind().equals("near_limit")
                && "efficiency".equals(edge.warnings().get(0).inputName()), "near_limit names the input");
            check(Double.isFinite(edge.value()) && Double.isFinite(edge.stdDev()), "full result");
            long warnings = records.stream().filter(r -> r.getLevel() == Level.WARNING).count();
            check(warnings == 1, "one WARNING, got " + warnings);
        } finally {
            logger.removeHandler(handler);
        }
    }
    /** Scenario: Preserve corner uncertainty and gradient. */
    static void corner() {
        double[] v = {5.0, 15.0, 10.0};
        MeasuredResult c = EnergyBasic.hddMeanPropagate(v, new double[] {0.1, 0.1, 0.1}, null)[0];
        check((c.note() & 255) == 1, "corner carries near_limit");
        check(c.stdDev() > 0.0 && Double.isFinite(c.stdDev()), "corner deviation");
        for (double g : c.gradient()) check(Double.isFinite(g), "corner gradient");
        MeasuredResult e = EnergyBasic.hddMeanPropagate(v, new double[3], null)[0];
        check(e.stdDev() == 0.0, "exact inputs keep zero uncertainty at the corner");
    }
    /** Scenario: Preserve jump availability and errors. */
    static void jump() {
        try {
            EnergyBasic.hddSingleSine(new Measured(10.0, 0.1), new Measured(10.0, 0.1), new Measured(10.0, 0.1));
            check(false, "a jump with no available output must raise");
        } catch (EnergyBasicException e) {
            check(e.kind() == EnergyBasicException.Kind.OUTPUT_UNAVAILABLE && e.field().equals("value"), 
                "error names the output and reason");
            check(e.reason() != null && !e.reason().isEmpty(), "error names the reason");
        }
        MeasuredResult[] split = EnergyBasic.iso13790GainSplitPropagate(
            new double[] {100.0, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45}, new double[] {0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1}, null);
        check(split.length == 3 && split[0].isAvailable() && split[1].isAvailable() && split[2].isAvailable(), "other outputs stay normal");
    }
    /** Run all scenarios; the argument is the path of uncertain_reference.tsv. */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        plainCalls();
        int rows = replay(Path.of(args[0]));
        check(rows >= 100, "reference rows replayed: " + rows);
        correlation();
        limits();
        corner();
        jump();
        check(System.nanoTime() - start < 60_000_000_000L, "the test runs in under one minute");
        System.out.println("UncertainTest ok, " + rows + " reference rows");
    }
}
