# Exact numbers in Rust source

An exact number has no measurement in it: an integer, a fraction of integers in a formula,
a number defined by a standard, or a mathematical constant. Round it to the float type once.
This rule and the checker implement the owner decision supplied with this task; no external
source or upstream implementation was used.

The arithmetic rules are:

- a. Write a fraction as two integers and one division in the float type: `1.0 / 3.0`,
  never `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the fraction `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use products or `powi` for integer exponents, `sqrt` for `1/2`, `cbrt` for `1/3`,
  and `pow` with one constant for another fixed `p/q`.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or use one constant
  with 17 significant digits and its exact formula in a comment. Keep every digit of a
  number defined by a standard.
- f. Write a power of ten as `1eN`, with nonnegative `N`. Divide instead of using a negative
  power of ten: `x / 1e7`.
- g. A measured, fitted or chosen number is not exact. Write it as the source prints it,
  with the `cited` mark.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests and
`python3 -I tools/check_exact_numbers.py` for the scope. Both run in the gate through
`tools/gate.d/15-exact-numbers.sh`. The tool uses only the Python standard library.

The check reads code before a line `#[cfg(test)]`. It skips comments (including nested
block comments), strings, raw strings and character literals, while preserving lifetimes.
Integer tokens, radix integers, tuple indices, ranges and integer method calls are not
float literals. For each decimal float token it removes underscores and the float suffix,
then reduces its decimal value as an exact rational. An integer or a rational with a
power-of-two denominator passes without a mark.

The following marks must start the text of a `//` comment (after optional whitespace):

- `// cited: <source>` permits measured, fitted or chosen numbers on that line. The source
  identifies the citation in the number's documentation.
- `// cited-begin: <source>` through `// cited-end` permits those numbers in a region.
- `// exact-ok: <reason>` permits only an algorithm tolerance or limit on that line.
  It must never excuse a formula coefficient.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants from rule e. Give the exact formula or generator as the reason.

An empty source or reason fails. Marks inside strings or block comments have no effect.
The checker enforces literal values and mark syntax; review must establish whether a mark's
source or reason is appropriate. It does not prove algebraic simplification, exponent choice,
or the meaning of a coefficient.

## Initial scope

`tools/exact_scope.txt` contains 30 sorted paths. These are all tracked, hand-written Rust
source files under `src/` that pass without modification. New source files with new functions
must be added to this scope. No library arithmetic or public name changes in this task.

Of the 33 hand-written files, these three stay outside the scope for a later task:

| Source | Refused literals | Spellings |
| --- | ---: | --- |
| `src/monthly.rs` | 2 | `1.698`, `3.396` |
| `src/monthly/uncertainty.rs` | 1 | `3.396` |
| `src/propagate.rs` | 1 | `0.01` |

The following source files are generated, are outside the scope, and have zero refused
literals under this checker. They must be maintained through their generators:

- `src/generated/balance.rs`
- `src/generated/daily.rs`
- `src/generated/fit.rs`
- `src/generated/infiltration.rs`
- `src/generated/iso13790.rs`
- `src/generated/monthly.rs`
- `src/generated/power_law.rs`
- `src/generated/rc1.rs`
- `src/generated/rc2.rs`
- `src/generated/series.rs`
- `src/generated/sine.rs`
- `src/generated/whole_task.rs`
