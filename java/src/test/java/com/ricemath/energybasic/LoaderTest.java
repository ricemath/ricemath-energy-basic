package com.ricemath.energybasic;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Tests loader precedence in isolated JVMs, including jar resources and diagnostics. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String run(Path library, String property, String environment, Path resource, boolean expectSuccess) throws Exception {
        String executable = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        List<String> command = new ArrayList<>(List.of(executable, "--enable-native-access=ALL-UNNAMED"));
        command.add("-Djava.library.path=" + (library == null ? Path.of("target/no-java-library").toAbsolutePath() : library.getParent()));
        if (property != null) command.add("-Dricemath.energy-basic.lib=" + property);
        command.add("-cp");
        command.add(System.getProperty("java.class.path") + (resource == null ? "" : java.io.File.pathSeparator + resource));
        command.add(LoaderTest.class.getName()); command.add("child");
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ENERGY_BASIC_LIB");
        if (environment != null) builder.environment().put("RICEMATH_ENERGY_BASIC_LIB", environment);
        Process process = builder.start();
        boolean finished = process.waitFor(5, TimeUnit.SECONDS);
        if (!finished) { process.destroyForcibly(); throw new AssertionError("loader timeout"); }
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        BindingTest.check((process.exitValue() == 0) == expectSuccess, output);
        if (expectSuccess) BindingTest.check(output.contains("18.0"), output);
        else {
            BindingTest.check(output.contains("ricemath.energy-basic.lib"), output);
            BindingTest.check(output.contains(System.mapLibraryName("ricemath_energy_basic_capi")), output);
        }
        return output;
    }
    /** Run loader cases. @param args native library path, or child @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("child")) {
            System.out.println(EnergyBasic.balancePoint(20.0, 500.0, 250.0)); return;
        }
        Path library = Path.of(args[0]).toAbsolutePath();
        String missing = Path.of("target/no-java-library", library.getFileName().toString()).toAbsolutePath().toString();
        run(null, library.toString(), missing, null, true);
        run(null, null, library.toString(), null, true);
        run(null, missing, library.toString(), null, false);
        run(library, null, null, null, true);
        run(null, null, null, null, false);
        // Computed here: touching NativeAccess in the parent JVM would load the library without a property.
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch").equals("amd64") ? "x86_64"
            : System.getProperty("os.arch").equals("arm64") ? "aarch64" : System.getProperty("os.arch");
        String platform = (os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux") + "-" + arch;
        for (String directory : List.of("native/" + platform + "/")) {
            Path jar = Files.createTempFile(Path.of("target/java"), "loader-", ".jar");
            try {
                try (var output = new JarOutputStream(Files.newOutputStream(jar))) {
                    output.putNextEntry(new JarEntry(directory + library.getFileName()));
                    Files.copy(library, output); output.closeEntry();
                }
                run(null, null, null, jar, true);
                run(null, missing, null, jar, false);
                Path other = Files.createTempFile(Path.of("target/java"), "loader-other-", ".jar");
                try (var output = new JarOutputStream(Files.newOutputStream(other))) {
                    output.putNextEntry(new JarEntry("native/other-arch/" + library.getFileName()));
                    Files.copy(library, output); output.closeEntry();
                }
                try { BindingTest.check(run(null, null, null, other, false).contains(platform), "platform named"); }
                finally { Files.delete(other); }
            } finally { Files.delete(jar); }
        }
        System.out.println("loader: property, environment, jar path, system path and failure diagnostics passed");
    }
}
