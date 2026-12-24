# COBOL

Use the C library from GnuCOBOL 3 or later. Link `libricemath_energy_basic_capi.a` and
include the copybooks of `cobol/copy`.

## Plain usage

Each plain function is a `CALL STATIC` of the C export. Numbers are `COMP-2`, the result
goes by reference, and the status is the return value (0 is success).

```cobol
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS
               BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
```

`cobol/example/example.cob` is a complete program. `COPY RMEBCONS` gives the status codes
and `COPY RMEBTYPE` gives the structures (for example `RM-ERROR-DETAIL`).

Build and test: `cargo build --release -p ricemath-energy-basic-capi`, then
`bash cobol/test/run.sh`.

## Measured inputs and notes

Measured inputs add a standard deviation to each input. `COPY RMEBUDAT` in
WORKING-STORAGE and `COPY RMEBUNC` in the PROCEDURE DIVISION give one entry ending in
`-U` for each function that takes real numbers, for example `HDD-MEAN-U`. The entry calls
the C export `rm_energybasic_<name>_propagate` with the arrays by reference.

The plain call and the `-U` entry side by side:

```cobol
      * plain
           CALL STATIC "rm_energybasic_hdd_mean" USING
               BY VALUE T-MIN T-MAX T-BASE
               BY REFERENCE DEGREE-DAYS BY VALUE NO-DETAIL
               RETURNING STATUS-CODE
      * measured: value and std_dev of each input, in plain-call order
           MOVE T-MIN TO UNC-V(1)
           MOVE T-MAX TO UNC-V(2)
           MOVE T-BASE TO UNC-V(3)
           MOVE 0.5 TO UNC-S(1) UNC-S(2)
           MOVE 0.25 TO UNC-S(3)
           PERFORM HDD-MEAN-U
```

After the call, `UNC-STATUS` is 0 or an error status. The outputs are `UNC-O(k)` (value),
`UNC-OS(k)` (std_dev) and `UNC-ON(k)` (note) for output k. `UNC-G` holds the gradient, one row of
inputs for each output. By default the inputs are not correlated (identity). For a correlation
matrix, fill `UNC-R` row by row and `SET UNC-CORR-PTR TO ADDRESS OF UNC-CORR`. A zero
std_dev makes an input exact. A negative, infinite or NaN std_dev is an error, and
`RM-DETAIL-FIELD` names `std_dev`.

### Read the note

`MOVE UNC-ON(1) TO UNC-NOTE-IN` and `PERFORM NOTE-TEXT-U`. Then `UNC-NOTE-KIND` is 0 (no
note), 1 (`near_limit`: the value is valid, and a two-standard-deviation interval of the
input at zero-based position `UNC-NOTE-INPUT` leaves its range) or 2 (`unavailable`: value
and std_dev are NaN). `UNC-NOTE-TEXT` has the text. `cobol/example/uncertain.cob` shows it.

The plain calls do not change: their signatures, results, errors and dependencies are the
same with or without the `-U` entries.
