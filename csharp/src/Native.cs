using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.EnergyBasic;

[InlineArray(32)]
internal struct Field32
{
    private byte first;
}

[InlineArray(128)]
internal struct Reason128
{
    private byte first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Field32 Field;
    public Reason128 Reason;
}

internal static unsafe partial class Native
{
    static Native()
    {
        Loader.Install();
    }

    [LibraryImport(Loader.LibraryName, EntryPoint = "rm_energybasic_error_kind")]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Loader.LibraryName, EntryPoint = "rm_energybasic_error_kind_name")]
    internal static partial IntPtr ErrorKindName(int code);

    [LibraryImport(Loader.LibraryName, EntryPoint = "rm_energybasic_note_text")]
    internal static partial IntPtr NoteText(int note);

    [LibraryImport(Loader.LibraryName, EntryPoint = "rm_energybasic_version")]
    internal static partial IntPtr Version();
}
