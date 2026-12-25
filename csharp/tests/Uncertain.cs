using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.EnergyBasic;
using Lib = RiceMath.EnergyBasic.EnergyBasic;

namespace EnergyBasic.Tests;

/// <summary>Tests of the Measured overloads: plain calls, the reference table, the README example and the errors.</summary>
internal static class Uncertain
{
    private static readonly string[] Splits = ["air", "surface", "mass"];

    internal static void Run(string table, string readme)
    {
        Plain();
        Reference(table);
        Example(readme);
        Errors();
    }

    private static long Bits(double x) => BitConverter.DoubleToInt64Bits(x);

    private static string Text(double x) => x.ToString("R", CultureInfo.InvariantCulture);

    // Plain calls with double and float arguments must compile with no cast and keep their types and bits.
    private static void Plain()
    {
        double a = 5.0, b = 15.0, c = 18.0;
        float fa = 5.0f, fb = 15.0f, fc = 18.0f;
        double plain = Lib.HddMean(a, b, c);
        float single = Lib.HddMean(fa, fb, fc);
        var measured = Lib.HddMean(new Measured(a, 0.5), new Measured(b, 0.5), Measured.Exact(c));
        Program.Check(Bits(plain) == Bits(measured.Value), "uncertain value has the plain bits");
        Program.Check(single == Lib.HddMean(fa, fb, fc), "float call is stable");
        Program.Check(Lib.HddMean(fa, fb, fc).GetType() == typeof(float), "float call returns float");
        Program.Check(Lib.HddMean(a, b, c).GetType() == typeof(double), "double call returns double");
        Program.Check(Lib.BalancePoint(21.0, 600.0, 200.0).GetType() == typeof(double), "balance point stays double");
        Program.Check(Lib.Iso13790GainSplit(100.0, 200.0, 0.5, 80.0, 100.0, 10.0, 3.45).Length == 3, "array result stays");
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => p.Length == 0 ? p : char.ToUpperInvariant(p[0]) + p[1..]));

    private static double[] Numbers(string text) =>
        text.Split(',').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    private static bool Near(double got, double want) => Math.Abs(got - want) <= 1e-12 + 1e-9 * Math.Abs(want);

    private static void Reference(string path)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(path).Where(l => l.Length > 0 && l[0] != '#'))
        {
            string[] f = line.Split('\t');
            string name = f[0];
            int output = 0;
            foreach (string part in Splits)
            {
                if (name == "iso13790_gain_split_" + part)
                {
                    name = "iso13790_gain_split";
                    output = Array.IndexOf(Splits, part);
                }
            }

            double[] v = Numbers(f[1]);
            double[] s = Numbers(f[2]);
            double[] g = Numbers(f[3]);
            double want = double.Parse(f[4], CultureInfo.InvariantCulture);
            var method = typeof(Lib).GetMethods().Single(m => m.Name == Pascal(name) && m.GetParameters().Length == v.Length && m.GetParameters()[0].ParameterType == typeof(Measured));
            object?[] args = v.Select((x, i) => (object?)new Measured(x, s[i])).ToArray();
            MeasuredResult result;
            try
            {
                object? got = method.Invoke(null, args);
                result = got is MeasuredResult[] many ? many[output] : (MeasuredResult)got!;
            }
            catch (TargetInvocationException error)
            {
                Program.Check(false, f[0] + " " + f[1] + ": " + error.InnerException?.Message);
                continue;
            }

            rows++;
            Program.Check(result.IsAvailable && Near(result.StdDev, want), f[0] + " " + f[1] + ": std_dev " + (result.IsAvailable ? Text(result.StdDev) : "unavailable") + " want " + Text(want));
            for (int i = 0; i < g.Length && result.IsAvailable; i++)
            {
                Program.Check(Near(result.Gradient[i], g[i]), f[0] + " " + f[1] + ": gradient " + i + " " + Text(result.Gradient[i]) + " want " + Text(g[i]));
            }
        }

        Program.Check(rows >= 90, "reference rows replayed: " + rows);
        Console.WriteLine("uncertain replay: " + rows + " rows");
    }

    /// <summary>The lines of the README example, built from the calls. The README holds the same text.</summary>
    internal static string[] ExampleLines()
    {
        double plain = Lib.HddMean(5.0, 15.0, 18.0);
        var measured = Lib.HddMean(new Measured(5.0, 0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.5));
        var corner = Lib.HddMean(new Measured(5.0, 0.5), new Measured(9.0, 0.5), new Measured(7.0, 0.5));
        string error;
        try
        {
            _ = Lib.HddMean(new Measured(5.0, -0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.5));
            error = "no error";
        }
        catch (EnergyBasicException e)
        {
            error = "error: " + e.Kind + " (" + e.Field + ")";
        }

        return
        [
            "plain: " + Text(plain),
            "uncertain: " + measured,
            "near a corner: " + corner,
            error,
        ];
    }

    private static void Example(string readme)
    {
        string page = File.ReadAllText(readme);
        var m = Regex.Match(page, @"<!-- output of the example -->\r?\n```text\r?\n(.*?)\r?\n```", RegexOptions.Singleline);
        Program.Check(m.Success, "README has the marked output of the uncertain example");
        if (m.Success)
        {
            string got = string.Join("\n", ExampleLines());
            Program.Check(m.Groups[1].Value.Replace("\r", string.Empty) == got, "README output differs from the example output:\n" + got);
        }
    }

    private static void Errors()
    {
        foreach (double sd in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                _ = Lib.HddMean(new Measured(5.0, sd), Measured.Exact(15.0), Measured.Exact(18.0));
                Program.Check(false, "std_dev " + sd + " must throw");
            }
            catch (EnergyBasicException e)
            {
                Program.Check(e.Kind == EnergyBasicErrorKind.InvalidStdDev && e.Field == "std_dev", "kind and field for std_dev " + sd);
            }
        }

        var exact = Lib.HddMean(Measured.Exact(5.0), Measured.Exact(15.0), Measured.Exact(18.0));
        Program.Check(exact.StdDev == 0.0 && exact.Warnings.Count == 0, "exact inputs give std_dev 0");
        var span = Lib.HddMeanPropagate([5.0, 15.0, 18.0], [0.5, 0.5, 0.5], [1, 0, 0, 0, 1, 0, 0, 0, 1])[0];
        var none = Lib.HddMean(new Measured(5.0, 0.5), new Measured(15.0, 0.5), new Measured(18.0, 0.5));
        Program.Check(Bits(span.StdDev) == Bits(none.StdDev), "identity matrix equals none");
        Program.Check(span.Gradient.Count == 3, "gradient has one entry for each input");
        try
        {
            _ = Lib.HddMeanPropagate([5.0, 15.0, 18.0], [0.5, 0.5, 0.5], [1, 2, 0, 0, 1, 0, 0, 0, 1]);
            Program.Check(false, "a bad correlation matrix must throw");
        }
        catch (EnergyBasicException e)
        {
            Program.Check(e.Kind is EnergyBasicErrorKind.InvalidCorrelation or EnergyBasicErrorKind.InvalidInput, "correlation error kind " + e.Kind);
        }

        var unavailable = new MeasuredResult(double.NaN, double.NaN, [], [], "jump");
        Program.Check(!unavailable.IsAvailable, "IsAvailable is false");
        try
        {
            _ = unavailable.Value;
            Program.Check(false, "reading an unavailable value must throw");
        }
        catch (EnergyBasicException e)
        {
            Program.Check(e.Kind == EnergyBasicErrorKind.Unavailable && e.Message.Contains("jump", StringComparison.Ordinal), "unavailable reason in the exception");
        }
    }
}
