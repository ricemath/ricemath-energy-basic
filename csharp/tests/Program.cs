using System.Diagnostics;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.EnergyBasic;
using Lib = RiceMath.EnergyBasic.EnergyBasic;

namespace EnergyBasic.Tests;

internal static class Program
{
    private static int failures;

    internal static void Check(bool condition, string message)
    {
        if (!condition)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--loader")
        {
            try
            {
                _ = Lib.Version();
                return 0;
            }
            catch (DllNotFoundException error)
            {
                Console.WriteLine(error.Message);
                return 3;
            }
        }

        if (args.Length != 4)
        {
            Console.Error.WriteLine("usage: EnergyBasic.Tests <reference.tsv> <header> <readme> <uncertain_reference.tsv>");
            return 2;
        }

        try
        {
            Replay.Run(args[0]);
            Uncertain.Run(args[3], args[2]);
            Coverage(args[1], args[2]);
            Errors();
            Threads();
            Loader();
            Spans();
        }
        catch (Exception error)
        {
            Check(false, "unexpected exception: " + error);
        }

        Console.WriteLine(failures == 0 ? "csharp tests: all passed" : "csharp tests: " + failures + " failed");
        return failures == 0 ? 0 : 1;
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => p.Length == 0 ? p : char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool MentionsSingle(MethodInfo method) =>
        method.GetParameters().Select(p => p.ParameterType).Append(method.ReturnType)
            .Any(t => t.ToString().Contains("Single", StringComparison.Ordinal) || t.Name.EndsWith("F32", StringComparison.Ordinal));

    private static bool DeferredNumberForm(string name, HashSet<string> names)
    {
        // The forms of this language come with its own task (docs/language-coverage.md).
        return new[] { "_ratio", "_i64" }.Any(suffix =>
            name.EndsWith(suffix, StringComparison.Ordinal) && names.Contains(name[..^suffix.Length]));
    }

    private static void Coverage(string header, string readme)
    {
        string text = File.ReadAllText(header);
        string page = File.ReadAllText(readme);
        var excluded = new HashSet<string>(
            Regex.Matches(page, @"^Not callable from C#:(.*)$", RegexOptions.Multiline)
                .SelectMany(m => m.Groups[1].Value.Split(new[] { ',', ' ' }, StringSplitOptions.RemoveEmptyEntries)));
        var methods = typeof(Lib).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var names = Regex.Matches(text, @"[ *](rm_energybasic_\w+)\(").Select(m => m.Groups[1].Value).ToList();
        Check(names.Count > 130, "header lists the functions, found " + names.Count);
        var shortNames = names.Select(n => n["rm_energybasic_".Length..]).ToHashSet();
        Check(DeferredNumberForm("hdd_mean_ratio", shortNames), "ratio form exception");
        Check(DeferredNumberForm("hdd_mean_i64", shortNames), "integer form exception");
        Check(!DeferredNumberForm("hdd_mean_f32", shortNames), "float bindings remain required");
        Check(!DeferredNumberForm("hdd_mean", shortNames), "plain bindings remain required");
        Check(!DeferredNumberForm("unknown_ratio", shortNames), "orphan ratio binding remains required");
        Check(!DeferredNumberForm("unknown_i64", shortNames), "orphan integer binding remains required");
        foreach (string full in names)
        {
            string name = full["rm_energybasic_".Length..];
            if (DeferredNumberForm(name, shortNames))
            {
                continue;
            }

            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = single ? name[..^4] : name;
            bool found = methods.Any(m => m.Name == Pascal(baseName) && (!single || MentionsSingle(m)));
            Check(found || excluded.Contains(name), "no C# method and no named reason for " + name);
        }
    }

    private static void Errors()
    {
        var error = Assert<EnergyBasicException>(() => Lib.HddMean(double.NaN, 20.0, 18.0));
        Check(error.Kind == EnergyBasicErrorKind.InvalidInput, "kind is invalid input");
        Check(error.Field == "t_min", "field is t_min, got " + error.Field);
        Check(error.Reason.Length > 0 && error.Position == 0, "reason and position are set");
        Check(Lib.HddMean(10.0, 20.0, 18.0) >= 0.0, "the process goes on after an error");
        Assert<ArgumentException>(() => Lib.TwoNodeStep(default, 1.0, new double[1], 0.0, 0.0, 0.0));
        Check(Lib.Version().Length > 0, "version text");
        Check(Lib.ErrorKind(0) == null, "error kind of 0");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }

        Check(false, "expected " + typeof(T).Name);
        return null!;
    }

    private static void Spans()
    {
        // An empty slice must reach the C library as a non-null pointer, so the library names the input error.
        var error = Assert<EnergyBasicException>(() => Lib.HddHourly(ReadOnlySpan<double>.Empty, 18.0));
        Check(error != null && error.Kind != EnergyBasicErrorKind.NullPointer, "an empty slice is not a null pointer");
    }

    private static void Threads()
    {
        double expected = Lib.BalancePoint(20.0, 500.0, 250.0);
        var results = new double[4];
        var threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
        {
            double last = 0;
            for (int k = 0; k < 2000; k++)
            {
                last = Lib.BalancePoint(20.0, 500.0, 250.0);
            }

            results[i] = last;
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(results.All(r => r == expected), "four threads agree");
    }

    private static void Loader()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!)
        {
            RedirectStandardOutput = true,
            UseShellExecute = false,
        };
        info.ArgumentList.Add(typeof(Program).Assembly.Location);
        info.ArgumentList.Add("--loader");
        info.Environment["RICEMATH_ENERGY_BASIC_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-dir", "missing-file.so");
        using var process = Process.Start(info)!;
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode == 3, "a missing library file is an error, exit code " + process.ExitCode);
        Check(output.Contains("RICEMATH_ENERGY_BASIC_LIB", StringComparison.Ordinal) && output.Contains("ricemath_energy_basic_capi", StringComparison.Ordinal),
            "the message names the variable and the file: " + output);
    }
}
