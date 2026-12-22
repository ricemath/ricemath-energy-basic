package com.ricemath.energybasic;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** An unchecked error with all fields of the caller-owned C error detail. */
public final class EnergyBasicException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** C error categories. */
    public enum Kind {
        /** Invalid input. */ INVALID_INPUT,
        /** No finite result. */ NO_VALUE,
        /** Null pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unrecognized error. */ UNKNOWN_ERROR;
        static Kind fromCode(int code) {
            return switch (code & 255) {
                case 1 -> INVALID_INPUT; case 2 -> NO_VALUE; case 3 -> NULL_POINTER;
                case 4 -> PANIC; default -> UNKNOWN_ERROR;
            };
        }
    }
    private final int code;
    private final int set;
    private final long expected;
    private final long found;
    private final long index;
    private final double expectedValue;
    private final double foundValue;
    private final String field;
    private final String reason;
    EnergyBasicException(MemorySegment detail) {
        super(Kind.fromCode(detail.get(ValueLayout.JAVA_INT, 0)) + ": " + detail.getString(48)
            + ": " + detail.getString(80));
        code = detail.get(ValueLayout.JAVA_INT, 0);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48); reason = detail.getString(80);
    }
    /** @return the error category */
    public Kind kind() { return Kind.fromCode(code); }
    /** @return the C argument position, or -1 if absent */
    public int position() { return (code >>> 8) - 1; }
    /** @return the C detail code, for diagnostics */
    public int code() { return code; }
    /** @return the presence bits: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue */
    public int set() { return set; }
    /** @return the expected count, when set bit 1 is present */
    public long expected() { return expected; }
    /** @return the found count, when set bit 2 is present */
    public long found() { return found; }
    /** @return the index, when set bit 4 is present */
    public long index() { return index; }
    /** @return the expected value, when set bit 8 is present */
    public double expectedValue() { return expectedValue; }
    /** @return the found value, when set bit 16 is present */
    public double foundValue() { return foundValue; }
    /** @return the original core field name */
    public String field() { return field; }
    /** @return the error reason */
    public String reason() { return reason; }
}
