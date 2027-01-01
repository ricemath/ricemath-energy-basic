"""Generate the C99 interface from the deliberately restricted Rust export shapes."""

import argparse
import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = Path("capi/include/ricemath_energybasic.h")
KINDS = {
    "real": "{r} {a}", "code": "int32_t {a}", "len": "size_t {a}",
    "slice": "const {r} *{a}", "pairs": "const {r} *{a}", "triples": "const {r} *{a}",
    "pair_in": "const {r} {a}[2]",
    "net": "const rm_energybasic_two_node{s} *{a}", "real_out": "{r} *{a}",
    "pair_out": "{r} {a}[2]", "triple_out": "{r} {a}[3]",
    "quad_out": "{r} {a}[4]", "fit_out": "rm_energybasic_fit_result{s} *{a}",
}
STRUCTS = {
    "RmEnergybasicTwoNode": "rm_energybasic_two_node",
    "RmEnergybasicPowerLawFit": "rm_energybasic_fit_result",
    "RmEnergybasicErrorDetail": "rm_energybasic_error_detail",
    "RmEnergybasicFiveRoneC": "rm_energybasic_five_r_one_c",
    "RmEnergybasicFiveRoneCInput": "rm_energybasic_five_r_one_c_input",
    "RmEnergybasicFiveRoneCState": "rm_energybasic_five_r_one_c_state",
    "RmEnergybasicHeatingYear": "rm_energybasic_heating_year",
    "RmEnergybasicHeatingDegreeDays": "rm_energybasic_heating_degree_days",
}
FIELDS = {
    "T": "{r} {a}", "i32": "int32_t {a}", "u32": "uint32_t {a}",
    "u64": "uint64_t {a}", "f64": "double {a}",
    "[T; 12]": "{r} {a}[12]", "[c_char; 32]": "char {a}[32]", "[c_char; 128]": "char {a}[128]",
}
FIXED = {
    "rm_energybasic_error_kind": "int32_t rm_energybasic_error_kind(int32_t code);",
    "rm_energybasic_error_kind_name": "const char *rm_energybasic_error_kind_name(int32_t code);",
    "rm_energybasic_version": "const char *rm_energybasic_version(void);",
}
COMMENT = """/*
 * Status 0 is success. Otherwise code = kind + 256 * (position + 1),
 * with zero-based C argument position, or kind alone when no position applies.
 * Kinds: 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error.
 * A core error name selects the C parameter with the same name first;
 * otherwise c_air, c_mass, g_air_out, g_air_mass, g_mass_out select net,
 * and t_min, t_max select days. Unknown selector codes are invalid_input
 * at kind or method.
 * Every pointer except detail must be nonnull, even for length 0.
 * Null checks precede core checks; the first null in parameter order counts.
 * Scalar results are written only on status 0; buffer writes follow core semantics.
 * RC1 series and stack flows may partially write buffers on arithmetic failure.
 * temperature_bins adds counts to the initialized nonnegative output hours.
 * leaks holds triples [z, c, n]; lengths count triples or output records.
 * Buffers must be aligned and valid for their lengths;
 * inputs must be readable, outputs writable, and writable buffers must not overlap.
 * days holds 2 n values in t_min, t_max order. state and two-node temperatures
 * are [air, mass]; two-node time constants are [long, short].
 * The caller keeps one consistent set of units, as required by the core.
 * No stored state: calls are thread safe. Returned texts are static; do not free.
 * detail may be null; this never gives null_pointer. On success it is all zero.
 * detail.field is the core name (c_air, t_max); code gives the C argument.
 * Use one caller-owned detail struct for each call in progress.
 * 5R1C structs follow the core field order. rc_network n is 1 to 8.
 * capacitance, g_out, state and heat hold n values; g holds n * n
 * values in row-major order; out holds n values.
 */"""
EXPORT = re.compile(
    r'(direct|general)! \{ "([^"\n]*)", (\w+), (\w+), ([\w:]+), '
    r'\(([^()]*)\)(?: -> (\w+))? \}'
)


def require(condition: object, context: str) -> None:
    """Reject an unsupported source shape with its original context."""
    if not condition:
        message = f"unsupported: {context}"
        raise SystemExit(message)


def parse(pattern: str, context: str) -> re.Match[str]:
    """Match a supported source shape or reject it with its original context."""
    match = re.fullmatch(pattern, context)
    if match is None:
        message = f"unsupported: {context}"
        raise SystemExit(message)
    return match


def structs(source: str) -> list[str]:
    """Render each C layout in source order, rejecting unknown fields."""
    result = []
    pattern = r"#\[repr\(C\)\]\s*(?:#\[[^\n]*\]\s*)*pub struct (\w+)(<T>)? \{([^}]+)\}"
    matches = list(re.finditer(pattern, source))
    require(len(matches) == source.count("#[repr(C)]"), "repr(C) struct")
    for match in matches:
        name, generic, body = match.groups()
        require(name in STRUCTS, match[0])
        require(bool(generic) == (name != "RmEnergybasicErrorDetail"), match[0])
        fields = re.sub(r"(?m)^\s*///[^\n]*\n", "", body).strip().rstrip(",").split(",")
        for real, suffix in ([("double", ""), ("float", "_f32")] if generic else [("", "")]):
            declarations = []
            for field in fields:
                parsed = parse(r"\s*pub (\w+): (.+?)\s*", field)
                arg, kind = parsed.groups()
                plain = not kind.startswith("[T") and kind != "T"
                require(kind in FIELDS and (plain or generic), field)
                declarations.append(FIELDS[kind].format(r=real, a=arg) + ";")
            c_name = STRUCTS[name] + suffix
            result.append(f"typedef struct {c_name} {{ {' '.join(declarations)} }} {c_name};")
    return result


def pair(name: str, twin: str, line: str) -> None:
    """Require the f32 export name to be the f64 name plus `_f32`."""
    require(twin == name + "_f32" and name.startswith("rm_energybasic_"), line)


def prototypes(doc: str, name: str, twin: str, params: str) -> list[str]:
    """Render one f64 prototype and its f32 twin from a parameter template."""
    lines = [f"/* {doc} */"]
    for real, suffix, function in (("double", "", name), ("float", "_f32", twin)):
        body = params.format(r=real, s=suffix)
        lines.append(f"int32_t {function}({body}, rm_energybasic_error_detail *detail);")
    return lines


def five_prototypes(line: str) -> list[str]:
    """Render a 5R1C step that reads a building and an input and writes a state."""
    match = parse(
        r'five_export! \{ "([^"]*)", (\w+), (\w+), [\w:]+ \}',
        line,
    )
    doc, name, twin = match.groups()
    pair(name, twin, line)
    params = (
        "const rm_energybasic_five_r_one_c{s} *building, {r} dt, {r} mass, "
        "const rm_energybasic_five_r_one_c_input{s} *input, "
        "rm_energybasic_five_r_one_c_state{s} *out"
    )
    return prototypes(doc, name, twin, params)


def heating_prototypes(line: str) -> list[str]:
    """Render a whole-task heating export that writes one record."""
    match = parse(r"heating_(year|dd)_export! \{ (\w+), (\w+) \}", line)
    kind, name, twin = match.groups()
    pair(name, twin, line)
    if kind == "year":
        params = (
            "const {r} *mean_temperatures, size_t mean_temperatures_len, "
            "const {r} *daily_sigmas, size_t daily_sigmas_len, int32_t leap_year, "
            "{r} t_set, {r} gains, {r} ua, {r} efficiency, "
            "rm_energybasic_heating_year{s} *out"
        )
        doc = (
            "Heating energy of a building for a year from 12 monthly means and 12 sigmas; "
            "writes one record."
        )
    else:
        params = (
            "{r} degree_days_year, {r} ua, {r} efficiency, "
            "rm_energybasic_heating_degree_days{s} *out"
        )
        doc = "Heat and energy of a year from its degree days; writes one record."
    return prototypes(doc, name, twin, params)


def demand_prototypes(line: str) -> list[str]:
    """Render the 5R1C demand export."""
    match = parse(r"demand_export! \{ (\w+), (\w+) \}", line)
    name, twin = match.groups()
    pair(name, twin, line)
    params = (
        "const rm_energybasic_five_r_one_c{s} *building, {r} dt, {r} mass, "
        "const rm_energybasic_five_r_one_c_input{s} *input, {r} set_air, {r} *out"
    )
    doc = (
        "Heat flow that holds the air at set_air over one Crank-Nicolson step "
        "of the 5R1C model."
    )
    return prototypes(doc, name, twin, params)


def split_prototypes(line: str) -> list[str]:
    """Render the gain-split export, which writes three shares."""
    match = parse(r"split_export! \{ (\w+), (\w+) \}", line)
    name, twin = match.groups()
    pair(name, twin, line)
    params = (
        "{r} phi_int, {r} phi_sol, {r} air_fraction, {r} a_m, {r} a_t, "
        "{r} h_w, {r} h_surface, {r} out[3]"
    )
    doc = "Splits internal and solar gains into the air, surface and mass shares."
    return prototypes(doc, name, twin, params)


def rc_prototypes(line: str) -> list[str]:
    """Render one N-node network export from its documented argument list."""
    match = parse(
        r'rc_export! \{ "([^"]*)", (\w+), (\w+), \(([^()]*)\), \w+, \(\) \}',
        line,
    )
    doc, name, twin, args = match.groups()
    pair(name, twin, line)
    kinds = {"p": "const {r} *{a}", "r": "{r} {a}", "o": "{r} *{a}"}
    parts = ["size_t n"]
    for arg in args.split(", "):
        parsed = parse(r"(\w+): ([pro])", arg)
        arg_name, kind = parsed.groups()
        parts.append(kinds[kind].format(r="{r}", a=arg_name))
    return prototypes(doc, name, twin, ", ".join(parts))


def x24_export(line: str) -> list[str]:
    """Render a 5R1C or N-node export line, rejecting an unknown macro."""
    if line.startswith("five_export! "):
        return five_prototypes(line)
    if line.startswith(("heating_year_export! ", "heating_dd_export! ")):
        return heating_prototypes(line)
    if line.startswith("demand_export! "):
        return demand_prototypes(line)
    if line.startswith("split_export! "):
        return split_prototypes(line)
    if line.startswith("rc_export! "):
        return rc_prototypes(line)
    message = f"unsupported: {line}"
    raise SystemExit(message)


def exports(source: str) -> list[str]:
    """Parse every export invocation and verify the macro's emitted detail pointer."""
    for macro in ("direct", "general"):
        body = source.split(f"macro_rules! {macro} {{", 1)[-1].split("\n}", 1)[0]
        emitted = re.findall(r'pub unsafe extern "C" fn \$name\((.*)\) -> i32 \{', body)
        require(len(emitted) == 1 and emitted[0].endswith(
            ", detail: *mut RmEnergybasicErrorDetail"
        ), f"{macro}: emitted function must end with detail: *mut RmEnergybasicErrorDetail")
    result = []
    for line in source.splitlines():
        if not re.match(r"\w+!\s*\{", line):
            continue
        # This existing private helper emits Rust bodies, not C exports.
        if line.startswith("network_body! { "):
            continue
        if line.startswith((
            "five_export! ",
            "heating_year_export! ",
            "heating_dd_export! ",
            "demand_export! ",
            "split_export! ",
            "rc_export! ",
        )):
            result.extend(x24_export(line))
            continue
        match = parse(EXPORT.pattern, line)
        macro, doc, name, twin, _body, args, output = match.groups()
        require(twin == name + "_f32" and name.startswith("rm_energybasic_"), line)
        require((macro == "direct" and output == "real") or (
            macro == "general" and output is None
        ), line)
        parameters = [arg.strip().split(": ") for arg in args.split(",")]
        require(all(len(arg) == 2 and re.fullmatch(r"\w+", arg[0]) and arg[1] in KINDS
                    for arg in parameters), line)
        if macro == "direct":
            require(all(kind == "real" for _, kind in parameters), line)
            parameters.append(["out", "real_out"])
        result.append(f"/* {doc} */")
        for real, suffix, function in (("double", "", name), ("float", "_f32", twin)):
            params = [KINDS[kind].format(r=real, s=suffix, a=arg) for arg, kind in parameters]
            params.append("rm_energybasic_error_detail *detail")
            result.append(f"int32_t {function}({', '.join(params)});")
    fixed = re.findall(r'\bpub\s+(?:unsafe\s+)?extern\s+"C"\s+fn\s+(\w+)\s*\(', source)
    # The note text function is declared in the optional uncertainty header only.
    fixed = [name for name in fixed if name != "rm_energybasic_note_text"]
    require(len(fixed) == len(FIXED) and set(fixed) == set(FIXED), f"fixed exports: {fixed}")
    result.extend(FIXED[name] for name in fixed)
    return result


def generate(source: str) -> str:
    """Build the complete header without reading any other API definitions."""
    constants = []
    for line in source.splitlines():
        if line.startswith("pub const RM_") and ": usize " not in line:
            match = parse(r"pub const (RM_\w+): (i32|u32) = (\d+);", line)
            name, kind, value = match.groups()
            constants.append(f"#define {name} {value}{'u' if kind == 'u32' else ''}")
    forms = forms_block()
    return "\n".join([
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_ENERGYBASIC_H", "#define RICEMATH_ENERGYBASIC_H",
        "#include <stddef.h>", "#include <stdint.h>", COMMENT,
        "#ifdef __cplusplus", 'extern "C" {', "#endif",
        *constants, *structs(source), forms[0], *exports(source), *forms[1:],
        "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])


def forms_block() -> list[str]:
    """Return the header lines of the `_ratio` and `_i64` forms (tools/gen_capi_forms.py)."""
    path = ROOT / "tools/gen_capi_forms.py"
    spec = importlib.util.spec_from_file_location("gen_capi_forms", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.header_block()


def main() -> None:
    """Write the header, or report staleness without changing it."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    source = (ROOT / "capi/src/lib.rs").read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    content = generate(source)
    target = ROOT / HEADER
    if options.check:
        if not target.exists() or target.read_text(encoding="utf-8") != content:
            message = f"stale: {HEADER}"
            raise SystemExit(message)
    else:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
