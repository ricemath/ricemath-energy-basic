## Errors

With one output, a failed call throws an error. Its identifier is `ricemath:energybasic:<kind>`. The kinds are:

- `invalid_input`: an input is not valid (for example a value out of range).
- `no_value`: the input is valid but no result exists.
- `null_pointer`: an internal pointer was null.
- `panic`: the core stopped on an unexpected state.
- `unknown_error`: the status code has no known kind.

Catch it like this:

```matlab
try
    value = ricemath.energybasic.hdd_mean(10, 5, 18);
catch err
    disp(err.identifier);
end
```

With two outputs, `[value, err] = ricemath.energybasic.hdd_mean(10, 5, 18)`, a native failure gives an empty `value` and an error struct. On success `err` is empty. The struct has these fields:

- `status`: the complete C status code.
- `kind_name`: the kind, as in the identifier.
- `field`: the name of the core input that is not valid.
- `reason`: the cause, in words.
- `message`: the full message.
- `position`: the zero-based argument position. It is present only when the C code gives one.
- `expected`, `found`, `index`, `expected_value`, `found_value`: present only when the core sets them.

The MATLAB wrapper finds an input of the wrong type and shapes that cannot broadcast. These throw `ricemath:energybasic:invalid_input` even with two outputs. A failed broadcast returns no partial result. See also the [C status codes](https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/c-api.md#status-codes-and-storage-rules).

## Number types

- Inputs must be full real numeric arrays.
- If any input is `single`, every input becomes `single`. The single-precision C export runs, and the result is `single`.
- Otherwise the inputs and the result are `double`.
- There are no separate `_f32` names in MATLAB.

## Accuracy

The library has a validation report of 32 functions, in double and single precision. The report compares each function with high-precision reference values. The largest error in the report is 3.389 units of `eps * scale`. The limit is 16 units. The full report is at https://github.com/ricemath/ricemath-energy-basic/blob/main/docs/validation-report.json

For this package, a test compares the result of every call with the result of the Rust library, bit for bit. This shows that the package gives the same numbers as the library. It does not prove the numbers on other MATLAB hosts.

## Release notes

Newest first. Only what a MATLAB or Octave user can see.

- **Unreleased.** The `ricemath.energybasic` functions are in this repository. They are in no package registry. Build them from a checkout, as the Install section shows. The Octave package archive has version 0.1.1.

The other releases (Rust 0.1.1 and 0.1.0, Python 0.1.1, JavaScript 0.1.1) did not change this package. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-energy-basic/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-energy-basic/issues).

## Technical notes

This part is for maintainers.

### Status

The functions call the stateless C library through one MEX gateway. No MATLAB licence is needed for the Octave build or gate. MATLAB compilation and `checkcode` are owner steps (owner decision D54). The gate does not run them. `build_pkg` removes its staging on exit and rejects output folders inside the checkout, also through symlinks. It copies `matlab/src`, the generated `+ricemath` tree, the supplied MEX, `DESCRIPTION`, both licence files, an MIT `COPYING` file and an `INDEX` made from the generator's `--list`. The package test redirects the package list and prefixes to temporary storage in a separate Octave process and removes them afterwards.

### Bits

@BITS@

### Lint and tests

@LINT@

@FOOTER@
