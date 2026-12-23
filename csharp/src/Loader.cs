using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.EnergyBasic;

/// <summary>Finds the C library: the file named by RICEMATH_ENERGY_BASIC_LIB, else the package, else the system.</summary>
internal static class Loader
{
    internal const string LibraryName = "ricemath_energy_basic_capi";
    internal const string Variable = "RICEMATH_ENERGY_BASIC_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_energy_basic_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_energy_basic_capi.dylib"
        : "libricemath_energy_basic_capi.so";

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X86 => "x86",
            _ => "x64",
        };
        return os + "-" + arch;
    }

    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        string? path = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(path))
        {
            if (NativeLibrary.TryLoad(path, out IntPtr named))
            {
                return named;
            }

            throw new DllNotFoundException(Message("the file named by " + Variable + " (" + path + ") cannot be loaded"));
        }

        string dir = AppContext.BaseDirectory;
        foreach (string candidate in new[]
        {
            Path.Combine(dir, "runtimes", Rid(), "native", FileName),
            Path.Combine(dir, FileName),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(Message("no library was found"));
    }

    private static string Message(string reason) =>
        "ricemath-energy-basic: " + reason + ". Set the environment variable " + Variable
        + " to the full path of the file " + FileName + ".";
}
