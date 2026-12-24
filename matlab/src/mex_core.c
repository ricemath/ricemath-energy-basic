/* One translation unit for the generated C bindings. */
#include "mex.h"
#include "ricemath_energybasic.h"
#include "ricemath_energybasic_uncertain.h"
#include <stdio.h>
#include <string.h>

typedef int32_t (*Invoke)(const mxArray **, size_t, void *, rm_energybasic_error_detail *);
typedef struct { const char *name; int count; Invoke wide; Invoke narrow; const char *forms; size_t output; size_t (*output_size)(const mxArray **); } Binding;

typedef int32_t (*UCall)(const double *, const double *, const double *, double *, double *,
                         int32_t *, double *, rm_energybasic_error_detail *);
typedef struct { const char *name; size_t inputs; size_t outputs; UCall call; const char *names[8]; } UBinding;
#define MAX_OUTPUTS 8

static int32_t bad_shape(rm_energybasic_error_detail *d, const char *field)
{
    (void)snprintf(d->field, sizeof(d->field), "%s", field);
    (void)snprintf(d->reason, sizeof(d->reason), "length must match the node count");
    return RM_ENERGYBASIC_INVALID_INPUT;
}
#include "ricemath_energybasic_mex_table.h"
#include "ricemath_energybasic_mex_uncertain.h"

static void fail(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:energybasic:invalid_input", "%s", reason);
}

static int valid_count(double value) {
    return value >= 0 && value < (double)SIZE_MAX && value == (double)(size_t)value;
}
static int valid_form(const mxArray *arg, char form)
{
    const size_t n = mxGetNumberOfElements(arg);
    const int vector = mxGetNumberOfDimensions(arg) == 2 &&
        (mxGetM(arg) == 1 || mxGetN(arg) == 1 || n == 0);
    if (form == 'v') { return vector; }
    if (form == 'l') { return vector && n % 3 == 0; }
    if (form == 'p') { return vector && n % 2 == 0; }
    if (form == 'b') { return vector && n == 6; }
    if (form == 'u') { return vector && n == 5; }
    if (form == 'm') { return mxGetNumberOfDimensions(arg) == 2; }
    if (form == 'n') { return vector && n == 5; }
    if (form == 't') { return vector && n == 2; }
    if (n != 1) { return 0; }
    const double value = mxGetScalar(arg);
    if (form == 'i') { return value >= 0 && value <= 2 && value == (double)(int32_t)value; }
    /* The strict bound avoids converting a rounded SIZE_MAX to size_t. */
    if (form == 'z') { return valid_count(value); }
    return 1;
}

static mxArray *error_detail(int32_t status, const rm_energybasic_error_detail *d)
{
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *err = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(err, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(err, 0, "kind_name", mxCreateString(rm_energybasic_error_kind_name(status)));
    mxSetField(err, 0, "field", mxCreateString(d->field));
    mxSetField(err, 0, "reason", mxCreateString(d->reason));
    if (status >= 256) {
        (void)mxAddField(err, "position");
        mxSetField(err, 0, "position", mxCreateDoubleScalar((double)((status >> 8) - 1)));
    }
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {d->expected, d->found, d->index};
    const double reals[] = {d->expected_value, d->found_value};
    for (unsigned int j = 0; j < 5; ++j) {
        if ((d->set & (1U << j)) != 0) {
            mxArray *value;
            if (j < 3) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(value) = integers[j];
            } else { value = mxCreateDoubleScalar(reals[j - 3]); }
            (void)mxAddField(err, names[j]);
            mxSetField(err, 0, names[j], value);
        }
    }
    return err;
}

static int has_record(int count, const mxArray **args)
{
    for (int j = 0; j < count; ++j) {
        if (mxIsStruct(args[j])) { return 1; }
    }
    return 0;
}

static int32_t bad_record(rm_energybasic_error_detail *d, const char *field, const char *reason)
{
    (void)snprintf(d->field, sizeof(d->field), "%s", field);
    (void)snprintf(d->reason, sizeof(d->reason), "%s", reason);
    return RM_ENERGYBASIC_INVALID_INPUT;
}

static int real_scalar(const mxArray *arg)
{
    return mxIsDouble(arg) && !mxIsComplex(arg) && !mxIsSparse(arg) && mxGetNumberOfElements(arg) == 1;
}

/* A plain number is exact (std_dev 0); a scalar struct gives value and std_dev. */
static int32_t read_measured(const mxArray *arg, const char *name, double *pair, rm_energybasic_error_detail *d)
{
    pair[1] = 0;
    if (!mxIsStruct(arg)) {
        if (!real_scalar(arg)) { return bad_record(d, name, "expected a real scalar number or a measured struct"); }
        pair[0] = mxGetScalar(arg);
        return RM_ENERGYBASIC_OK;
    }
    if (mxGetNumberOfElements(arg) != 1) {
        return bad_record(d, name, "struct arrays are not supported; pass a scalar struct with value and std_dev");
    }
    const mxArray *value = mxGetField(arg, 0, "value");
    const mxArray *deviation = mxGetField(arg, 0, "std_dev");
    if (value == NULL || deviation == NULL) {
        return bad_record(d, name, "a measured struct needs the fields value and std_dev");
    }
    if (!real_scalar(value)) { return bad_record(d, name, "value must be a real double scalar"); }
    if (!real_scalar(deviation)) { return bad_record(d, "std_dev", "std_dev must be a real double scalar"); }
    pair[0] = mxGetScalar(value);
    pair[1] = mxGetScalar(deviation);
    return RM_ENERGYBASIC_OK;
}

static void report_notes(const UBinding *u, const int32_t *note, mxArray *unavailable)
{
    for (size_t i = 0; i < u->outputs; ++i) {
        const int32_t kind = note[i] & 255;
        const int32_t position = (note[i] >> 8) - 1;
        if (kind == RM_ENERGYBASIC_NOTE_UNAVAILABLE) {
            mxSetCell(unavailable, (mwIndex)i, mxCreateString(rm_energybasic_note_text(note[i])));
        } else {
            mxSetCell(unavailable, (mwIndex)i, mxCreateString(""));
        }
        if (kind == RM_ENERGYBASIC_NOTE_NEAR_LIMIT) {
            mexWarnMsgIdAndTxt("ricemath:energybasic:near_limit", "near_limit: input %s: %s",
                               position >= 0 && (size_t)position < u->inputs ? u->names[position] : "none",
                               rm_energybasic_note_text(note[i]));
        }
    }
}

static mxArray *measured_result(const UBinding *u, const double *out, const double *deviation,
                                const double *grad, const int32_t *note)
{
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *values = mxCreateDoubleMatrix((mwSize)u->outputs, 1, mxREAL);
    mxArray *spreads = mxCreateDoubleMatrix((mwSize)u->outputs, 1, mxREAL);
    mxArray *gradient = mxCreateDoubleMatrix((mwSize)u->outputs, (mwSize)u->inputs, mxREAL);
    mxArray *unavailable = mxCreateCellMatrix(1, (mwSize)u->outputs);
    for (size_t i = 0; i < u->outputs; ++i) {
        mxGetPr(values)[i] = out[i];
        mxGetPr(spreads)[i] = deviation[i];
        for (size_t j = 0; j < u->inputs; ++j) {
            mxGetPr(gradient)[j * u->outputs + i] = grad[i * u->inputs + j];
        }
    }
    report_notes(u, note, unavailable);
    mxSetField(result, 0, "value", values);
    mxSetField(result, 0, "std_dev", spreads);
    mxSetField(result, 0, "gradient", gradient);
    mxSetField(result, 0, "unavailable", unavailable);
    return result;
}

/* Entered only when the numeric path met a struct; all inputs are independent. */
static mxArray *evaluate_uncertain(const char *name, int count, const mxArray **args, mxArray **err)
{
    const size_t bindings_count = sizeof(ubindings) / sizeof(ubindings[0]);
    const UBinding *u = NULL;
    for (size_t i = 0; i < bindings_count; ++i) {
        if (strcmp(name, ubindings[i].name) == 0) { u = &ubindings[i]; }
    }
    rm_energybasic_error_detail detail = {0};
    int32_t status = u == NULL ? bad_record(&detail, "function", "measured structs are not supported by this function")
                               : RM_ENERGYBASIC_OK;
    double value[8] = {0};
    double deviation[8] = {0};
    for (int j = 0; status == RM_ENERGYBASIC_OK && j < count; ++j) {
        double pair[2];
        status = read_measured(args[j], u->names[j], pair, &detail);
        value[j] = pair[0];
        deviation[j] = pair[1];
    }
    double out[MAX_OUTPUTS];
    double spread[MAX_OUTPUTS];
    int32_t note[MAX_OUTPUTS];
    double grad[MAX_OUTPUTS * 8];
    if (status == RM_ENERGYBASIC_OK) {
        status = u->call(value, deviation, NULL, out, spread, note, grad, &detail);
    }
    if (status != RM_ENERGYBASIC_OK) {
        *err = error_detail(status, &detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    return measured_result(u, out, spread, grad, note);
}

static mxArray *evaluate(const Binding *binding, int count, const mxArray **args, mxArray **err)
{
    if (count != binding->count) { fail("Wrong input count"); return NULL; }
    const int special = binding->forms[0] != '\0';
    const mxClassID precision = mxGetClassID(args[0]);
    const mwSize dimensions = mxGetNumberOfDimensions(args[0]);
    const mwSize *shape = mxGetDimensions(args[0]);
    for (int j = 0; j < count; ++j) {
        if ((precision != mxDOUBLE_CLASS && precision != mxSINGLE_CLASS) ||
            mxIsComplex(args[j]) || mxIsSparse(args[j]) ||
            mxGetClassID(args[j]) != precision ||
            (special ? !valid_form(args[j], binding->forms[j]) :
             (mxGetNumberOfDimensions(args[j]) != dimensions ||
              memcmp(shape, mxGetDimensions(args[j]), (size_t)dimensions * sizeof(*shape)) != 0))) {
            if (has_record(count, args)) { return evaluate_uncertain(binding->name, count, args, err); }
            fail("Expected matching full real single or double arrays"); return NULL;
        }
    }
    const size_t output = binding->output_size == NULL ? binding->output : binding->output_size(args);
    mxArray *result = special ? mxCreateNumericMatrix((mwSize)output, 1, precision, mxREAL) :
        mxCreateNumericArray(dimensions, shape, precision, mxREAL);
    const size_t width = mxGetElementSize(result);
    for (size_t k = 0; k < (special ? 1 : mxGetNumberOfElements(result)); ++k) {
        rm_energybasic_error_detail detail = {0};
        Invoke invoke = precision == mxSINGLE_CLASS ? binding->narrow : binding->wide;
        const int32_t status = invoke(args, k, (char *)mxGetData(result) + k * width, &detail);
        if (status != RM_ENERGYBASIC_OK) {
            mxDestroyArray(result);
            *err = error_detail(status, &detail);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return result;
}

static void return_outputs(int nlhs, mxArray *plhs[], mxArray *result, mxArray *err)
{
    if (nlhs == 2) { plhs[1] = err == NULL ? mxCreateDoubleMatrix(0, 0, mxREAL) : err; }
    else if (err != NULL) {
        char identifier[96];
        char reason[128];
        char kind[32];
        (void)mxGetString(mxGetField(err, 0, "kind_name"), kind, sizeof(kind));
        (void)mxGetString(mxGetField(err, 0, "reason"), reason, sizeof(reason));
        (void)snprintf(identifier, sizeof(identifier), "ricemath:energybasic:%s", kind);
        mxDestroyArray(err);
        mxDestroyArray(result);
        mexErrMsgIdAndTxt(identifier, "%s", reason);
        return;
    }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0])) { fail("Expected a command"); return; }
    char name[128];
    if (mxGetString(prhs[0], name, sizeof(name)) != 0) { fail("Command too long"); return; }
    mxArray *result = NULL;
    mxArray *err = NULL;
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        result = mxCreateString(rm_energybasic_version());
    } else if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = mxCreateCellMatrix(1, (mwSize)(count + 1));
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(result, (mwIndex)i, mxCreateString(bindings[i].name));
        }
        mxSetCell(result, (mwIndex)count, mxCreateString("version"));
    } else {
        for (size_t i = 0; i < count; ++i) {
            if (strcmp(name, bindings[i].name) == 0) {
                result = evaluate(&bindings[i], nrhs - 1, prhs + 1, &err);
                break;
            }
        }
        if (result == NULL) { fail("Unknown function"); return; }
    }
    return_outputs(nlhs, plhs, result, err);
}
