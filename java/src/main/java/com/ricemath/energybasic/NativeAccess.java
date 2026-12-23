package com.ricemath.energybasic;

import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.io.IOException;
import java.util.concurrent.ConcurrentHashMap;

// FFM downcalls and bounded access to static C strings require restricted methods.
@SuppressWarnings("restricted")
final class NativeAccess {
    static final ValueLayout.OfLong SIZE_T = ValueLayout.JAVA_LONG;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private NativeAccess() {}

    private static SymbolLookup load() {
        if (ValueLayout.ADDRESS.byteSize() != 8) {
            throw new UnsupportedOperationException("The Java binding requires a 64-bit JVM");
        }
        String file = System.mapLibraryName("ricemath_energy_basic_capi");
        String configured = System.getProperty("ricemath.energy-basic.lib");
        if (configured == null || configured.isBlank()) configured = System.getenv("RICEMATH_ENERGY_BASIC_LIB");
        try {
            if (configured != null && !configured.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(configured).toAbsolutePath(), Arena.global());
            }
            String platform = platform();
            String resource = "/native/" + platform + "/" + file;
            try (var stream = NativeAccess.class.getResourceAsStream(resource)) {
                if (stream != null) {
                    Path folder = Files.createTempDirectory("ricemath-energy-basic-");
                    Path extracted = folder.resolve(file);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        try { Files.deleteIfExists(extracted); Files.deleteIfExists(folder); }
                        catch (IOException ignored) { /* a loaded file may stay on Windows */ }
                    }));
                    Files.copy(stream, extracted);
                    return SymbolLookup.libraryLookup(extracted, Arena.global());
                }
            }
            try {
                System.loadLibrary("ricemath_energy_basic_capi");
            } catch (UnsatisfiedLinkError missing) {
                throw new UnsatisfiedLinkError("The jar holds no library for platform " + platform
                    + " (" + resource + "); set -Dricemath.energy-basic.lib=/path/" + file
                    + " or RICEMATH_ENERGY_BASIC_LIB. " + missing.getMessage());
            }
            return SymbolLookup.loaderLookup();
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            throw new UnsatisfiedLinkError("Cannot load " + file
                + "; set -Dricemath.energy-basic.lib=/path/" + file
                + " or RICEMATH_ENERGY_BASIC_LIB. " + error.getMessage());
        }
    }
    /** Platform folder name: os (linux, macos, windows) and arch (x86_64, aarch64). */
    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64")) arch = "x86_64";
        else if (arch.equals("arm64") || arch.equals("aarch64")) arch = "aarch64";
        return (os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux") + "-" + arch;
    }
    static int call(String name, MemoryLayout[] layouts, Object... arguments) {
        var handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find("rm_energybasic_" + key).orElseThrow(),
            FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts)));
        try {
            return (int) handle.invokeWithArguments(arguments);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native invocation failed: " + name, error);
        }
    }
    // Numeric calls share output allocation, ABI layouts, error decoding and arena lifetime.
    private static Number numericResult(String name, ValueLayout layout, Object[] inputs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment output = arena.allocate(layout);
            MemorySegment detail = arena.allocate(208, 8);
            MemoryLayout[] layouts = new MemoryLayout[inputs.length + 2];
            Object[] arguments = java.util.Arrays.copyOf(inputs, inputs.length + 2);
            for (int i = 0; i < inputs.length; i++) {
                layouts[i] = inputs[i] instanceof Integer ? ValueLayout.JAVA_INT : layout;
            }
            layouts[inputs.length] = ValueLayout.ADDRESS;
            layouts[inputs.length + 1] = ValueLayout.ADDRESS;
            arguments[inputs.length] = output;
            arguments[inputs.length + 1] = detail;
            if (call(name, layouts, arguments) != 0) throw new EnergyBasicException(detail);
            // Separate branches avoid Java's conditional numeric promotion of Float to Double.
            if (layout == ValueLayout.JAVA_FLOAT) return output.get(ValueLayout.JAVA_FLOAT, 0);
            return output.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }
    static double doubleResult(String name, Object... inputs) {
        return numericResult(name, ValueLayout.JAVA_DOUBLE, inputs).doubleValue();
    }
    static float floatResult(String name, Object... inputs) {
        return numericResult(name, ValueLayout.JAVA_FLOAT, inputs).floatValue();
    }
    static String textCall(String name, int... codes) {
        var descriptor = codes.length == 0 ? FunctionDescriptor.of(ValueLayout.ADDRESS)
            : FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT);
        var handle = LINKER.downcallHandle(LIBRARY.find("rm_energybasic_" + name).orElseThrow(), descriptor);
        try {
            MemorySegment text = (MemorySegment) (codes.length == 0 ? handle.invoke() : handle.invoke(codes[0]));
            return text.reinterpret(1024).getString(0);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native text call failed", error);
        }
    }
    static void minimum(int actual, int required, String name) {
        if (actual < required) throw new IllegalArgumentException(name + " needs at least " + required + " elements");
    }
    static void multiple(int actual, int width, String name) {
        if (actual % width != 0) throw new IllegalArgumentException(name + " needs complete records of " + width);
    }
    static MemorySegment array(Arena arena, double[] values) {
        MemorySegment memory = arena.allocate(Math.max(8L, values.length * 8L), 8);
        MemorySegment.copy(values, 0, memory, ValueLayout.JAVA_DOUBLE, 0, values.length);
        return memory;
    }
    static MemorySegment array(Arena arena, float[] values) {
        MemorySegment memory = arena.allocate(Math.max(4L, values.length * 4L), 4);
        MemorySegment.copy(values, 0, memory, ValueLayout.JAVA_FLOAT, 0, values.length);
        return memory;
    }
    static void copy(MemorySegment memory, double[] values) {
        MemorySegment.copy(memory, ValueLayout.JAVA_DOUBLE, 0, values, 0, values.length);
    }
    static void copy(MemorySegment memory, float[] values) {
        MemorySegment.copy(memory, ValueLayout.JAVA_FLOAT, 0, values, 0, values.length);
    }
}
