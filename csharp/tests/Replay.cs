using System.Globalization;
using RiceMath.EnergyBasic;

namespace EnergyBasic.Tests;

/// <summary>Replays the native reference stream (bit patterns) through the public C# methods.</summary>
internal static class Replay
{
    private static List<object> Shaped(double[] v, int lead, int[] widths, params int[] order)
    {
        var args = new List<object>();
        for (int i = 0; i < lead; i++)
        {
            args.Add(v[i]);
        }

        int at = lead;
        foreach (int width in widths)
        {
            int size = (int)v[at++] * width;
            args.Add(v[at..(at + size)]);
            at += size;
        }

        Program.Check(at == v.Length, "stream shape");
        return order.Select(i => args[i - 1]).ToList();
    }

    private static List<object> Decode(string name, double[] v)
    {
        List<object> args = name switch
        {
            "degree_days_hitchin_months" => Shaped(v, 3, new[] { 2 }, 4, 1, 2, 3),
            "ach_from_decay_series" => Shaped(v, 1, new[] { 1, 1 }, 2, 3, 1),
            "degree_day_regression" => Shaped(v, 2, new[] { 1, 1 }, 3, 4, 1, 2),
            "variable_base_fit" => Shaped(v, 4, new[] { 1, 1 }, 5, 6, 1, 2, 3, 4),
            "neutral_level" => Shaped(v, 4, new[] { 3 }, 5, 1, 2, 3, 4),
            "stack_flows" => Shaped(v, 4, new[] { 3, 1 }, 5, 1, 2, 3, 4, 6),
            "rc1_simulate" or "rc1_heat_for_setpoints" => Shaped(v, 4, new[] { 1, 1, 1 }, 1, 2, 3, 4, 5, 6, 7),
            "two_node_simulate" => Shaped(v, 8, new[] { 1, 1, 1, 2 }, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12),
            "temperature_bins" => Shaped(v, 2, new[] { 1, 1 }, 3, 1, 2, 4),
            "degree_days_from_bins" => Shaped(v, 2, new[] { 1, 1 }, 3, 4, 1, 2),
            "bin_energy" => Shaped(v, 3, new[] { 1, 1 }, 4, 5, 1, 2, 3),
            _ => v.Select(x => (object)x).ToList(),
        };
        if (name.StartsWith("two_node_", StringComparison.Ordinal))
        {
            args.RemoveRange(0, 5);
            args.Insert(0, v[..5]);
            if (name is "two_node_step" or "two_node_simulate")
            {
                args.RemoveAt(2);
                args.RemoveAt(2);
                args.Insert(2, v[6..8]);
            }
        }
        else if (name == "power_law_fit")
        {
            int dp = (int)v[0];
            int q = (int)v[1];
            Program.Check(v.Length == 2 + dp + q, "fit shape");
            args = new List<object> { v[2..(2 + dp)], v[(2 + dp)..] };
        }
        else if (name is "hdd_hourly" or "cdd_hourly")
        {
            args = new List<object> { v[1..], v[0] };
        }
        else if (name == "degree_day_sum")
        {
            args = new List<object> { v[3..], v[0], v[1], v[2] };
        }
        else if (name.StartsWith("iso13790_5r1c_", StringComparison.Ordinal))
        {
            args = new List<object> { v[..6], v[6], v[7], v[8..13] };
            if (name.EndsWith("demand_cn", StringComparison.Ordinal))
            {
                args.Add(v[13]);
            }
        }
        else if (name.StartsWith("rc_network_", StringComparison.Ordinal))
        {
            int n = (int)v[0];
            int at = 1;
            args = new List<object>();
            foreach (int width in new[] { n, n, n * n })
            {
                args.Add(v[at..(at + width)]);
                at += width;
            }

            if (name.Contains("step", StringComparison.Ordinal))
            {
                args.Add(v[at++]);
                args.Add(v[at..(at + n)]);
                at += n;
            }

            if (!name.EndsWith("time_constants", StringComparison.Ordinal))
            {
                args.Add(v[at++]);
                args.Add(v[at..(at + n)]);
                at += n;
            }

            Program.Check(at == v.Length, "network shape");
        }

        return args;
    }

    private static string Bits(List<double> values) =>
        string.Join(",", values.Select(x => BitConverter.DoubleToInt64Bits(x).ToString("x16", CultureInfo.InvariantCulture)));

    internal static string? One(string line)
    {
        string[] row = line.Split('\t');
        Program.Check(row.Length == 8 && row[0] == "R", "row format");
        double[] values = row[4].Length == 0
            ? Array.Empty<double>()
            : row[4].Split(',').Select(x => BitConverter.Int64BitsToDouble((long)ulong.Parse(x, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();
        var args = Decode(row[2], values).ToArray();
        string code = "0";
        string result = "-";
        string field = "-";
        var flat = new List<double>();
        try
        {
            Dispatch.Call(row[1] + ":" + row[2], args, flat);
            result = Bits(flat);
        }
        catch (EnergyBasicException error)
        {
            int status = (int)error.Kind + (error.Position >= 0 ? 256 * (error.Position + 1) : 0);
            code = status.ToString(CultureInfo.InvariantCulture);
            field = error.Field.Length == 0 ? "-" : error.Field;
        }

        if (code != row[5] || result != row[6] || field != row[7])
        {
            return row[1] + " " + row[2] + " " + row[3] + ": expected " + string.Join("/", row[5], row[6], row[7])
                + "; got " + string.Join("/", code, result, field);
        }

        return null;
    }

    internal static void Run(string path)
    {
        string[] lines = File.ReadAllLines(path);
        int rows = 0;
        int bad = 0;
        var functions = new HashSet<string>();
        foreach (string line in lines.Where(l => l.StartsWith("R\t", StringComparison.Ordinal)))
        {
            string? difference = One(line);
            if (difference != null && bad++ < 10)
            {
                Program.Check(false, difference);
            }

            string[] f = line.Split('\t');
            functions.Add(f[1] + ":" + f[2]);
            rows++;
        }

        Program.Check(bad == 0, bad + " rows differ");
        Program.Check(lines[^1] == "END " + rows, "END row count");
        Program.Check(rows > 1000 && functions.Count == 136, "replay count " + rows + "/" + functions.Count);
        foreach (int at in new[] { 5, 6, 7 })
        {
            string[] row = lines.First(x => x.StartsWith("R\tf64\t", StringComparison.Ordinal) && (x.Split('\t')[5] == "0") == (at == 6)).Split('\t');
            row[at] = at == 5 ? (int.Parse(row[at], CultureInfo.InvariantCulture) + 256).ToString(CultureInfo.InvariantCulture) : row[at] + "0";
            Program.Check(One(string.Join("\t", row)) != null, "replay must reject altered column " + at);
        }

        Console.WriteLine("replay: " + rows + " rows, " + functions.Count + " functions, equal bits");
    }
}
