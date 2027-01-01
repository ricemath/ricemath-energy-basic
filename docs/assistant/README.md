# Assistant function catalogue

`functions.json` describes every plain public function of `pyrmathenergybasic`.
The `_f32` forms are listed on their plain function. The Python bindings accept
measured scalar arguments on the same callable; they do not export separate
`_u` or `_propagate` functions. An exact step with no unsuffixed Python callable
is a plain function in its own right.

The descriptions and units come from `docs/pages/functions.md`, `spec/`, and
`docs/bibliography/functions.toml`. A `source` names a work key in the bibliography,
`definition`, or `derivation`. A work key does not assert that its source text was
read: the bibliography records that separately. The `notice` repeats the source
limitation sentence in the root README.

The core is unit-neutral. `temperature unit`, `flow unit`, `area unit`, and
`speed unit` preserve that documented freedom. A `caller coefficient unit` means
that the caller must supply coefficients consistent with the model's input and
output units; no handbook coefficient or implied unit conversion is supplied.
The SI labels on other entries specify a consistent example system, not automatic
conversion. In particular, stack-pressure temperatures are absolute kelvin;
degree-day energy with W/K and K d returns Wh; the yearly whole-task functions
return kWh. Record arguments state the units of their fields in `meaning`.
An output describing a tuple states its element order; record outputs name each
field individually. `whole_task` marks the two composed annual heating calls.

`questions.tsv` has one plain-language question for each function, across all
12 groups. The checker ranks candidates with the supplied word-search weights.
Improve descriptions or aliases if a question misses its intended top three.

After building the C library, update example results and the installed copy with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathenergybasic --write
```

Run the checks with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathenergybasic --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathenergybasic
node --test tests/assistant.mjs
```

The gate repeats these checks and opens the installed wheel's `assistant.json`
with `importlib.resources.files`, comparing its bytes with the documentation.
The checker handles both ctypes dataclasses and compiled Python record classes.
