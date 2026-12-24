package com.ricemath.energybasic;

import java.util.ArrayList;
import java.util.List;

/** One output with its standard deviation, gradient and native notes.
 * An unavailable output has NaN numbers; reading it throws.
 * @param output the output name
 * @param rawValue the native value
 * @param rawStdDev the native standard deviation
 * @param note the native note: 0 none, 1 near_limit, 2 unavailable
 * @param rawGradient the partial derivatives by input, or null
 * @param inputNames the input names, in call order
 * @param reason the native reason for an unavailable output, or null */
public record MeasuredResult(String output, double rawValue, double rawStdDev, int note,
        double[] rawGradient, List<String> inputNames, String reason) {
    private static final System.Logger LOG = System.getLogger("com.ricemath.energybasic");
    /** One warning that names the affected input.
     * @param kind the warning kind
     * @param input the zero-based input position, or -1
     * @param inputName the input name, or null */
    public record Warning(String kind, int input, String inputName) {}
    /** Copy the inputs and write one log line when the note is a warning. */
    public MeasuredResult {
        rawGradient = rawGradient == null ? null : rawGradient.clone();
        inputNames = List.copyOf(inputNames);
        if ((note & 255) == 1) LOG.log(System.Logger.Level.WARNING, summary(output, note, inputNames));
    }
    private static String summary(String output, int note, List<String> names) {
        int position = (note >>> 8) - 1;
        String name = position >= 0 && position < names.size() ? names.get(position) : "unknown input";
        return output + ": near_limit at input " + name;
    }
    /** Tell whether the output has a value.
     * @return false when the native note is unavailable */
    public boolean isAvailable() { return (note & 255) != 2; }
    private void require() {
        if (!isAvailable()) {
            throw new EnergyBasicException(EnergyBasicException.Kind.OUTPUT_UNAVAILABLE, output,
                reason == null ? "unavailable" : reason, (note >>> 8) - 1);
        }
    }
    /** Return the value.
     * @return the value
     * @throws EnergyBasicException when the output is unavailable */
    public double value() { require(); return rawValue; }
    /** Return the standard deviation.
     * @return the standard deviation
     * @throws EnergyBasicException when the output is unavailable */
    public double stdDev() { require(); return rawStdDev; }
    /** Return a copy of the gradient, by input.
     * @return the partial derivatives, or null when none was asked for
     * @throws EnergyBasicException when the output is unavailable */
    public double[] gradient() { require(); return rawGradient == null ? null : rawGradient.clone(); }
    /** Return the warnings of this output.
     * @return an empty list, or one near_limit warning that names the input */
    public List<Warning> warnings() {
        var list = new ArrayList<Warning>();
        if ((note & 255) == 1) {
            int position = (note >>> 8) - 1;
            String name = position >= 0 && position < inputNames.size() ? inputNames.get(position) : null;
            list.add(new Warning("near_limit", position, name));
        }
        return List.copyOf(list);
    }
    @Override public String toString() {
        if (!isAvailable()) return output + ": unavailable" + (reason == null ? "" : " (" + reason + ")");
        String text = output + "=" + rawValue + " +/- " + rawStdDev;
        return (note & 255) == 1 ? text + " [" + summary(output, note, inputNames) + "]" : text;
    }
}
