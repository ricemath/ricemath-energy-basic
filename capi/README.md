# C library

The header is `include/ricemath_energybasic.h`. The page `docs/c-api.md` describes each function.

## Number types

Each function with only real parameters has four forms. The name `rm_energybasic_NAME` takes `double`. The ending `_f32` takes `float`. The ending `_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter. The ending `_i64` takes an `int64_t` for each real parameter.

The `_i64` form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. The `_i64` form does not round: an integer that `double` cannot hold gives an error. An `int32_t` goes into `_i64` with no loss.

A function with an exact formula (only `+`, `-`, `*`, `/`) gives its result as an `rm_ratio`. A result that does not fit in two `int64_t` values is an error (kind `no_value`). Any other function gives a `double` from its plain form, and the `_ratio` form rounds each ratio one time. A denominator of 0 is an error (kind `invalid_input`).

```c
rm_ratio exact;
rm_energybasic_balance_point_ratio((rm_ratio){21, 1}, (rm_ratio){600, 1}, (rm_ratio){200, 1}, &exact, NULL);
printf("balance_point_ratio=%lld/%lld\n", (long long)exact.num, (long long)exact.den);
rm_energybasic_balance_point_i64(21, 600, 200, &exact, NULL);
printf("balance_point_i64=%lld/%lld\n", (long long)exact.num, (long long)exact.den);
double days;
rm_energybasic_hdd_mean_i64(4, 16, 18, &days, NULL);
printf("hdd_mean_i64=%.1f\n", days);
int32_t code = rm_energybasic_hdd_mean_i64(9007199254740993, 16, 18, &days, NULL);
printf("2^53+1 code=%d\n", (int)code);
code = rm_energybasic_hdd_mean_ratio((rm_ratio){1, 0}, (rm_ratio){16, 1}, (rm_ratio){18, 1}, &days, NULL);
printf("denominator 0 code=%d\n", (int)code);
float single;
rm_energybasic_balance_point_f32(21.0f, 600.0f, 200.0f, &single, NULL);
printf("balance_point_f32=%.1f\n", (double)single);
```

```text
balance_point_ratio=18/1
balance_point_i64=18/1
hdd_mean_i64=8.0
2^53+1 code=257
denominator 0 code=257
balance_point_f32=18.0
```

The functions that have no such form are on the page `docs/c-api.md`, section `Number types`.
