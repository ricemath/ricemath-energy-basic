using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.EnergyBasic;

/// <summary>The kind of an error of the C library.</summary>
public enum EnergyBasicErrorKind
{
    InvalidInput = 1,
    NoValue = 2,
    NullPointer = 3,
    Panic = 4,
    UnknownError = 5,

    /// <summary>A standard deviation is negative, infinite or NaN. The field is std_dev.</summary>
    InvalidStdDev = 6,

    /// <summary>A correlation matrix is not usable. The field is corr.</summary>
    InvalidCorrelation = 7,

    /// <summary>The output of an uncertain call is unavailable: it was read with no value.</summary>
    Unavailable = 8,
}

/// <summary>Selects heating or cooling degree days.</summary>
public enum DegreeDayKind
{
    Heating = 0,
    Cooling = 1,
}

/// <summary>Selects how a day is turned into degree days.</summary>
public enum DegreeDayMethod
{
    Mean = 0,
    MetOffice = 1,
    SingleSine = 2,
}

/// <summary>The one exception of the library. It holds the error kind and the fields of the C error detail.</summary>
public sealed class EnergyBasicException : Exception
{
    internal EnergyBasicException(EnergyBasicErrorKind kind, int position, in NativeDetail detail)
        : base(Describe(kind, position, detail))
    {
        Kind = kind;
        Position = position;
        Set = detail.Set;
        Expected = detail.Expected;
        Found = detail.Found;
        Index = detail.Index;
        ExpectedValue = detail.ExpectedValue;
        FoundValue = detail.FoundValue;
        Field = Text(detail.Field);
        Reason = Text(detail.Reason);
    }

    internal EnergyBasicException(EnergyBasicErrorKind kind, int position, string field, string reason)
        : base(kind + (position >= 0 ? " at argument " + position : string.Empty) + (field.Length > 0 ? " (" + field + ")" : string.Empty) + ": " + reason)
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public EnergyBasicErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the C argument, or -1 when none applies.</summary>
    public int Position { get; }

    /// <summary>Gets the presence bits: Expected 1, Found 2, Index 4, ExpectedValue 8, FoundValue 16.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the bad value.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found value.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the core name of the input, such as t_max.</summary>
    public string Field { get; }

    /// <summary>Gets the explanation.</summary>
    public string Reason { get; }

    internal static EnergyBasicException FromStatus(int status, in NativeDetail detail)
    {
        int kind = status & 0xff;
        int position = (status >> 8) - 1;
        var known = kind is >= 1 and <= 5 ? (EnergyBasicErrorKind)kind : EnergyBasicErrorKind.UnknownError;
        return new EnergyBasicException(known, position, detail);
    }

    private static string Text<T>(in T bytes)
        where T : struct
    {
        ReadOnlySpan<byte> span = MemoryMarshal.AsBytes(MemoryMarshal.CreateReadOnlySpan(ref Unsafe.AsRef(in bytes), 1));
        int end = span.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? span : span[..end]);
    }

    private static string Describe(EnergyBasicErrorKind kind, int position, in NativeDetail detail)
    {
        string field = Text(detail.Field);
        string reason = Text(detail.Reason);
        string where = position >= 0 ? " at argument " + position : string.Empty;
        string name = field.Length > 0 ? " (" + field + ")" : string.Empty;
        return kind + where + name + (reason.Length > 0 ? ": " + reason : string.Empty);
    }
}
