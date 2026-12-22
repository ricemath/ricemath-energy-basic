"""Generate typed Java wrappers from this repository's C header; no external input."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "java/src/main/java/com/ricemath/energybasic"
HEADER = (ROOT / "capi/include/ricemath_energybasic.h").read_text()


def camel(name):
    """Translate a C identifier to lower camel case."""
    return re.sub(r"_([a-z0-9])", lambda m: m[1].upper(), name)


def record_name(ctype):
    """Translate a C struct name to a Java record name."""
    name = camel(ctype.removeprefix("rm_energybasic_"))
    return name[0].upper() + name[1:]


STRUCTS = {}
for ctype, fields in re.findall(
    r"typedef struct (rm_energybasic_\w+) \{ (.*?) \}", HEADER
):
    if "error_detail" not in ctype:
        STRUCTS[ctype] = re.findall(r"(double|float) (\w+);", fields)


def generate():
    """Return the Java class, including every fallible C function."""
    lines = [
        "package com.ricemath.energybasic;",
        "",
        "import java.lang.foreign.*;",
        "",
        "/** Building energy calculations. Keep one consistent set of units in each call.",
        " * Arrays use the C header's flat record order; output buffers are updated in place.",
        " * Every call owns a confined arena and releases it before returning.",
        " */",
        "public final class EnergyBasic {",
        "    private EnergyBasic() {}",
    ]
    for ctype, fields in STRUCTS.items():
        name = record_name(ctype)
        lines += ["    /** C record in header field order."]
        lines += [
            f"     * @param {camel(n)} the {n.replace('_', ' ')} value in caller units"
            for _, n in fields
        ]
        lines += [
            "     */",
            f"    public record {name}("
            + ", ".join(t + " " + camel(n) for t, n in fields)
            + ") {}",
        ]
    for name, params in re.findall(
        r"^int32_t rm_energybasic_(\w+)\((.*?)\);", HEADER, re.MULTILINE
    ):
        if name == "error_kind":
            continue
        single = name.endswith("_f32")
        base = name.removesuffix("_f32")
        num = "float" if single else "double"
        layout = "ValueLayout.JAVA_FLOAT" if single else "ValueLayout.JAVA_DOUBLE"
        size = 4 if single else 8
        ps = []
        for p in params.split(", "):
            m = re.fullmatch(r"(const )?(\w+) (\*?)(\w+)(?:\[(\d+)\])?", p)
            if not m:
                raise ValueError(p)
            const, ct, ptr, pn, width = m.groups()
            ps.append((bool(const), ct, bool(ptr or width), pn, int(width or 0)))
        signature, setup, args, layouts, finish, outputs = [], [], [], [], [], []
        network = base.startswith("rc_network_")
        if network:
            setup += [
                'if (capacitance.length < 1 || capacitance.length > 8) throw new IllegalArgumentException("network size must be 1 to 8");',
                "int n = capacitance.length;",
                'NativeAccess.minimum(gOut.length, n, "gOut");',
                'NativeAccess.minimum(g.length, n * n, "g");',
            ]
        i = 0
        while i < len(ps):
            const, ct, ptr, pn, width = ps[i]
            jn = camel(pn)
            i += 1
            if pn == "detail":
                args.append("detail")
                layouts.append("ValueLayout.ADDRESS")
                continue
            if network and pn == "n":
                args.append("(long) n")
                layouts.append("NativeAccess.SIZE_T")
                continue
            if not ptr:
                jt = "int" if ct == "int32_t" else "long" if ct == "size_t" else ct
                signature.append((jt, jn))
                if ct == "size_t":
                    setup.append(
                        f'if ({jn} < 0) throw new IllegalArgumentException("{jn} must not be negative");'
                    )
                args.append(jn)
                layouts.append(
                    "ValueLayout.JAVA_INT"
                    if jt == "int"
                    else "NativeAccess.SIZE_T"
                    if jt == "long"
                    else layout
                )
                continue
            layouts.append("ValueLayout.ADDRESS")
            if ct in STRUCTS:
                fields = STRUCTS[ct]
                if const:
                    signature.append((record_name(ct), jn))
                    setup.append(
                        f"MemorySegment {jn}Memory = NativeAccess.array(arena, new {num}[] {{"
                        + ", ".join(jn + "." + camel(n) + "()" for _, n in fields)
                        + "});"
                    )
                else:
                    setup.append(
                        f"MemorySegment {jn}Memory = arena.allocate({size * len(fields)}, {size});"
                    )
                    outputs.append(
                        (
                            record_name(ct),
                            "new "
                            + record_name(ct)
                            + "("
                            + ", ".join(
                                f"{jn}Memory.get({layout}, {k * size})"
                                for k in range(len(fields))
                            )
                            + ")",
                            jn,
                        )
                    )
                args.append(jn + "Memory")
                continue
            sized = i < len(ps) and ps[i][1] == "size_t"
            if sized:
                i += 1
            is_buffer = sized or width or const or network
            if is_buffer:
                signature.append((num + "[]", jn))
                record_width = (
                    3
                    if pn == "leaks"
                    else 2
                    if pn in ("days", "months")
                    or (pn == "out" and base == "two_node_simulate")
                    else 1
                )
                if width:
                    setup.append(f'NativeAccess.minimum({jn}.length, {width}, "{jn}");')
                if network:
                    need = "n * n" if pn == "g" else "n"
                    setup.append(f'NativeAccess.minimum({jn}.length, {need}, "{jn}");')
                if record_width > 1:
                    setup.append(
                        f'NativeAccess.multiple({jn}.length, {record_width}, "{jn}");'
                    )
                setup.append(
                    f"MemorySegment {jn}Memory = NativeAccess.array(arena, {jn});"
                )
                args.append(jn + "Memory")
                if sized:
                    args.append(f"(long) ({jn}.length / {record_width})")
                    layouts.append("NativeAccess.SIZE_T")
                if not const:
                    finish.append(f"NativeAccess.copy({jn}Memory, {jn});")
            else:
                setup.append(
                    f"MemorySegment {jn}Memory = arena.allocate({size}, {size});"
                )
                args.append(jn + "Memory")
                outputs.append((num, f"{jn}Memory.get({layout}, 0)", jn))
        # Return a record for independent scalar outputs; preserve array results as buffers.
        if len(outputs) > 1:
            rn = record_name("rm_energybasic_" + base) + ("F32" if single else "Result")
            lines += (
                ["    /** Calculation results."]
                + [
                    f"     * @param {n} the {n} result in caller units"
                    for _, _, n in outputs
                ]
                + ["     */"]
            )
            lines += [
                f"    public record {rn}("
                + ", ".join(t + " " + n for t, _, n in outputs)
                + ") {}"
            ]
            ret = rn
            result = "new " + rn + "(" + ", ".join(expr for _, expr, _ in outputs) + ")"
        elif outputs:
            ret, result, _ = outputs[0]
        else:
            ret, result = "void", None
        lines += [
            f"    /** Calls the C {base} calculation in caller units.",
            "     * See the Java user page for inputs, units and result.",
        ]
        lines += [f"     * @param {n} the {n} input" for _, n in signature]
        if result:
            lines.append("     * @return the calculation result")
        lines += [
            "     * @throws EnergyBasicException if the C library rejects the call",
            "     */",
        ]
        lines += [
            f"    public static {ret} {camel(base)}("
            + ", ".join(t + " " + n for t, n in signature)
            + ") {",
            "        try (Arena arena = Arena.ofConfined()) {",
        ]
        lines += ["            " + s for s in setup]
        lines += [
            "            MemorySegment detail = arena.allocate(208, 8);",
            f'            int code = NativeAccess.call("{name}", new MemoryLayout[] {{'
            + ", ".join(layouts)
            + "}, "
            + ", ".join(args)
            + ");",
        ]
        lines += ["            " + s for s in finish]
        lines += ["            if (code != 0) throw new EnergyBasicException(detail);"]
        if result:
            lines.append("            return " + result + ";")
        lines += ["        }", "    }"]
    lines += [
        "    /** Return the library version.\n     * @return the version text\n     */",
        '    public static String version() { return NativeAccess.textCall("version"); }',
        "    /** Decode an error code.\n     * @param code C detail code\n     * @return the error kind\n     */",
        '    public static EnergyBasicException.Kind errorKind(int code) { return EnergyBasicException.Kind.fromCode(NativeAccess.call("error_kind", new MemoryLayout[] {ValueLayout.JAVA_INT}, code)); }',
        "    /** Decode an error name.\n     * @param code C detail code\n     * @return the error name\n     */",
        '    public static String errorKindName(int code) { return NativeAccess.textCall("error_kind_name", code); }',
        "}",
    ]
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    text = generate()
    path = OUT / "EnergyBasic.java"
    if "--check" in sys.argv:
        if path.read_text() != text:
            raise SystemExit("Java binding is stale")
    else:
        path.write_text(text)
