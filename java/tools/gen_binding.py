"""Generate typed Java wrappers from this repository's C header; no external input."""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "java/src/main/java/com/ricemath/energybasic"
HEADER = (ROOT / "capi/include/ricemath_energybasic.h").read_text()


def camel(name: str) -> str:
    """Translate a C identifier to lower camel case."""
    return re.sub(r"_([a-z0-9])", lambda m: m[1].upper(), name)


def record_name(ctype: str) -> str:
    """Translate a C struct name to a Java record name."""
    name = camel(ctype.removeprefix("rm_energybasic_"))
    return name[0].upper() + name[1:]


Parameter = tuple[bool, str, bool, str, int]
Signature = list[tuple[str, str]]
Output = tuple[str, str, str]

STRUCTS = {
    ctype: re.findall(r"(double|float) (\w+);", fields)
    for ctype, fields in re.findall(r"typedef struct (rm_energybasic_\w+) \{ (.*?) \}", HEADER)
    if "error_detail" not in ctype
}


def parameters(text: str) -> list[Parameter]:
    """Parse the header's parameter declarations in argument order."""
    parsed = []
    for declaration in text.split(", "):
        match = re.fullmatch(r"(const )?(\w+) (\*?)(\w+)(?:\[(\d+)\])?", declaration)
        if not match:
            raise ValueError(declaration)
        const, ctype, pointer, name, width = match.groups()
        parsed.append((bool(const), ctype, bool(pointer or width), name, int(width or 0)))
    return parsed


def documentation(description: str, signature: Signature, *, result: bool = False) -> list[str]:
    """Render complete parameter and result documentation without repeated prose."""
    tags = [f"     * @param {name} the {name} input" for _, name in signature]
    if result:
        tags.append("     * @return the calculation result")
    return ["    /** " + description, *tags[:-1], tags[-1] + " */"]


def record(ctype: str, fields: Signature) -> list[str]:
    """Render a documented record in C field order."""
    signature = [(kind, camel(name)) for kind, name in fields]
    return [
        *documentation("C record in header field order.", signature),
        f"    public record {record_name(ctype)}("
        + ", ".join(kind + " " + name for kind, name in signature)
        + ") {}",
    ]


@dataclass
class Binding:
    """Accumulate one function's signature and ordered native operations."""

    name: str
    signature: Signature = field(default_factory=list)
    setup: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    layouts: list[str] = field(default_factory=list)
    finish: list[str] = field(default_factory=list)
    outputs: list[Output] = field(default_factory=list)

    @property
    def base(self) -> str:
        """Return the shared overload name."""
        return self.name.removesuffix("_f32")

    @property
    def num(self) -> str:
        """Return the Java precision type."""
        return "float" if self.name.endswith("_f32") else "double"

    @property
    def layout(self) -> str:
        """Return the native precision layout."""
        return "ValueLayout.JAVA_" + self.num.upper()

    @property
    def size(self) -> int:
        """Return the native precision width."""
        return 4 if self.num == "float" else 8

    @property
    def network(self) -> bool:
        """Identify functions with an inferred network size."""
        return self.base.startswith("rc_network_")

    def scalar(self, ctype: str, name: str) -> None:
        """Add a scalar argument and its ABI layout."""
        kind = {"int32_t": "int", "size_t": "long"}.get(ctype, ctype)
        self.signature.append((kind, name))
        if ctype == "size_t":
            self.setup.append(
                f'if ({name} < 0) throw new IllegalArgumentException("{name} '
                'must not be negative");'
            )
        self.args.append(name)
        self.layouts.append(
            {"int": "ValueLayout.JAVA_INT", "long": "NativeAccess.SIZE_T"}.get(kind, self.layout)
        )

    def struct(self, ctype: str, name: str, *, const: bool) -> None:
        """Marshal a struct input or collect a struct result."""
        fields = STRUCTS[ctype]
        if const:
            self.signature.append((record_name(ctype), name))
            values = ", ".join(name + "." + camel(n) + "()" for _, n in fields)
            self.setup.append(
                f"MemorySegment {name}Memory = NativeAccess.array(arena, "
                f"new {self.num}[] {{{values}}});"
            )
        else:
            self.allocate(name, len(fields))
            values = ", ".join(
                f"{name}Memory.get({self.layout}, {k * self.size})" for k in range(len(fields))
            )
            self.outputs.append((record_name(ctype), f"new {record_name(ctype)}({values})", name))
        self.args.append(name + "Memory")

    def allocate(self, name: str, count: int = 1) -> None:
        """Allocate native result storage inside the call arena."""
        self.setup.append(
            f"MemorySegment {name}Memory = arena.allocate({self.size * count}, {self.size});"
        )

    def buffer(self, name: str, width: int, *, const: bool, sized: bool) -> None:
        """Validate array shapes and marshal an input or output buffer."""
        self.signature.append((self.num + "[]", name))
        record_width = {"leaks": 3, "days": 2, "months": 2}.get(name, 1)
        if name == "out" and self.base == "two_node_simulate":
            record_width = 2
        if width:
            self.setup.append(f'NativeAccess.minimum({name}.length, {width}, "{name}");')
        if self.network:
            need = "n * n" if name == "g" else "n"
            self.setup.append(f'NativeAccess.minimum({name}.length, {need}, "{name}");')
        if record_width > 1:
            self.setup.append(f'NativeAccess.multiple({name}.length, {record_width}, "{name}");')
        self.setup.append(f"MemorySegment {name}Memory = NativeAccess.array(arena, {name});")
        self.args.append(name + "Memory")
        if sized:
            self.args.append(f"(long) ({name}.length / {record_width})")
            self.layouts.append("NativeAccess.SIZE_T")
        if not const:
            self.finish.append(f"NativeAccess.copy({name}Memory, {name});")

    def pointer(self, param: Parameter, *, sized: bool) -> None:
        """Dispatch pointer marshalling by the header type and shape."""
        const, ctype, _, original, width = param
        name = camel(original)
        self.layouts.append("ValueLayout.ADDRESS")
        if ctype in STRUCTS:
            self.struct(ctype, name, const=const)
        elif sized or width or const or self.network:
            self.buffer(name, width, const=const, sized=sized)
        else:
            self.allocate(name)
            self.args.append(name + "Memory")
            self.outputs.append((self.num, f"{name}Memory.get({self.layout}, 0)", name))

    def collect(self, params: list[Parameter]) -> None:
        """Walk declarations in C argument order, consuming slice lengths."""
        if self.network:
            self.setup.extend(
                [
                    'if (capacitance.length < 1 || capacitance.length > 8) '
                    'throw new IllegalArgumentException("network size must be 1 to 8");',
                    "int n = capacitance.length;",
                ]
            )
        index = 0
        while index < len(params):
            param = params[index]
            index += 1
            _const, ctype, pointer, original, _ = param
            name = camel(original)
            if original == "detail":
                self.args.append("detail")
                self.layouts.append("ValueLayout.ADDRESS")
            elif self.network and original == "n":
                self.args.append("(long) n")
                self.layouts.append("NativeAccess.SIZE_T")
            elif not pointer:
                self.scalar(ctype, name)
            else:
                sized = index < len(params) and params[index][1] == "size_t"
                index += int(sized)
                self.pointer(param, sized=sized)

    def result(self) -> tuple[list[str], str, str | None]:
        """Choose a scalar, record or void return without changing output order."""
        if len(self.outputs) > 1:
            suffix = "F32" if self.num == "float" else "Result"
            name = record_name("rm_energybasic_" + self.base) + suffix
            fields = [(kind, name) for kind, _, name in self.outputs]
            declaration = record("rm_energybasic_" + name, fields)
            expression = "new " + name + "(" + ", ".join(expr for _, expr, _ in self.outputs) + ")"
            return declaration, name, expression
        if self.outputs:
            kind, expression, _ = self.outputs[0]
            return [], kind, expression
        return [], "void", None

    def render(self, params: list[Parameter]) -> list[str]:
        """Render a typed method, sharing the common scalar-only call path."""
        self.collect(params)
        declarations, result_type, expression = self.result()
        lines = declarations + documentation(
            f"Calls the C {self.base} calculation in caller units.",
            self.signature,
            result=bool(expression),
        )
        signature = ", ".join(kind + " " + name for kind, name in self.signature)
        lines.append(f"    public static {result_type} {camel(self.base)}({signature}) {{")
        if self.simple(params):
            arguments = ", ".join(name for _, name in self.signature)
            lines.append(
                f'        return NativeAccess.{self.num}Result("{self.name}", {arguments});'
            )
        else:
            lines.extend(self.body(expression))
        return [*lines, "    }"]

    def simple(self, params: list[Parameter]) -> bool:
        """Recognize numeric inputs followed by one numeric output and detail."""
        return (
            all(not pointer for _, _, pointer, _, _ in params[:-2])
            and params[-2][1:3] == (self.num, True)
            and not params[-2][4]
            and not self.setup[:-1]
            and len(self.outputs) == 1
        )

    def body(self, expression: str | None) -> list[str]:
        """Render array and record calls with partial output copy-back."""
        lines = ["        try (Arena arena = Arena.ofConfined()) {"]
        lines.extend("            " + statement for statement in self.setup)
        lines.append("            MemorySegment detail = arena.allocate(208, 8);")
        lines.append(
            f'            int code = NativeAccess.call("{self.name}", new MemoryLayout[] {{'
            + ", ".join(self.layouts)
            + "}, "
            + ", ".join(self.args)
            + ");"
        )
        lines.extend("            " + statement for statement in self.finish)
        lines.append("            if (code != 0) throw new EnergyBasicException(detail);")
        if expression:
            lines.append("            return " + expression + ";")
        return [*lines, "        }"]


def generate() -> str:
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
        lines.extend(record(ctype, fields))
    for name, params in re.findall(
        r"^int32_t rm_energybasic_(\w+)\((.*?)\);", HEADER, re.MULTILINE
    ):
        if name != "error_kind":
            lines.extend(Binding(name).render(parameters(params)))
    lines.extend(
        [
            "    /** Return the library version.\n     * @return the version text */",
            '    public static String version() { return NativeAccess.textCall("version"); }',
            "    /** Decode an error code.\n     * @param code C detail code\n"
            "     * @return the error kind */",
            '    public static EnergyBasicException.Kind errorKind(int code) { return '
            'EnergyBasicException.Kind.fromCode(NativeAccess.call("error_kind", '
            'new MemoryLayout[] {ValueLayout.JAVA_INT}, code)); }',
            "    /** Decode an error name.\n     * @param code C detail code\n"
            "     * @return the error name */",
            '    public static String errorKindName(int code) { return '
            'NativeAccess.textCall("error_kind_name", code); }',
            "}",
        ]
    )
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    text = generate()
    path = OUT / "EnergyBasic.java"
    if "--check" in sys.argv:
        if path.read_text() != text:
            message = "Java binding is stale"
            raise SystemExit(message)
    else:
        path.write_text(text)
