# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the owner). The
gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (each method in mpmath at 70 digits, the closed form of the stub doc), route S (a second calculation at 100 digits: quadrature, matrix exponential, normal equations, or the rule written a second time) and route X (scipy and numpy in float64), table `ROUTES`. |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs, in their operation order. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The grids (with the hard cases), the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror and the oracle do not agree on a value or a no-value case, or when a row cannot be computed. |

Run from the repository root (a few minutes), with a Python that has the three packages:

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

The option `--density K` (integer, default 1) makes every grid and every sampled row count K times denser, keeps today's points as a subset, and states the density in the header of each file. With K above 1 the option `--out DIR` is required: the dense files go only to DIR, never to `tests/fixtures/`, and `MANIFEST` is not written; with K = 1 the output is the same as without the option.

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the
gate fails until the generator is run again. Function rows do not run it and do not edit this
directory.
