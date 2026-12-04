"""Generate scalar MATLAB bindings from the public C header (standard library only)."""

import argparse
import difflib
import pathlib
import re
import textwrap

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths, bound names and explicitly deferred C functions."""
    header = (ROOT / "capi/include/ricemath_energybasic.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    entries, skipped, code = [], [], []
    for name, signature in re.findall(r"int32_t rm_energybasic_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name == "error_kind":
            continue
        params = signature.split(", ")
        if (
            not all(re.fullmatch(r"double \w+", p) for p in params[:-2])
            or params[-2] != "double *out"
        ):
            skipped.append(name)
            continue
        args = [p.split()[-1] for p in params[:-2]]
        entries.append((name, len(args)))
        for suffix, ctype in [("", "double"), ("_f32", "float")]:
            values = ", ".join(f"(({ctype} *)mxGetData(a[{i}]))[k]" for i in range(len(args)))
            code.append(
                f"static int32_t call_{name}{suffix}(const mxArray **a, size_t k, "
                "void *o, rm_energybasic_error_detail *d) "
                f"{{ return rm_energybasic_{name}{suffix}({values}, ({ctype} *)o, d); }}"
            )
        usage = ", ".join(args)
        comment = re.search(r"/\* ([^\n]+) \*/\nint32_t rm_energybasic_" + name + r"\(", header)
        help_text = comment[1] if comment else "Call the checked C library function."
        help_lines = "\n".join("% " + line for line in textwrap.wrap(help_text, 94))
        files[f"+ricemath/+energybasic/{name}.m"] = (
            f"function value = {name}({usage})\n% {name.upper()} {help_text.split('. ')[0]}.\n"
            f"% Usage: value = ricemath.energybasic.{name}({usage})\n{help_lines}\n"
            f"% Inputs: {usage}; real arrays, in the consistent units described above.\n"
            "% Output: broadcast shape; single if any input is single, otherwise double.\n"
            "% Errors: ricemath:energybasic:<C kind>, with the C field and reason.\n"
            + COPYRIGHT
            + f"    value = ricemath_energybasic_call('{name}', {usage});\nend\n"
        )
    code.append("static const Binding bindings[] = {")
    code.extend(f'    {{"{name}", {n}, call_{name}, call_{name}_f32}},' for name, n in entries)
    code.append("};\n")
    files["ricemath_energybasic_mex_table.h"] = "/* Generated; do not edit. */\n" + "\n".join(code)
    files["+ricemath/+energybasic/version.m"] = (
        "function value = version()\n% VERSION Return the C library version.\n"
        "% Usage: value = ricemath.energybasic.version()\n% Inputs: none. Output: version text.\n"
        "% Errors: gateway availability errors.\n"
        + COPYRIGHT
        + "    value = ricemath_energybasic_mex('version');\nend\n"
    )
    return files, [name for name, _ in entries] + ["version"], skipped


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
