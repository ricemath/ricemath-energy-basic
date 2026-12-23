namespace EnergyBasic.Tests;

internal static partial class Dispatch
{
    private static double D(object x) => (double)x;

    private static float F(object x) => (float)(double)x;

    private static int I(object x) => (int)(double)x;

    private static double[] Da(object x) => (double[])((double[])x).Clone();

    private static float[] Fa(object x) => ((double[])x).Select(v => (float)v).ToArray();

    private static void Flatten(object? value, List<double> o)
    {
        switch (value)
        {
            case null:
                return;
            case double d:
                o.Add(d);
                return;
            case float f:
                o.Add(f);
                return;
            case double[] da:
                o.AddRange(da);
                return;
            case float[] fa:
                o.AddRange(fa.Select(x => (double)x));
                return;
            default:
                foreach (var property in value.GetType().GetProperties().Where(p => p.GetIndexParameters().Length == 0))
                {
                    Flatten(property.GetValue(value), o);
                }

                return;
        }
    }
}
