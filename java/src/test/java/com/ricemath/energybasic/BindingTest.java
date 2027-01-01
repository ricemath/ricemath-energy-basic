package com.ricemath.energybasic;

import java.nio.file.Files;
import java.nio.file.Path;
import java.lang.reflect.Method;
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
    static boolean deferredNumberForm(String name, Set<String> names) {
        // The forms of this language come with its own task (docs/language-coverage.md).
        for (String suffix : List.of("_ratio", "_i64")) {
            if (name.endsWith(suffix) && names.contains(name.substring(0, name.length() - suffix.length()))) {
                return true;
            }
        }
        return false;
    }
    static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_energybasic.h"));
        var matcher = Pattern.compile("rm_energybasic_(\\w+)\\(([^;]*)\\);").matcher(header);
        Set<String> names = new HashSet<>();
        while (matcher.find()) names.add(matcher.group(1));
        check(deferredNumberForm("hdd_mean_ratio", names), "ratio form exception");
        check(deferredNumberForm("hdd_mean_i64", names), "integer form exception");
        check(!deferredNumberForm("hdd_mean_f32", names), "float bindings remain required");
        check(!deferredNumberForm("hdd_mean", names), "plain bindings remain required");
        check(!deferredNumberForm("unknown_ratio", names), "orphan ratio binding remains required");
        check(!deferredNumberForm("unknown_i64", names), "orphan integer binding remains required");
        matcher.reset();
        Set<String> found = new HashSet<>();
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            if (deferredNumberForm(name, names)) continue;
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
        check(count == 143, "Unexpected header count: " + count);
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
            check(error.set() == 0 && error.expected() == 0 && error.found() == 0
                && error.index() == 0 && error.expectedValue() == 0 && error.foundValue() == 0,
                "unset detail fields must be zero");
        }
        check(EnergyBasic.balancePoint(20.0, 500.0, 250.0) == 18.0, "recovery");
        check(EnergyBasic.balancePoint(20f, 500f, 250f) == 18f, "float example");
    }
    static void boundaries() {
        check(!EnergyBasic.version().isBlank(), "version");
        check(EnergyBasic.errorKind(0) == EnergyBasicException.Kind.OK, "success kind");
        check(EnergyBasic.errorKind(257) == EnergyBasicException.Kind.INVALID_INPUT, "decoded kind");
        check(EnergyBasic.errorKindName(257).equals("invalid_input"), "kind name");
        try {
            EnergyBasic.powerLawFit(new double[]{1, 2}, new double[]{1});
            throw new AssertionError("accepted mismatched fit slices");
        } catch (EnergyBasicException error) {
            check(error.kind() == EnergyBasicException.Kind.INVALID_INPUT, "slice error");
        }
        try {
            EnergyBasic.variableBaseFit(new double[]{1, 2}, new double[]{1, 2}, 0, 0.0, 20.0, -1L);
            throw new AssertionError("accepted negative unsigned search count");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("steps"), "count diagnostic");
        }
        double[] hours = {2, 3};
        EnergyBasic.temperatureBins(new double[]{0.1, 1.1}, 0.0, 1.0, hours);
        check(hours[0] == 3 && hours[1] == 4, "initialized buffer must accumulate");
        float[] singleHours = {2, 3};
        EnergyBasic.temperatureBins(new float[]{0.1f, 1.1f}, 0f, 1f, singleHours);
        check(singleHours[0] == 3 && singleHours[1] == 4, "float buffer must accumulate");
        try {
            EnergyBasic.degreeDaySum(new double[]{1}, 18.0, 0, 0);
            throw new AssertionError("accepted incomplete day pair");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("records"), "shape diagnostic");
        }
        try {
            EnergyBasic.rcNetworkSteady(new double[]{1, 1}, new double[]{1, 1},
                new double[]{0}, 10.0, new double[]{0, 0}, new double[2]);
            throw new AssertionError("accepted short matrix");
        } catch (IllegalArgumentException expected) {
            check(expected.getMessage().contains("g"), "matrix diagnostic");
        }
    }
    static void pageExample() throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        String code = page.split("```java\n", 2)[1].split("```", 2)[0];
        String expected = page.split("```text\n", 2)[1].split("```", 2)[0].strip();
        Path directory = Files.createTempDirectory(Path.of("target/java"), "example-");
        Path source = directory.resolve("Example.java");
        Path compiled = directory.resolve("Example.class");
        try {
            Files.writeString(source, code);
            var compiler = javax.tools.ToolProvider.getSystemJavaCompiler();
            check(compiler.run(null, null, null, "--release", "22", "-Xlint:all", "-Werror",
                "-cp", System.getProperty("java.class.path"), source.toString()) == 0, "README example compile");
            Path executable = Path.of(System.getProperty("java.home"), "bin", "java");
            var command = new java.util.ArrayList<String>(List.of(executable.toString(), "--enable-native-access=ALL-UNNAMED"));
            String library = System.getProperty("ricemath.energy-basic.lib");
            if (library != null) command.add("-Dricemath.energy-basic.lib=" + library);
            command.addAll(List.of("-cp", System.getProperty("java.class.path") + java.io.File.pathSeparator + directory, "Example"));
            Process process = new ProcessBuilder(command).start();
            if (!process.waitFor(5, java.util.concurrent.TimeUnit.SECONDS)) {
                process.destroyForcibly(); throw new AssertionError("README example timeout");
            }
            String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8).strip();
            check(process.exitValue() == 0 && output.equals(expected), "README example output: " + output);
        } finally {
            Files.deleteIfExists(compiled); Files.deleteIfExists(source); Files.delete(directory);
        }
    }
    /** Run the checks. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        coverage(); errors(); boundaries(); pageExample();
        try (var pool = Executors.newFixedThreadPool(4)) {
            Callable<Void> job = () -> {
                for (int i = 0; i < 1000; i++) errors();
                return null;
            };
            for (var result : pool.invokeAll(List.of(job, job, job, job))) result.get();
        }
        System.out.println("errors, array boundaries, compiled README example and four threads passed");
    }
}
