/* One translation unit for the generated C bindings. */
#include "mex.h"
#include "ricemath_energybasic.h"
#include <stdio.h>
#include <string.h>

typedef int32_t (*Invoke)(const mxArray **, size_t, void *, rm_energybasic_error_detail *);
typedef struct { const char *name; int count; Invoke wide; Invoke narrow; const char *forms; size_t output; size_t (*output_size)(const mxArray **); } Binding;
#include "ricemath_energybasic_mex_table.h"

static void fail(const char *reason)
{
    mexErrMsgIdAndTxt("ricemath:energybasic:invalid_input", "%s", reason);
}

static int valid_form(const mxArray *arg, char form)
{
    const size_t n = mxGetNumberOfElements(arg);
    const int vector = mxGetNumberOfDimensions(arg) == 2 &&
        (mxGetM(arg) == 1 || mxGetN(arg) == 1 || n == 0);
    if (form == 'v') { return vector; }
    if (form == 'l') { return vector && n % 3 == 0; }
    if (form == 'p') { return vector && n % 2 == 0; }
    if (form == 'n') { return vector && n == 5; }
    if (form == 't') { return vector && n == 2; }
    if (n != 1) { return 0; }
    const double value = mxGetScalar(arg);
    if (form == 'i') { return value >= 0 && value <= 2 && value == (double)(int32_t)value; }
    /* The strict bound avoids converting a rounded SIZE_MAX to size_t. */
    if (form == 'z') {
        return value >= 0 && value < (double)SIZE_MAX && value == (double)(size_t)value;
    }
    return 1;
}

static mxArray *evaluate(const Binding *binding, int count, const mxArray **args)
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
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:energybasic:%s",
                           rm_energybasic_error_kind_name(status));
            mxDestroyArray(result);
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
            return NULL;
        }
    }
    return result;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0])) { fail("Expected a command"); return; }
    char name[128];
    if (mxGetString(prhs[0], name, sizeof(name)) != 0) { fail("Command too long"); return; }
    mxArray *result = NULL;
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
                result = evaluate(&bindings[i], nrhs - 1, prhs + 1);
                break;
            }
        }
        if (result == NULL) { fail("Unknown function"); return; }
    }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
