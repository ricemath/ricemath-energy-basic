"""Generate MATLAB bindings from the public C header (standard library only)."""

import argparse
import difflib
import pathlib
import re
import textwrap

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


# Report any missing C exports for these slice and buffer functions.
MISSING = (
    "neutral_level",
    "stack_flows",
    "rc1_simulate",
    "rc1_heat_for_setpoints",
    "two_node_simulate",
    "temperature_bins",
    "degree_days_from_bins",
    "bin_energy",
)

# 5R1C and N-node network functions: n is the length of the first vector.
RC = (
    "rc_network_steady",
    "rc_network_time_constants",
    "rc_network_step_exact",
    "rc_network_step_cn",
)
FIVE = ("iso13790_5r1c_step_cn", "iso13790_5r1c_step_exact")
FIXED = (
    "iso13790_gain_split",
    "heating_energy_year",
    "heating_energy_from_degree_days",
)

# Record fields in C declaration order; array entries are copied individually.
HEATING_RESULTS = {
    "heating_energy_year": (
        "base_temperature",
        *(f"degree_days[{i}]" for i in range(12)),
        "degree_days_year",
        *(f"energy_kwh_months[{i}]" for i in range(12)),
        "energy_kwh_year",
        "heat_kwh_year",
        "mean_power_w",
    ),
    "heating_energy_from_degree_days": ("heat_kwh", "energy_kwh"),
}

# C buffer length and returned scalar count.
BUFFERS = {
    "stack_flows": ("mxGetNumberOfElements(a[0]) / 3", "n + 1"),
    "rc1_simulate": ("mxGetNumberOfElements(a[4])", "n"),
    "rc1_heat_for_setpoints": ("mxGetNumberOfElements(a[4])", "n"),
    "two_node_simulate": ("mxGetNumberOfElements(a[3])", "2 * n"),
    "temperature_bins": ("mxGetNumberOfElements(a[3])", "n"),
    **dict.fromkeys(RC, ("mxGetNumberOfElements(a[0])", "n")),
}


def input_argument(
    param: str, field: str, index: int, suffix: str, ctype: str
) -> tuple[str, list[str], str]:
    """Describe one input's shape, local declarations and C argument."""
    data = f"(({ctype} *)mxGetData(a[{index}]))"
    if "two_node" in param:
        fields = ", ".join(f"{data}[{i}]" for i in range(5))
        setup = [f"rm_energybasic_two_node{suffix} net = {{{fields}}};"]
        return "n", setup, "&net"
    if "five_r_one_c" in param:
        size, form, label = (
            (5, "u", "input") if "_input" in param else (6, "b", "building")
        )
        fields = ", ".join(f"{data}[{i}]" for i in range(size))
        kind = "five_r_one_c_input" if form == "u" else "five_r_one_c"
        setup = [f"rm_energybasic_{kind}{suffix} {label} = {{{fields}}};"]
        return form, setup, f"&{label}"
    if param.startswith("const "):
        return pointer_argument(field, index, data)
    return scalar_argument(param, field, data)


def pointer_argument(field: str, index: int, data: str) -> tuple[str, list[str], str]:
    """Describe one constant array input, which may be empty."""
    forms = {"g": "m", "state": "t", "days": "p", "months": "p", "leaks": "l"}
    return forms.get(field, "v"), [], f"(mxIsEmpty(a[{index}]) ? &empty : {data})"


def scalar_argument(param: str, field: str, data: str) -> tuple[str, list[str], str]:
    """Describe one broadcast scalar input."""
    if param.startswith("int32_t"):
        return "i", [], f"(int32_t){data}[k]"
    if field == "steps":
        return "z", [], f"(size_t){data}[k]"
    return "s", [], f"{data}[k]"


def output_argument(
    param: str, ctype: str, suffix: str, fallback: str
) -> tuple[list[str], str]:
    """Return the local declarations and C argument of one output parameter."""
    if "five_r_one_c_state" in param:
        return [f"rm_energybasic_five_r_one_c_state{suffix} st;"], "&st"
    if "[3]" in param:
        return [], f"(({ctype} *)o)"
    if "fit_result" in param:
        return [f"rm_energybasic_fit_result{suffix} fit;"], "&fit"
    if "rm_energybasic_heating_" in param:
        record_type = param.split(maxsplit=1)[0]
        return [f"{record_type}{suffix} heating;"], "&heating"
    return [], fallback


def shape_checks(args: list[str], forms: str) -> list[str]:
    """Check that every network array has the node count of the first vector."""
    sizes = {"v": "n", "m": "n * n"}
    return [
        f"if (mxGetNumberOfElements(a[{position}]) != {sizes[form]}) "
        f'{{ return bad_shape(d, "{args[position]}"); }}'
        for position, form in enumerate(forms)
        if position and form in sizes
    ]


def adapter(name: str, params: list[str], suffix: str, ctype: str) -> tuple:
    """Describe input shapes and emit one checked C invocation without layout casts."""
    args, forms, values, setup, outputs = [], "", [], [], []
    length = "0"
    buffer = name in BUFFERS
    if buffer:
        setup.append(f"const size_t n = {BUFFERS[name][0]};")
    for param in params[:-1]:
        match = re.search(r"(\w+)(?:\[\d\])?$", param)
        if match is None:
            message = f"Cannot parse C parameter: {param}"
            raise ValueError(message)
        field = match[1]
        if param.startswith("size_t") and field == "n" and name in RC:
            values.append("n")
            continue
        if param.startswith("size_t") and field != "steps":
            values.append(length)
            continue
        if name == "temperature_bins" and field in ("hours", "out"):
            args.append(field)
            forms += "v"
            length = f"mxGetNumberOfElements(a[{len(args) - 1}])"
            setup.append(
                f"if (n > 0) {{ memcpy(o, mxGetData(a[3]), n * sizeof({ctype})); }}"
            )
            values.append(f"(n == 0 ? &empty : ({ctype} *)o)")
            continue
        if not param.startswith("const ") and (
            "*" in param or re.search(r"\[\d\]", param)
        ):
            outputs.append(field)
            offset = " + n" if field in ("result", "inflow") else ""
            fallback = (
                f"(n == 0 ? &empty : ({ctype} *)o{offset})"
                if buffer
                else f"(({ctype} *)o) + {len(outputs) - 1}"
            )
            declarations, value = output_argument(param, ctype, suffix, fallback)
            setup.extend(declarations)
            values.append(value)
            if buffer and "fit_result" not in param:
                length = "n"
            continue
        index = len(args)
        args.append(field)
        form, declarations, value = input_argument(param, field, index, suffix, ctype)
        form = "v" if name in RC and form == "t" else form
        forms += form
        setup.extend(declarations)
        values.append(value)
        divisor = 2 if field in ("days", "months") else 3 if field == "leaks" else 1
        length = f"mxGetNumberOfElements(a[{index}]) / {divisor}"
    special = forms != "s" * len(args) or name in FIXED
    setup.extend(shape_checks(args, forms) if name in RC else [])
    if buffer or (special and any(c in forms for c in "vtplm")):
        setup.insert(0, f"{ctype} empty = 0;")
    call = f"rm_energybasic_{name}{suffix}({', '.join(values)}, d)"
    count, tail = result_call(name, params, ctype, call, len(outputs))
    code = (
        f"static int32_t call_{name}{suffix}(const mxArray **a, size_t k, "
        "void *o, rm_energybasic_error_detail *d) { (void)k; "
        + " ".join(setup)
        + " "
        + tail
        + " }"
    )
    return args, forms if special else "", count, code


def result_call(
    name: str, params: list[str], ctype: str, call: str, count: int
) -> tuple[int, str]:
    """Write fixed-size outputs using their C types and explicit fit fields."""
    structs = {
        "power_law_fit": ("fit", ("c", "n", "r_squared")),
        **dict.fromkeys(FIVE, ("st", ("mass_end", "mass_mean", "surface", "air"))),
        **{name: ("heating", fields) for name, fields in HEATING_RESULTS.items()},
    }
    if name in structs:
        local, fields = structs[name]
        copies = " ".join(
            f"out[{i}] = {local}.{field};" for i, field in enumerate(fields)
        )
        return len(fields), (
            f"int32_t status = {call}; if (status == 0) {{ {ctype} *out = o; "
            f"{copies} }} return status;"
        )
    if name in FIXED:
        return 3, f"return {call};"
    return (2 if params[-2].endswith("out[2]") else count), f"return {call};"


def output_help(name: str, forms: str, count: int) -> str:
    """Describe the output shape in the help text."""
    if name in HEATING_RESULTS:
        fields = ", ".join(HEATING_RESULTS[name])
        order = "\n".join("% " + line for line in textwrap.wrap(fields + ".", 94))
        return (
            f"% Output: {count}-element column in this order:\n{order}\n% Precision: "
        )
    if name == "stack_flows":
        return "% Output: buffer as a column (stack flows followed by total inflow); "
    if name in BUFFERS:
        return "% Output: buffer as a column; "
    return (
        f"% Output: {count}-element column; "
        if forms
        else "% Output: broadcast shape; "
    )


def uncertain_table() -> str:
    """Return the table of propagation functions, read from the generated C exports."""
    exports = (ROOT / "capi/src/propagate_exports.rs").read_text()
    pattern = re.compile(
        r"^propagate_export! \{ rm_energybasic_(\w+)_propagate, \S+ \S+ (\d+), "
        r"(\d+), \(([^)]*)\)",
        re.MULTILINE,
    )
    rows = ["/* Generated; do not edit. */", "static const UBinding ubindings[] = {"]
    for match in pattern.finditer(exports):
        name, n_in, n_out, names = match.groups()
        inputs = re.findall(r'"(\w+)"', names)
        if len(inputs) != int(n_in) or len(inputs) > 8:
            message = f"{name}: input names disagree with the export line"
            raise SystemExit(message)
        padded = ", ".join(f'"{x}"' for x in inputs)
        rows.append(
            f'    {{"{name}", {n_in}, {n_out}, '
            f"rm_energybasic_{name}_propagate, {{{padded}}}}},"
        )
    rows.append("};\n")
    return "\n".join(rows)


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths, bound names and explicitly deferred C functions."""
    header = (ROOT / "capi/include/ricemath_energybasic.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    exports = [
        e
        for e in re.findall(r"int32_t rm_energybasic_(\w+)\(([^;]+)\);", header)
        # The forms of this language come with its own task.
        if not e[0].endswith(("_ratio", "_i64"))
    ]
    skipped = [name for name in MISSING if name not in dict(exports)]
    entries, code = [], []
    for name, signature in exports:
        if name.endswith("_f32") or name == "error_kind":
            continue
        params = signature.split(", ")
        for suffix, ctype in (("", "double"), ("_f32", "float")):
            args, forms, count, wrapper = adapter(name, params, suffix, ctype)
            code.append(wrapper)
        sizer = "NULL"
        if name in BUFFERS:
            length, size = BUFFERS[name]
            sizer = f"size_{name}"
            code.append(
                f"static size_t {sizer}(const mxArray **a) {{ "
                f"const size_t n = {length}; return {size}; }}"
            )
        entries.append((name, len(args), forms, count, sizer))
        usage = ", ".join(args)
        comment = re.search(
            r"/\* ([^\n]+) \*/\nint32_t rm_energybasic_" + name + r"\(", header
        )
        help_text = comment[1] if comment else "Call the checked C library function."
        help_lines = "\n".join("% " + line for line in textwrap.wrap(help_text, 94))
        shapes = {
            "v": "real vector",
            "p": "flat adjacent pairs",
            "b": "[h_ve h_is h_w h_ms h_em c_m]",
            "u": "[t_sup t_ext phi_air phi_surface phi_mass]",
            "m": "square matrix with n * n elements (symmetric)",
            "n": "[c_air c_mass g_air_out g_air_mass g_mass_out]",
            "t": "[air mass]",
            "l": "flat adjacent [height coefficient exponent] triples",
            "s": "scalar",
            "i": "integer selector",
            "z": "nonnegative integer",
        }
        input_help = "".join(
            f"% {arg}: {shapes[form]}.\n"
            for arg, form in zip(args, forms, strict=False)
        )
        files[f"+ricemath/+energybasic/{name}.m"] = (
            f"function [value, err] = {name}({usage})\n"
            f"% {name.upper()} {help_text.split('. ')[0].rstrip('.')}.\n"
            f"% Usage: value = ricemath.energybasic.{name}({usage})\n{help_lines}\n"
            f"% Inputs: {usage}; real arrays, in the consistent units "
            "described above.\n"
            + output_help(name, forms, count)
            + "single if any input is single, otherwise double.\n"
            + "% Errors: ricemath:energybasic:<C kind>, with the C field and reason.\n"
            + input_help
            + COPYRIGHT
            + f"    [value, err] = ricemath_energybasic_call('{name}', nargout, "
            f"{usage});\nend\n"
        )
    files["ricemath_energybasic_mex_uncertain.h"] = uncertain_table()
    code.append("static const Binding bindings[] = {")
    code.extend(
        f'    {{"{name}", {n}, call_{name}, call_{name}_f32, '
        f'"{forms}", {count}, {sizer}}},'
        for name, n, forms, count, sizer in entries
    )
    code.append("};\n")
    files["ricemath_energybasic_mex_table.h"] = (
        "/* Generated; do not edit. */\n" + "\n".join(code)
    )
    files["+ricemath/+energybasic/version.m"] = (
        "function value = version()\n% VERSION Return the C library version.\n"
        "% Usage: value = ricemath.energybasic.version()\n"
        "% Inputs: none. Output: version text.\n"
        "% Errors: gateway availability errors.\n"
        + COPYRIGHT
        + "    value = ricemath_energybasic_mex('version');\nend\n"
    )
    return files, [entry[0] for entry in entries] + ["version"], skipped


def main() -> int:
    """Write generated files or compare their complete set and contents."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("check", "list", "list-skipped"):
        parser.add_argument("--" + flag, action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        listed = skipped if options.list_skipped else names
        if listed:
            print("\n".join(listed))
        return 0
    existing = {str(p.relative_to(OUTPUT)) for p in OUTPUT.rglob("*") if p.is_file()}
    changed = False
    for path in sorted(existing | files.keys()):
        dest = OUTPUT / path
        old = dest.read_text() if dest.exists() else ""
        new = files.get(path, "")
        if old != new or path not in files:
            changed = True
            if options.check:
                print(
                    "".join(
                        difflib.unified_diff(
                            old.splitlines(keepends=True),
                            new.splitlines(keepends=True),
                            fromfile=path,
                            tofile=path + " (generated)",
                        )
                    ),
                    end="",
                )
                if old == new:
                    print(f"Stale generated file: {path}")
            elif path in files:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_text(new)
            else:
                dest.unlink()
    return int(options.check and changed)


if __name__ == "__main__":
    raise SystemExit(main())
