package com.ricemath.energybasic;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Replays the repository's native reference stream through public Java methods. */
public final class ReplayTest {
    private ReplayTest() {}
    private static List<Object> scalars(double[] v) {
        var result = new ArrayList<Object>();
        for (double value : v) result.add(value);
        return result;
    }
    private static List<Object> shaped(double[] values, int lead, int[] widths, int... order) {
        List<Object> args = scalars(Arrays.copyOf(values, lead));
        int at = lead;
        for (int width : widths) {
            int size = (int) values[at++] * width;
            args.add(Arrays.copyOfRange(values, at, at + size)); at += size;
        }
        BindingTest.check(at == values.length, "stream shape");
        var result = new ArrayList<Object>();
        for (int index : order) result.add(args.get(index - 1));
        return result;
    }
    private static List<Object> decode(String name, double[] v) {
        List<Object> args = switch (name) {
            case "degree_days_hitchin_months" -> shaped(v, 3, new int[]{2}, 4, 1, 2, 3);
            case "ach_from_decay_series" -> shaped(v, 1, new int[]{1,1}, 2, 3, 1);
            case "degree_day_regression" -> shaped(v, 2, new int[]{1,1}, 3, 4, 1, 2);
            case "variable_base_fit" -> shaped(v, 4, new int[]{1,1}, 5, 6, 1, 2, 3, 4);
            case "neutral_level" -> shaped(v, 4, new int[]{3}, 5, 1, 2, 3, 4);
            case "stack_flows" -> shaped(v, 4, new int[]{3,1}, 5, 1, 2, 3, 4, 6);
            case "rc1_simulate", "rc1_heat_for_setpoints" -> shaped(v, 4, new int[]{1,1,1}, 1, 2, 3, 4, 5, 6, 7);
            case "two_node_simulate" -> shaped(v, 8, new int[]{1,1,1,2}, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
            case "temperature_bins" -> shaped(v, 2, new int[]{1,1}, 3, 1, 2, 4);
            case "degree_days_from_bins" -> shaped(v, 2, new int[]{1,1}, 3, 4, 1, 2);
            case "bin_energy" -> shaped(v, 3, new int[]{1,1}, 4, 5, 1, 2, 3);
            default -> scalars(v);
        };
        if (name.startsWith("two_node_")) {
            args.subList(0, 5).clear();
            args.add(0, Arrays.copyOf(v, 5));
            if (name.equals("two_node_step") || name.equals("two_node_simulate")) {
                args.remove(2); args.remove(2);
                args.add(2, Arrays.copyOfRange(v, 6, 8));
            }
            if (!name.equals("two_node_simulate")) args.add(new double[2]);
        } else if (name.equals("power_law_fit")) {
            int dp = (int) v[0], q = (int) v[1];
            BindingTest.check(v.length == 2 + dp + q, "fit shape");
            args = new ArrayList<>(List.of(Arrays.copyOfRange(v, 2, 2 + dp), Arrays.copyOfRange(v, 2 + dp, v.length)));
        } else if (name.equals("hdd_hourly") || name.equals("cdd_hourly")) {
            args = new ArrayList<>(List.of(Arrays.copyOfRange(v, 1, v.length), v[0]));
        } else if (name.equals("degree_day_sum")) {
            args = new ArrayList<>(List.of(Arrays.copyOfRange(v, 3, v.length), v[0], v[1], v[2]));
        } else if (name.startsWith("iso13790_5r1c_")) {
            args = new ArrayList<>(List.of(Arrays.copyOf(v, 6), v[6], v[7], Arrays.copyOfRange(v, 8, 13)));
            if (name.endsWith("demand_cn")) args.add(v[13]);
        } else if (name.equals("iso13790_gain_split")) {
            args.add(new double[3]);
        } else if (name.startsWith("rc_network_")) {
            int n = (int) v[0], at = 1;
            args = new ArrayList<>();
            for (int width : new int[]{n, n, n*n}) {
                args.add(Arrays.copyOfRange(v, at, at + width)); at += width;
            }
            if (name.contains("step")) {
                args.add(v[at++]);
                args.add(Arrays.copyOfRange(v, at, at + n)); at += n;
            }
            if (!name.endsWith("time_constants")) {
                args.add(v[at++]);
                args.add(Arrays.copyOfRange(v, at, at + n)); at += n;
            }
            BindingTest.check(at == v.length, "network shape");
            args.add(new double[n]);
        }
        return args;
    }
    private static Object convert(Object value, Class<?> type) throws Exception {
        if (type == double.class) return ((Number) value).doubleValue();
        if (type == float.class) return ((Number) value).floatValue();
        if (type == int.class) return ((Number) value).intValue();
        if (type == long.class) return ((Number) value).longValue();
        if (type == double[].class) return value;
        double[] values = (double[]) value;
        if (type == float[].class) {
            float[] result = new float[values.length];
            for (int i = 0; i < result.length; i++) result[i] = (float) values[i];
            return result;
        }
        var components = type.getRecordComponents();
        Class<?>[] types = new Class<?>[components.length];
        Object[] args = new Object[components.length];
        for (int i = 0; i < args.length; i++) {
            types[i] = components[i].getType(); args[i] = convert(values[i], types[i]);
        }
        return type.getDeclaredConstructor(types).newInstance(args);
    }
    private static void flatten(Object value, List<Double> out) throws Exception {
        if (value == null) return;
        if (value instanceof Number number) out.add(number.doubleValue());
        else if (value instanceof double[] array) { for (double x : array) out.add(x); }
        else if (value instanceof float[] array) { for (float x : array) out.add((double) x); }
        else {
            for (var component : value.getClass().getRecordComponents()) flatten(component.getAccessor().invoke(value), out);
        }
    }
    private static String bits(List<Double> values) {
        return String.join(",", values.stream().map(x -> String.format("%016x", Double.doubleToRawLongBits(x))).toList());
    }
    static String replay(String line) throws Exception {
        String[] row = line.split("\t", -1);
        BindingTest.check(row.length == 8 && row[0].equals("R"), "row format");
        boolean single = row[1].equals("f32");
        String name = BindingTest.camel(row[2]);
        Method selected = null;
        for (Method method : EnergyBasic.class.getDeclaredMethods()) {
            boolean hasFloat = Arrays.stream(method.getParameterTypes()).anyMatch(t -> t == float.class || t == float[].class || t.getSimpleName().endsWith("F32"));
            boolean measured = Arrays.stream(method.getParameterTypes()).anyMatch(t -> t == Measured.class);
            if (method.getName().equals(name) && !measured && hasFloat == single) selected = method;
        }
        BindingTest.check(selected != null, "missing replay method " + name);
        double[] values = row[4].isEmpty() ? new double[0] : Arrays.stream(row[4].split(","))
            .mapToDouble(x -> Double.longBitsToDouble(Long.parseUnsignedLong(x, 16))).toArray();
        List<Object> decoded = decode(row[2], values);
        Class<?>[] types = selected.getParameterTypes();
        BindingTest.check(types.length == decoded.size(), name + " argument count " + decoded.size() + " expected " + types.length);
        Object[] args = new Object[types.length];
        for (int i = 0; i < args.length; i++) args[i] = convert(decoded.get(i), types[i]);
        String code = "0", resultBits = "-", field = "-";
        try {
            Object result = selected.invoke(null, args);
            List<Double> flattened = new ArrayList<>();
            flatten(result, flattened);
            var parameters = selected.getParameters();
            for (int i = 0; i < args.length; i++) if (parameters[i].getName().equals("out")) flatten(args[i], flattened);
            resultBits = bits(flattened);
        } catch (InvocationTargetException wrapped) {
            if (!(wrapped.getCause() instanceof EnergyBasicException error)) throw wrapped;
            code = Integer.toString(error.code()); field = error.field().isEmpty() ? "-" : error.field();
        }
        if (!code.equals(row[5]) || !resultBits.equals(row[6]) || !field.equals(row[7])) {
            return row[1] + " " + row[2] + " " + row[3] + ": expected " + String.join("/", row[5], row[6], row[7])
                + "; got " + String.join("/", code, resultBits, field);
        }
        return null;
    }
    /** Run all native rows. @param args path of the reference stream @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        Set<String> functions = new HashSet<>();
        int rows = 0;
        for (String line : lines) {
            if (!line.startsWith("R\t")) continue;
            String difference = replay(line);
            BindingTest.check(difference == null, difference);
            String[] fields = line.split("\t"); functions.add(fields[1] + ":" + fields[2]); rows++;
        }
        BindingTest.check(lines.getLast().equals("END " + rows), "END row count");
        BindingTest.check(rows == 13676 && functions.size() == 136, "exhaustive replay count " + rows + "/" + functions.size());
        for (String precision : List.of("f64", "f32")) {
            for (int column : new int[]{5,6,7}) {
                String[] row = lines.stream().filter(x -> x.startsWith("R\t" + precision + "\t"))
                    .map(x -> x.split("\t", -1)).filter(x -> x[5].equals("0") == (column == 6)).findFirst().orElseThrow();
                row[column] = column == 5 ? Integer.toString(Integer.parseInt(row[column]) + 256) : row[column] + "0";
                BindingTest.check(replay(String.join("\t", row)) != null, "replay must reject altered expectations");
            }
        }
        System.out.println("replay: " + rows + " rows, all 68 functions in both precisions, equal bits; mutation guards passed");
    }
}
