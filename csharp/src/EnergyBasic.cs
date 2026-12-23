using System.Runtime.InteropServices;

namespace RiceMath.EnergyBasic;

/// <summary>Degree days, air leakage and building heat models. Every method is static and thread safe.</summary>
public static partial class EnergyBasic
{
    /// <summary>Returns the version text of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    /// <summary>Returns the error kind that a C error-detail code holds. Zero gives null.</summary>
    public static EnergyBasicErrorKind? ErrorKind(int code)
    {
        int kind = Native.ErrorKind(code);
        return kind == 0 ? null : kind is >= 1 and <= 5 ? (EnergyBasicErrorKind)kind : EnergyBasicErrorKind.UnknownError;
    }

    /// <summary>Returns the C name of the error kind of a C error-detail code, such as invalid_input.</summary>
    public static string ErrorKindName(int code) => Marshal.PtrToStringUTF8(Native.ErrorKindName(code)) ?? string.Empty;
}
