package com.ricemath.energybasic;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.Arrays;
import java.util.List;

/** Shared call of the C _propagate exports; the generated overloads of EnergyBasic use it. */
final class Propagation {
    private Propagation() {}

    static MeasuredResult[] run(String function, String[] outputs, String[] inputs,
            double[] value, double[] stdDev, double[][] corr) {
        int n = inputs.length;
        int k = outputs.length;
        if (value == null || stdDev == null) throw new IllegalArgumentException("value and stdDev must not be null");
        if (value.length != n) throw new IllegalArgumentException("value needs " + n + " elements");
        if (stdDev.length != n) throw new IllegalArgumentException("stdDev needs " + n + " elements");
        double[] flat = null;
        if (corr != null) {
            if (corr.length != n) throw new IllegalArgumentException("corr needs " + n + " rows");
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (corr[i] == null || corr[i].length != n) {
                    throw new IllegalArgumentException("corr needs " + n + " columns in row " + i);
                }
                System.arraycopy(corr[i], 0, flat, i * n, n);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8L * k, 8);
            MemorySegment outStdDev = arena.allocate(8L * k, 8);
            MemorySegment outNote = arena.allocate(4L * k, 4);
            MemorySegment grad = arena.allocate(8L * k * n, 8);
            MemorySegment detail = arena.allocate(208, 8);
            MemorySegment corrMemory = flat == null ? MemorySegment.NULL : NativeAccess.array(arena, flat);
            MemoryLayout[] layouts = new MemoryLayout[8];
            Arrays.fill(layouts, ValueLayout.ADDRESS);
            int code = NativeAccess.call(function, layouts, NativeAccess.array(arena, value),
                NativeAccess.array(arena, stdDev), corrMemory, out, outStdDev, outNote, grad, detail);
            if (code != 0) {
                EnergyBasicException error = new EnergyBasicException(detail);
                // No output remains: name the output together with the native reason.
                if (error.kind() == EnergyBasicException.Kind.NO_VALUE && error.field().isEmpty()) {
                    throw new EnergyBasicException(EnergyBasicException.Kind.OUTPUT_UNAVAILABLE, outputs[0],
                        error.reason(), -1);
                }
                throw error;
            }
            List<String> names = List.of(inputs);
            MeasuredResult[] results = new MeasuredResult[k];
            int available = 0;
            for (int j = 0; j < k; j++) {
                int note = outNote.getAtIndex(ValueLayout.JAVA_INT, j);
                boolean usable = (note & 255) != 2;
                if (usable) available++;
                double[] row = null;
                if (usable) {
                    row = new double[n];
                    MemorySegment.copy(grad, ValueLayout.JAVA_DOUBLE, 8L * j * n, row, 0, n);
                }
                String reason = usable ? null : NativeAccess.textCall("note_text", note);
                results[j] = new MeasuredResult(outputs[j], out.getAtIndex(ValueLayout.JAVA_DOUBLE, j),
                    outStdDev.getAtIndex(ValueLayout.JAVA_DOUBLE, j), note, row, names, reason);
            }
            if (available == 0) {
                MeasuredResult first = results[0];
                throw new EnergyBasicException(EnergyBasicException.Kind.OUTPUT_UNAVAILABLE, first.output(),
                    first.reason(), (first.note() >>> 8) - 1);
            }
            return results;
        }
    }

    static double[] values(Measured[] inputs) {
        double[] v = new double[inputs.length];
        for (int i = 0; i < v.length; i++) v[i] = inputs[i].value();
        return v;
    }

    static double[] deviations(Measured[] inputs) {
        double[] u = new double[inputs.length];
        for (int i = 0; i < u.length; i++) u[i] = inputs[i].stdDev();
        return u;
    }
}
