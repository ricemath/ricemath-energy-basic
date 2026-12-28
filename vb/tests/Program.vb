Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.EnergyBasic
Imports Energy = RiceMath.EnergyBasic.EnergyBasic

' Calls the assembly from Visual Basic: one function of each form, compared with the data that the C# tests replay.
Module Program
    Private failures As Integer

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    ' A row of the replay table: R, type, function, source, argument bits, status, result bits, field.
    Private Function FindRow(lines As String(), type As String, name As String, wantError As Boolean) As String()
        For Each line As String In lines
            If Not line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim f As String() = line.Split(ControlChars.Tab)
            If f.Length = 8 AndAlso f(1) = type AndAlso f(2) = name AndAlso (f(5) <> "0") = wantError Then
                Return f
            End If
        Next
        Throw New InvalidOperationException("no row for " & type & " " & name)
    End Function

    Private Function FromBits(text As String) As Double
        Return BitConverter.Int64BitsToDouble(CLng(ULong.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture)))
    End Function

    Private Function Args(row As String()) As Double()
        Return row(4).Split(","c).Select(Function(x) FromBits(x)).ToArray()
    End Function

    Private Function Want(row As String()) As Double()
        Return row(6).Split(","c).Select(Function(x) FromBits(x)).ToArray()
    End Function

    Private Sub Same(got As Double, expected As Double, message As String)
        Check(BitConverter.DoubleToInt64Bits(got) = BitConverter.DoubleToInt64Bits(expected), message & ": got " & got.ToString("R", CultureInfo.InvariantCulture) & " want " & expected.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Private Sub Forms(lines As String())
        ' Numbers only.
        Dim r As String() = FindRow(lines, "f64", "balance_point", False)
        Dim a As Double() = Args(r)
        Same(Energy.BalancePoint(a(0), a(1), a(2)), Want(r)(0), "numbers only")

        ' Single.
        r = FindRow(lines, "f32", "balance_point", False)
        a = Args(r)
        Dim narrow As Single = Energy.BalancePoint(CSng(a(0)), CSng(a(1)), CSng(a(2)))
        Same(CDbl(narrow), Want(r)(0), "single")

        ' Array.
        r = FindRow(lines, "f64", "degree_days_hitchin_months", False)
        a = Args(r)
        Check(a.Length = 6 AndAlso a(3) = 1.0, "months shape")
        Dim months As Double() = {a(4), a(5)}
        Dim kind As DegreeDayKind = CType(CInt(a(2)), DegreeDayKind)
        Same(Energy.DegreeDaysHitchinMonths(months, a(0), a(1), kind), Want(r)(0), "array")

        ' Structure (a record).
        r = FindRow(lines, "f64", "two_node_steady", False)
        a = Args(r)
        Dim net As New TwoNode(a(0), a(1), a(2), a(3), a(4))
        Dim steady As Double() = Energy.TwoNodeSteady(net, a(5), a(6), a(7))
        Dim expected As Double() = Want(r)
        Check(steady.Length = expected.Length, "structure: length")
        For i As Integer = 0 To Math.Min(steady.Length, expected.Length) - 1
            Same(steady(i), expected(i), "structure " & i.ToString(CultureInfo.InvariantCulture))
        Next

        ' Rejected input: the exception has the kind and the field.
        r = FindRow(lines, "f64", "hdd_mean", True)
        a = Args(r)
        Dim caught As Boolean = False
        Try
            Energy.HddMean(a(0), a(1), a(2))
        Catch e As EnergyBasicException
            caught = True
            Check(e.Kind = EnergyBasicErrorKind.InvalidInput, "error kind " & e.Kind.ToString())
            Check(e.Field = r(7), "error field " & e.Field)
            Check(e.Position = 0, "error position " & e.Position.ToString(CultureInfo.InvariantCulture))
        End Try
        Check(caught, "a rejected input throws")
    End Sub

    Private Function Near(got As Double, expected As Double) As Boolean
        Return Math.Abs(got - expected) <= 0.000000000001 + 0.000000001 * Math.Abs(expected)
    End Function

    Private Function Numbers(text As String) As Double()
        Return text.Split(","c).Select(Function(x) Double.Parse(x, CultureInfo.InvariantCulture)).ToArray()
    End Function

    ' A measured number: the value has the bits of the plain call, the standard deviation is the reference.
    Private Sub Measure(path As String)
        For Each line As String In File.ReadAllLines(path)
            Dim f As String() = line.Split(ControlChars.Tab)
            If f.Length < 5 OrElse f(0) <> "balance_point" Then
                Continue For
            End If
            Dim v As Double() = Numbers(f(1))
            Dim s As Double() = Numbers(f(2))
            Dim g As Double() = Numbers(f(3))
            Dim result As MeasuredResult = Energy.BalancePoint(New Measured(v(0), s(0)), New Measured(v(1), s(1)), New Measured(v(2), s(2)))
            Check(result.IsAvailable, "measured result is available")
            Same(result.Value, Energy.BalancePoint(v(0), v(1), v(2)), "measured value has the plain bits")
            Check(Near(result.StdDev, Double.Parse(f(4), CultureInfo.InvariantCulture)), "measured std_dev " & result.StdDev.ToString("R", CultureInfo.InvariantCulture))
            For i As Integer = 0 To g.Length - 1
                Check(Near(result.Gradient(i), g(i)), "measured gradient " & i.ToString(CultureInfo.InvariantCulture))
            Next
            Try
                Energy.BalancePoint(New Measured(v(0), -1.0), New Measured(v(1), s(1)), New Measured(v(2), s(2)))
                Check(False, "a negative standard deviation throws")
            Catch e As EnergyBasicException
                Check(e.Kind = EnergyBasicErrorKind.InvalidStdDev AndAlso e.Field = "std_dev", "std_dev error " & e.Message)
            End Try
            Return
        Next
        Check(False, "no balance_point row in the uncertain table")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames(page As String)
        Dim names As New HashSet(Of String)(GetType(Energy).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim text As String = File.ReadAllText(page)
        Dim found As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)\s*$", RegexOptions.Multiline)
            found += 1
            Check(names.Contains(m.Groups(1).Value), "page function " & m.Groups(1).Value & " is not in the assembly")
        Next
        For Each m As Match In Regex.Matches(text, "EnergyBasic\.([A-Z]\w+)\(")
            found += 1
            Check(names.Contains(m.Groups(1).Value), "page call " & m.Groups(1).Value & " is not in the assembly")
        Next
        Check(found > 20, "page names found: " & found.ToString(CultureInfo.InvariantCulture))
    End Sub

    Function Main(argv As String()) As Integer
        If argv.Length <> 3 Then
            Console.Error.WriteLine("usage: Tests <reference.tsv> <uncertain_reference.tsv> <page>")
            Return 2
        End If
        Try
            Forms(File.ReadAllLines(argv(0)))
            Measure(argv(1))
            PageNames(argv(2))
        Catch e As Exception
            Check(False, "unexpected exception: " & e.ToString())
        End Try
        Console.WriteLine(If(failures = 0, "vb tests: all passed", "vb tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failed"))
        Return If(failures = 0, 0, 1)
    End Function
End Module
