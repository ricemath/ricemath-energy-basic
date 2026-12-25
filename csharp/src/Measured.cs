using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.EnergyBasic;

/// <summary>One measured number: a value and its standard deviation, in the unit of the value. For a temperature the standard deviation is a difference.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Returns an exact input: the standard deviation is 0.</summary>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Returns this number when the standard deviation is zero or positive and finite, else throws the exception of the library with the field std_dev.</summary>
    public Measured Check()
    {
        if (double.IsNaN(StdDev) || double.IsInfinity(StdDev) || StdDev < 0.0)
        {
            throw new EnergyBasicException(EnergyBasicErrorKind.InvalidStdDev, -1, "std_dev", "std_dev must be finite and not negative");
        }

        return this;
    }
}

/// <summary>The result of an uncertain call: value, standard deviation, the gradient and the warnings. An output that is unavailable has a reason, and to read its value throws.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;

    /// <summary>Makes a result. A reason makes the output unavailable.</summary>
    public MeasuredResult(double value, double stdDev, IReadOnlyList<double> gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        UnavailableReason = reason;
    }

    /// <summary>Gets the value. It has the same bits as the plain result. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>Gets the standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>Gets the partial derivatives of this output for each input, in the order of the plain call.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, such as near_limit with the name of the input. An empty list means none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason when the output is unavailable, else null.</summary>
    public string? UnavailableReason { get; }

    /// <summary>Gets whether the output has a value.</summary>
    public bool IsAvailable => UnavailableReason == null;

    /// <summary>Returns the value, the plus-minus sign as +/- and the standard deviation, then the warnings.</summary>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "unavailable: " + UnavailableReason;
        }

        string text = Format(value) + " +/- " + Format(stdDev);
        return Warnings.Count == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }

    private static string Format(double x) => x.ToString("R", CultureInfo.InvariantCulture);

    private EnergyBasicException Unavailable() =>
        new(EnergyBasicErrorKind.Unavailable, -1, string.Empty, UnavailableReason ?? "unavailable");
}

internal static unsafe class Propagation
{
    internal static MeasuredResult[] Run(
        string[] names,
        int outputs,
        ReadOnlySpan<double> value,
        ReadOnlySpan<double> stdDev,
        ReadOnlySpan<double> correlation,
        delegate*<double*, double*, double*, double*, double*, int*, double*, NativeDetail*, int> call)
    {
        int n = names.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException("value and stdDev need " + n + " numbers each");
        }

        if (correlation.Length != 0 && correlation.Length != n * n)
        {
            throw new ArgumentException("correlation needs " + n * n + " numbers, or none");
        }

        for (int i = 0; i < n; i++)
        {
            if (double.IsNaN(stdDev[i]) || double.IsInfinity(stdDev[i]) || stdDev[i] < 0.0)
            {
                throw new EnergyBasicException(EnergyBasicErrorKind.InvalidStdDev, i, "std_dev", "std_dev of " + names[i] + " must be finite and not negative");
            }
        }

        var o = new double[outputs];
        var os = new double[outputs];
        var notes = new int[outputs];
        var grad = new double[outputs * n];
        NativeDetail detail = default;
        int status;
        fixed (double* v = value)
        fixed (double* s = stdDev)
        fixed (double* c = correlation)
        fixed (double* po = o)
        fixed (double* pos = os)
        fixed (int* pn = notes)
        fixed (double* pg = grad)
        {
            status = call(v, s, correlation.Length == 0 ? null : c, po, pos, pn, pg, &detail);
        }

        if (status != 0)
        {
            var error = EnergyBasicException.FromStatus(status, in detail);
            if (error.Kind == EnergyBasicErrorKind.InvalidInput && error.Field == "std_dev")
            {
                throw new EnergyBasicException(EnergyBasicErrorKind.InvalidStdDev, error.Position, error.Field, error.Reason);
            }

            if (error.Kind == EnergyBasicErrorKind.InvalidInput && error.Field == "corr")
            {
                throw new EnergyBasicException(EnergyBasicErrorKind.InvalidCorrelation, error.Position, error.Field, error.Reason);
            }

            throw error;
        }

        var result = new MeasuredResult[outputs];
        for (int k = 0; k < outputs; k++)
        {
            result[k] = One(names, o[k], os[k], notes[k], grad[(k * n)..((k + 1) * n)]);
        }

        return result;
    }

    private static MeasuredResult One(string[] names, double value, double stdDev, int note, double[] gradient)
    {
        int kind = note & 255;
        int at = (note >> 8) - 1;
        string target = at >= 0 && at < names.Length ? ": " + names[at] : string.Empty;
        return kind switch
        {
            0 => new MeasuredResult(value, stdDev, gradient, [], null),
            1 => new MeasuredResult(value, stdDev, gradient, ["near_limit" + target], null),
            _ => new MeasuredResult(value, stdDev, gradient, [], Marshal.PtrToStringUTF8(Native.NoteText(note)) ?? "unavailable"),
        };
    }
}
