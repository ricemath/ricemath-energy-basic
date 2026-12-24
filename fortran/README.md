# ricemath-energy-basic for Fortran

## Use the functions

The module `ricemath_energybasic` (`fortran/src/ricemath_energybasic.f90`) wraps the C library.
Each routine takes plain numbers, writes its result, and ends with `status`. A `status` of 0 is
success. Any other value is an error code; read it with `error_kind` and `error_kind_name`.

```fortran
program demo
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_energybasic
  implicit none
  real(c_double) :: hdd
  integer :: status
  call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, hdd, status)
  if (status /= 0) stop 1
  print *, hdd
end program demo
```

Build and run the module, the test and the example with `bash fortran/test/run.sh` from the
repository root, after `cargo build --release -p ricemath-energy-basic-capi`.

Every routine has a form for single precision with the suffix `_f32`, for example `hdd_mean_f32`.

## Numbers with a measured deviation

The module `ricemath_energybasic_uncertain` (`fortran/src/ricemath_energybasic_uncertain.f90`, made
by `tools/gen_fortran_uncertain.py`) adds a second form to the same names. The plain calls above do
not change: the same calls give the same results, the same errors and the same bits.

The second form takes one `measured` number (a value and a `std_dev`) for each input, in the order
of the plain call, and gives a `measured_result` in place of the plain output.

```fortran
use ricemath_energybasic_uncertain
type(measured_result) :: r
real(c_double) :: plain
call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, plain, status)
call hdd_mean(measured(5.0_c_double, 0.1_c_double), measured(15.0_c_double, 0.1_c_double), &
              measured(12.0_c_double, 0.1_c_double), r, status)
! r%value equals plain; r%std_dev is the standard deviation of the result;
! r%gradient(i) is the partial derivative for input i.
```

- An optional last argument `corr` is the n by n correlation matrix of the inputs. When you leave
  it out, the inputs are independent.
- An optional argument `field` receives the name of the input that caused an error, for example
  `std_dev` when a deviation is negative, infinite or not a number.
- `r%note_kind` is 0 (no note), 1 (`near_limit`: the value is valid, but the interval of two
  standard deviations of the input at position `r%note_input` leaves its range) or 2
  (unavailable: the value and `std_dev` are NaN). `note_text(r%note)` gives the text of the note.
  A call that sets a note still has `status` 0.
- A function with more than one output (`iso13790_gain_split`) takes an array of `measured_result`.
