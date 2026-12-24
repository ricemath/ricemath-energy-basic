package com.ricemath.energybasic;

/** A measured input: a value with its standard deviation.
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation. */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0.0) {
            throw new EnergyBasicException(EnergyBasicException.Kind.INVALID_STD_DEV, "std_dev",
                "std_dev must be finite and not negative", -1);
        }
    }
    /** Return an exact input, with a zero standard deviation.
     * @param x the exact value
     * @return the input with standard deviation zero */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
