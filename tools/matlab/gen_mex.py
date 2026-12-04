"""Generate MATLAB bindings from the public C header (standard library only)."""

import argparse
import difflib
import pathlib
import re
import textwrap

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


# These core functions have no public C export yet; keep their absence visible.
MISSING = ("neutral_level", "stack_flows", "rc1_simulate", "rc1_heat_for_setpoints",
           "two_node_simulate", "temperature_bins", "degree_days_from_bins", "bin_energy")


def input_argument(param: str, field: str, index: int, suffix: str,
                   ctype: str) -> tuple[str, list[str], str]:
    """Describe one input's shape, local declarations and C argument."""
    data = f"(({ctype} *)mxGetData(a[{index}]))"
    if "two_node" in param:
        fields = ", ".join(f"{data}[{i}]" for i in range(5))
        setup = [f"rm_energybasic_two_node{suffix} net = {{{fields}}};"]
        return "n", setup, "&net"
    if param.startswith("const "):
        form = "t" if field == "state" else "p" if field in ("days", "months") else "v"
        return form, [], f"(mxIsEmpty(a[{index}]) ? &empty : {data})"
    if param.startswith("int32_t"):
        return "i", [], f"(int32_t){data}[k]"
    if field == "steps":
        return "z", [], f"(size_t){data}[k]"
    return "s", [], f"{data}[k]"


def adapter(name: str, params: list[str], suffix: str, ctype: str) -> tuple:
    """Describe input shapes and emit one checked C invocation without layout casts."""
    args, forms, values, setup, outputs = [], "", [], [], []
    for param in params[:-1]:
        match = re.search(r"(\w+)(?:\[2\])?$", param)
        if match is None:
            message = f"Cannot parse C parameter: {param}"
            raise ValueError(message)
        field = match[1]
        if param.startswith("size_t") and field != "steps":
            divisor = 2 if args[-1] in ("days", "months") else 1
            values.append(f"mxGetNumberOfElements(a[{len(args) - 1}]) / {divisor}")
            continue
        if not param.startswith("const ") and ("*" in param or "[2]" in param):
            outputs.append(field)
            if "fit_result" in param:
                setup.append(f"rm_energybasic_fit_result{suffix} fit;")
                values.append("&fit")
            else:
                values.append(f"(({ctype} *)o) + {len(outputs) - 1}")
            continue
        index = len(args)
        args.append(field)
        form, declarations, value = input_argument(param, field, index, suffix, ctype)
        forms += form
        setup.extend(declarations)
        values.append(value)
    special = forms != "s" * len(args)
    if special and any(c in forms for c in "vtp"):
        setup.insert(0, f"const {ctype} empty = 0;")
    call = f"rm_energybasic_{name}{suffix}({', '.join(values)}, d)"
    count, tail = result_call(name, params, ctype, call, len(outputs))
    code = (f"static int32_t call_{name}{suffix}(const mxArray **a, size_t k, "
            "void *o, rm_energybasic_error_detail *d) { (void)k; "
            + " ".join(setup) + " " + tail + " }")
    return args, forms if special else "", count, code


def result_call(name: str, params: list[str], ctype: str, call: str,
                count: int) -> tuple[int, str]:
    """Write fixed-size outputs using their C types and explicit fit fields."""
    if name == "power_law_fit":
        return 3, (f"int32_t status = {call}; if (status == 0) {{ "
                   f"{ctype} *out = o; out[0] = fit.c; out[1] = fit.n; "
                   "out[2] = fit.r_squared; } return status;")
    return (2 if params[-2].endswith("out[2]") else count), f"return {call};"


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths, bound names and explicitly deferred C functions."""
    header = (ROOT / "capi/include/ricemath_energybasic.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    exports = re.findall(r"int32_t rm_energybasic_(\w+)\(([^;]+)\);", header)
    skipped = [name for name in MISSING if name not in dict(exports)]
    entries, code = [], []
    for name, signature in exports:
        if name.endswith("_f32") or name == "error_kind":
            continue
        params = signature.split(", ")
        for suffix, ctype in (("", "double"), ("_f32", "float")):
            args, forms, count, wrapper = adapter(name, params, suffix, ctype)
            code.append(wrapper)
        entries.append((name, len(args), forms, count))
        usage = ", ".join(args)
        comment = re.search(r"/\* ([^\n]+) \*/\nint32_t rm_energybasic_" + name + r"\(", header)
        help_text = comment[1] if comment else "Call the checked C library function."
        help_lines = "\n".join("% " + line for line in textwrap.wrap(help_text, 94))
        shapes = {"v": "real vector", "p": "flat adjacent pairs", "n":
                  "[c_air c_mass g_air_out g_air_mass g_mass_out]", "t": "[air mass]",
                  "s": "scalar", "i": "integer selector", "z": "nonnegative integer"}
        input_help = "".join(f"% {arg}: {shapes[form]}.\n"
                             for arg, form in zip(args, forms, strict=False))
        files[f"+ricemath/+energybasic/{name}.m"] = (
            f"function value = {name}({usage})\n% {name.upper()} {help_text.split('. ')[0]}.\n"
            f"% Usage: value = ricemath.energybasic.{name}({usage})\n{help_lines}\n"
            f"% Inputs: {usage}; real arrays, in the consistent units described above.\n"
            + (f"% Output: {count}-element column; " if forms else "% Output: broadcast shape; ")
            + "single if any input is single, otherwise double.\n"
            + "% Errors: ricemath:energybasic:<C kind>, with the C field and reason.\n"
            + input_help + COPYRIGHT
            + f"    value = ricemath_energybasic_call('{name}', {usage});\nend\n"
        )
    code.append("static const Binding bindings[] = {")
    code.extend(f'    {{"{name}", {n}, call_{name}, call_{name}_f32, "{forms}", {count}}},'
                for name, n, forms, count in entries)
    code.append("};\n")
    files["ricemath_energybasic_mex_table.h"] = "/* Generated; do not edit. */\n" + "\n".join(code)
    files["+ricemath/+energybasic/version.m"] = (
        "function value = version()\n% VERSION Return the C library version.\n"
        "% Usage: value = ricemath.energybasic.version()\n% Inputs: none. Output: version text.\n"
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
        print("\n".join(skipped if options.list_skipped else names))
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
