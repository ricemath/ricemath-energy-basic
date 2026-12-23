#ifndef RICEMATH_ENERGYBASIC_UNCERTAIN_H
#define RICEMATH_ENERGYBASIC_UNCERTAIN_H
#include <stddef.h>
#include <stdint.h>
/*
 * Optional uncertainty interface. The plain header ricemath_energybasic.h is
 * unchanged and does not include this file.
 *
 * Measured types are frozen and equal in every library that defines them.
 * Each type has its own guard, and the guard name is defined inside it, so
 * the headers of several libraries can be included in any order.
 * Inputs are rm_measured (double) and rm_measured_f32 (float), with value
 * then std_dev. Outputs add int32_t note last: rm_measured_out and
 * rm_measured_out_f32.
 *
 * Reading note: 0 means nothing to report. Otherwise
 *   note = kind + 256 * (input position + 1)
 * so kind = note & 255 and the zero-based input position is (note >> 8) - 1.
 * Kind alone (note < 256) is a seam with no named input.
 * Kind 1 is near_limit: the value is valid but an input is near a limit.
 * Kind 2 is unavailable: value and std_dev are NaN.
 * A call that sets a note returns status 0.
 * rm_energybasic_note_text(note) returns static text; do not free.
 * The kinds of a note are not error kinds; error numbers 1 to 5 of the plain
 * header are unchanged and this header adds no error number.
 */
#ifdef __cplusplus
extern "C" {
#endif
#define RM_ENERGYBASIC_NOTE_NONE 0
#define RM_ENERGYBASIC_NOTE_NEAR_LIMIT 1
#define RM_ENERGYBASIC_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_energybasic_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
