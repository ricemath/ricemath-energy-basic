package com.ricemath.energybasic;

import java.nio.file.Files;
import java.nio.file.Path;
import java.lang.reflect.Method;
import java.lang.reflect.InvocationTargetException;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Pattern;
import java.util.concurrent.Executors;
import java.util.concurrent.Callable;
import java.util.List;

/** Header coverage, errors, examples and concurrent calls. */
public final class BindingTest {
    private BindingTest() {}
    static void check(boolean value, String message) {
        if (!value) throw new AssertionError(message);
    }
    static String camel(String text) {
        var out = new StringBuilder();
        boolean upper = false;
        for (char c : text.toCharArray()) {
            if (c == '_') upper = true;
            else { out.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return out.toString();
    }
    static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_energybasic.h"));
        var matcher = Pattern.compile("rm_energybasic_(\\w+)\\(([^;]*)\\);").matcher(header);
        Set<String> found = new HashSet<>();
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            boolean single = name.endsWith("_f32");
            String javaName = camel(single ? name.substring(0, name.length() - 4) : name);
            boolean exists = false;
            for (Method method : EnergyBasic.class.getDeclaredMethods()) {
                if (!method.getName().equals(javaName)) continue;
                boolean hasFloat = false;
                for (Class<?> type : method.getParameterTypes()) {
                    hasFloat |= type == float.class || type == float[].class || type.getSimpleName().endsWith("F32");
                }
                if (single == hasFloat) exists = true;
            }
            check(exists, "Missing binding: " + name);
            found.add(javaName); count++;
        }
        check(count == 139, "Unexpected header count: " + count);
        String page = Files.readString(Path.of("java/README.md"));
        for (String name : found) check(page.contains("`" + name + "("), "Undocumented: " + name);
        check(page.contains("```text\n18.0\n"), "Missing example output");
        check(page.contains("catch (EnergyBasicException"), "Missing error example");
        System.out.println("coverage: " + count + " C functions and user page passed");
    }
    static void errors() {
        try {
            EnergyBasic.hddMean(Double.NaN, 20.0, 18.0);
            throw new AssertionError("accepted NaN");
        } catch (EnergyBasicException error) {
            check(error.kind() == EnergyBasicException.Kind.INVALID_INPUT, "kind");
            check(error.field().equals("t_min"), "field");
            check(!error.reason().isEmpty() && error.getMessage().contains("INVALID_INPUT"), "message");
            check(error.position() == 0, "position");
        }
        check(EnergyBasic.balancePoint(20.0, 500.0, 250.0) == 18.0, "recovery");
        check(EnergyBasic.balancePoint(20f, 500f, 250f) == 18f, "float example");
    }
    /** Run the checks. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        coverage(); errors();
        try (var pool = Executors.newFixedThreadPool(4)) {
            Callable<Void> job = () -> {
                for (int i = 0; i < 1000; i++) errors();
                return null;
            };
            for (var result : pool.invokeAll(List.of(job, job, job, job))) result.get();
        }
        System.out.println("errors, example and four threads passed");
    }
}
