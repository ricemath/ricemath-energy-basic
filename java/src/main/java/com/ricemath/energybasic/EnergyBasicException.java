package com.ricemath.energybasic;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** An unchecked error with all fields of the caller-owned C error detail. */
public final class EnergyBasicException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** C error categories. */
    public enum Kind {
        /** Success, when decoding a zero code. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No finite result. */ NO_VALUE,
        /** Null pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unrecognized error. */ UNKNOWN_ERROR,
        /** A standard deviation that is negative, infinite or NaN. */ INVALID_STD_DEV,
        /** A read of an output that the native call marked unavailable. */ OUTPUT_UNAVAILABLE;
        static Kind fromCode(int code) {
            return switch (code & 255) {
                case 0 -> OK; case 1 -> INVALID_INPUT; case 2 -> NO_VALUE; case 3 -> NULL_POINTER;
                case 4 -> PANIC; default -> UNKNOWN_ERROR;
            };
        }
    }
    /** Error category of a binding-side error, or null for a native one. */
    private final Kind binding;
    /** Snapshot of C detail code. */
    private final int code;
    /** Snapshot of C detail set. */
    private final int set;
    /** Snapshot of C detail expected. */
    private final long expected;
    /** Snapshot of C detail found. */
    private final long found;
    /** Snapshot of C detail index. */
    private final long index;
    /** Snapshot of C detail expectedValue. */
    private final double expectedValue;
    /** Snapshot of C detail foundValue. */
    private final double foundValue;
    /** Snapshot of C detail field. */
    private final String field;
    /** Snapshot of C detail reason. */
    private final String reason;
    EnergyBasicException(Kind kind, String field, String reason, int position) {
        super(kind + ": " + field + ": " + reason);
        binding = kind; code = (position + 1) << 8; set = 0; expected = 0; found = 0; index = 0;
        expectedValue = 0.0; foundValue = 0.0; this.field = field; this.reason = reason;
    }
    EnergyBasicException(MemorySegment detail) {
        super(Kind.fromCode(detail.get(ValueLayout.JAVA_INT, 0)) + ": " + detail.getString(48)
            + ": " + detail.getString(80));
        binding = null;
        code = detail.get(ValueLayout.JAVA_INT, 0);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48); reason = detail.getString(80);
    }
    /** Return the error category.
     * @return the error category
     */
    public Kind kind() { return binding != null ? binding : Kind.fromCode(code); }
    /** Return the C argument position, or -1 if absent.
     * @return the C argument position, or -1 if absent
     */
    public int position() { return (code >>> 8) - 1; }
    /** Return the C detail code, for diagnostics.
     * @return the C detail code, for diagnostics
     */
    public int code() { return code; }
    /** Return the presence bits: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue.
     * @return the presence bits: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue
     */
    public int set() { return set; }
    /** Return the expected count, when set bit 1 is present.
     * @return the expected count, when set bit 1 is present
     */
    public long expected() { return expected; }
    /** Return the found count, when set bit 2 is present.
     * @return the found count, when set bit 2 is present
     */
    public long found() { return found; }
    /** Return the index, when set bit 4 is present.
     * @return the index, when set bit 4 is present
     */
    public long index() { return index; }
    /** Return the expected value, when set bit 8 is present.
     * @return the expected value, when set bit 8 is present
     */
    public double expectedValue() { return expectedValue; }
    /** Return the found value, when set bit 16 is present.
     * @return the found value, when set bit 16 is present
     */
    public double foundValue() { return foundValue; }
    /** Return the original core field name.
     * @return the original core field name
     */
    public String field() { return field; }
    /** Return the error reason.
     * @return the error reason
     */
    public String reason() { return reason; }
}
