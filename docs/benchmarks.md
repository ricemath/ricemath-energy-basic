# Benchmarks of the batch functions

Part 1 chose four batch functions. This document gives the time of each one for 64, 1,000 and
100,000 elements.

## Method

- The unit is nanoseconds for each element. Less is better.
- Each value is the best of five timed runs.
- Column `loop`: a loop over the scalar function.
- Column `batch scalar`: the batch function, built without the feature `simd`.
- Column `batch avx2`: the batch function, built with the feature `simd`.
- The batch results have the same bits as the scalar functions. Speed is the only difference.

## Setup

- Processor family: x86-64, Intel 11th generation Core, with AVX2. Two threads were available.
- Compiler: rustc 1.100.0, release profile.
- The machine was not quiet. Runs vary by about 30 percent.

## Command to repeat

```sh
cargo bench --offline --locked --bench batch
cargo bench --offline --locked --features simd --bench batch
```

The first run gives the columns `loop` and `batch scalar`. The second run gives the column
`batch avx2`. Each output line is: function, elements, method, nanoseconds for each element.

## Table

| function | elements | loop | batch scalar | batch avx2 |
|---|---|---|---|---|
| balance_point | 64 | 4.066 | 3.131 | 5.405 |
| balance_point | 1000 | 3.948 | 3.667 | 5.715 |
| balance_point | 100000 | 4.191 | 3.463 | 5.769 |
| degree_day_energy | 64 | 6.971 | 5.688 | 6.020 |
| degree_day_energy | 1000 | 7.909 | 6.449 | 5.713 |
| degree_day_energy | 100000 | 9.556 | 6.334 | 6.178 |
| ua_from_energy | 64 | 6.083 | 5.335 | 6.198 |
| ua_from_energy | 1000 | 5.705 | 5.026 | 9.386 |
| ua_from_energy | 100000 | 6.090 | 5.532 | 9.121 |
| air_changes_per_hour | 64 | 4.409 | 4.050 | 5.714 |
| air_changes_per_hour | 1000 | 4.307 | 3.769 | 7.144 |
| air_changes_per_hour | 100000 | 5.224 | 4.688 | 5.886 |

## Reading the table

- The gain is smaller than expected. The batch with the scalar kernel is about 10 to 35 percent
  faster than the loop.
- The AVX2 kernel is not faster than the scalar kernel in this run. Only `degree_day_energy`
  shows a small gain, and the noise is of the same size.
- The kernels keep the operations and the order of the scalar code, with no fused multiply-add.
  Each lane also checks its input and builds a `Result`. This work limits the gain.
- Use the feature `simd` only after you measure your own data.

## Plain calls

The bench `plain_calls` gives the time for one call of three scalar functions with f64 input. It
is the reference for a caller who wants no change when uncertain numbers are added to the library.

- Method: 2,000,000 calls, the best of five timed runs, `std::time::Instant`, release profile, no
  `simd`. The first input changes a little on each call, and `black_box` hides the values.
- Setup: x86-64 with AVX2, rustc 1.100.1. The machine was not quiet; runs vary by about 30 percent.
- Command: `cargo bench --offline --locked --bench plain_calls`. Each output line is the function
  and the nanoseconds for each call.
- `balance_point`: 11.33 ns
- `degree_day_energy`: 14.49 ns
- `hdd_met_office`: 8.08 ns

The uncertainty implementation check used the same `plain_calls` command: 7.87 ns for
`balance_point`, 14.56 ns for `degree_day_energy`, and 8.10 ns for `hdd_met_office`.
The latter two are within 2 percent of the reference above; balance point was faster.
Repeated runs ranged from 7.87 to 12.38 ns for balance point and 7.99 to 11.67 ns for
Met Office, consistent with the noisy timing conditions stated above.
