/* Helpers of the generated wrappers. */
#ifndef ENERGYBASIC_R_COMMON_H
#define ENERGYBASIC_R_COMMON_H
#define R_NO_REMAP
#include <math.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_energybasic.h"

static inline SEXP numbers(SEXP value, const char *name)
{
    if (!(Rf_isReal(value) || Rf_isInteger(value) || Rf_isLogical(value)) || Rf_isFactor(value))
        Rf_error("%s must be numeric", name);
    return Rf_coerceVector(value, REALSXP);
}

static inline double scalar(SEXP value, const char *name)
{
    SEXP real = numbers(value, name);
    if (XLENGTH(real) != 1)
        Rf_error("%s must be one number", name);
    return REAL(real)[0];
}

static inline double whole(SEXP value, const char *name, double low, double high)
{
    double x = scalar(value, name);
    if (!(x >= low && x <= high) || x != trunc(x))
        Rf_error("%s must be a whole number in range", name);
    return x;
}

/* One element more than needed, so that the pointer is never null. */
static inline double *copy_double(SEXP value)
{
    size_t n = (size_t)XLENGTH(value);
    double *to = (double *)R_alloc(n + 1, sizeof(double));
    for (size_t i = 0; i < n; i++)
        to[i] = REAL(value)[i];
    return to;
}

static inline float *copy_float(SEXP value)
{
    size_t n = (size_t)XLENGTH(value);
    float *to = (float *)R_alloc(n + 1, sizeof(float));
    for (size_t i = 0; i < n; i++)
        to[i] = (float)REAL(value)[i];
    return to;
}

static inline SEXP failure(int32_t status, const rm_energybasic_error_detail *detail)
{
    static const char *names[] = {"status", "kind", "field", "reason", "index",
                                  "expected", "found", "expected_value", "found_value", ""};
    SEXP out = PROTECT(Rf_mkNamed(VECSXP, names));
    uint32_t set = detail->set;
    SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(status));
    SET_VECTOR_ELT(out, 1, Rf_mkString(rm_energybasic_error_kind_name(status)));
    SET_VECTOR_ELT(out, 2, Rf_mkString(detail->field));
    SET_VECTOR_ELT(out, 3, Rf_mkString(detail->reason));
    SET_VECTOR_ELT(out, 4, Rf_ScalarReal(set & RM_ENERGYBASIC_DETAIL_INDEX ? (double)detail->index : NA_REAL));
    SET_VECTOR_ELT(out, 5, Rf_ScalarReal(set & RM_ENERGYBASIC_DETAIL_EXPECTED ? (double)detail->expected : NA_REAL));
    SET_VECTOR_ELT(out, 6, Rf_ScalarReal(set & RM_ENERGYBASIC_DETAIL_FOUND ? (double)detail->found : NA_REAL));
    SET_VECTOR_ELT(out, 7, Rf_ScalarReal(set & RM_ENERGYBASIC_DETAIL_EXPECTED_VALUE ? detail->expected_value : NA_REAL));
    SET_VECTOR_ELT(out, 8, Rf_ScalarReal(set & RM_ENERGYBASIC_DETAIL_FOUND_VALUE ? detail->found_value : NA_REAL));
    UNPROTECT(1);
    return out;
}

static inline SEXP R_version(void)
{
    return Rf_mkString(rm_energybasic_version());
}
#endif
