"""Write the Kotlin wrapper, the list of missing functions and the function text of the page.

Standard library only. Run `python3 tools/gen_kotlin.py` to write the files and
`python3 tools/gen_kotlin.py --check` to fail when a file differs from the generated text.
The input is the Java package, the two C headers and docs/pages/functions.md.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/energybasic/EnergyBasic.java"
HEADERS = (
    ROOT / "capi/include/ricemath_energybasic.h",
    ROOT / "capi/include/ricemath_energybasic_uncertain.h",
)
FUNCTIONS = ROOT / "docs/pages/functions.md"
LIB_RS = ROOT / "src/lib.rs"
KT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/energybasic/kotlin"
WRAPPER = KT_DIR / "EnergyBasic.kt"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
FORMS_LATER = "the forms of this language come with its own task"
PAGE = ROOT / "kotlin/README.md"
START = "<!-- functions:start -->"
END = "<!-- functions:end -->"
PLAIN = "**In plain words:**"
KEYWORDS = frozenset({
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
    "true", "try", "typealias", "typeof", "val", "var", "when", "while",
})
SIMPLE = {
    "double": "Double", "float": "Float", "int": "Int", "long": "Long", "boolean": "Boolean",
    "void": "Unit", "String": "String", "double[]": "DoubleArray", "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>", "MeasuredResult[]": "Array<MeasuredResult>",
    "EnergyBasicException.Kind": "ErrorKind",
}
HEAD = """// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Thin layer over the Java classes: no calculation and no native call is made here.
// Run `python3 tools/gen_kotlin.py` to write this file again.
@file:Suppress("unused")

package com.ricemath.energybasic.kotlin

import com.ricemath.energybasic.EnergyBasic as JavaEnergyBasic
import com.ricemath.energybasic.EnergyBasicException as JavaEnergyBasicException
import com.ricemath.energybasic.Measured as JavaMeasured
import com.ricemath.energybasic.MeasuredResult as JavaMeasuredResult

/** A measured input: a value with its standard deviation. */
typealias Measured = JavaMeasured

/** One output with its standard deviation, gradient and note. */
typealias MeasuredResult = JavaMeasuredResult

/** The unchecked error that a call throws when the library refuses an input. */
typealias EnergyBasicException = JavaEnergyBasicException

/** The kind of an error, as `error.kind()` gives it. */
typealias ErrorKind = JavaEnergyBasicException.Kind

/**
 * Make a measured input.
 *
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative; 0.0 gives an exact input
 * @return the measured input
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
"""


@dataclass(frozen=True)
class Param:
    """One Java parameter."""

    java_type: str
    name: str


@dataclass(frozen=True)
class Method:
    """One public static Java method."""

    name: str
    ret: str
    params: tuple[Param, ...]
    doc: tuple[str, ...]

    @property
    def kind(self) -> str:
        """Return `u` for measured inputs, `f32` for single precision, else `f64`."""
        types = [p.java_type for p in self.params]
        if "Measured" in types:
            return "u"
        single = any(t in ("float", "float[]") or t.endswith("F32") for t in types)
        return "f32" if single else "f64"


def camel(text: str) -> str:
    """Return a snake_case name in lower camel case."""
    return re.sub(r"_(.)", lambda m: m.group(1).upper(), text)


def norm(name: str) -> str:
    """Return a name without case, `_` and backticks, as tools/check_pages.py does."""
    return name.replace("_", "").replace("`", "").strip().lower().replace("fiveronec", "5r1c")


def split_params(text: str) -> tuple[Param, ...]:
    """Return the parameters of a Java parameter list."""
    found = []
    for part in filter(None, (p.strip() for p in text.split(","))):
        java_type, _, name = part.rpartition(" ")
        found.append(Param(java_type.strip(), name))
    return tuple(found)


def read_doc(lines: list[str], end: int) -> tuple[str, ...]:
    """Return the Javadoc lines above line index `end`, without the comment marks."""
    at = end - 1
    while at >= 0 and "/**" not in lines[at]:
        at -= 1
    block = lines[at:end]
    return tuple(re.sub(r"^\s*(/\*\*|\*/|\*)\s?|\s*\*/\s*$", "", x).strip() for x in block)


def parse_java(text: str) -> tuple[list[Method], list[str]]:
    """Return the public static methods and the record names of the Java class."""
    lines = text.split("\n")
    pattern = re.compile(r"^\s*public static (\S+) (\w+)\(([^)]*)\) \{")
    methods = []
    for number, line in enumerate(lines):
        found = pattern.match(line)
        if found:
            ret, name, params = found.groups()
            methods.append(Method(name, ret, split_params(params), read_doc(lines, number)))
    records = re.findall(r"^\s*public record (\w+)\(", text, re.MULTILINE)
    return methods, records


def kotlin_type(java_type: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java_type in SIMPLE:
        return SIMPLE[java_type]
    return java_type


def doc_lines(method: Method) -> list[str]:
    """Return the KDoc lines of a method."""
    body = [x for x in method.doc if x and x != "/**"]
    text = [x.replace("/**", "").strip() for x in body]
    out = ["/**"]
    out += [f" * {x}" if x else " *" for x in text if x]
    out.append(" */")
    return out


def param_text(param: Param) -> str:
    """Return the Kotlin parameter text, with a default for `corr`."""
    name = f"`{param.name}`" if param.name in KEYWORDS else param.name
    kind = kotlin_type(param.java_type)
    if param.name == "corr" and param.java_type == "double[][]":
        return f"{name}: {kind}? = null"
    return f"{name}: {kind}"


def wrapper_function(method: Method) -> list[str]:
    """Return the Kotlin lines of one wrapper function."""
    params = ", ".join(param_text(p) for p in method.params)
    args = ", ".join(f"`{p.name}`" if p.name in KEYWORDS else p.name for p in method.params)
    ret = kotlin_type(method.ret)
    head = f"fun {method.name}({params}): {ret} ="
    return [*doc_lines(method), head, f"    JavaEnergyBasic.{method.name}({args})", ""]


def wrapper_text(methods: list[Method], records: list[str]) -> str:
    """Return the text of the generated Kotlin file."""
    out = [HEAD.rstrip("\n"), ""]
    for record in records:
        out += [
            f"/** The Java record `EnergyBasic.{record}`; its fields have the C header names. */",
            f"typealias {record} = JavaEnergyBasic.{record}",
            "",
        ]
    for method in methods:
        out += wrapper_function(method)
    return "\n".join(out).rstrip("\n") + "\n"


def header_names() -> list[str]:
    """Return the C function names of the headers, without the library prefix."""
    names: set[str] = set()
    for path in HEADERS:
        names |= set(re.findall(r"rm_energybasic_(\w+)\(", path.read_text(encoding="utf-8")))
    return sorted(names)


def c_to_java(name: str) -> tuple[str, str]:
    """Return the Java method name and the kind of a C function name."""
    for suffix, tail, kind in (
        ("_propagate_f32", "_propagate", "f32"),
        ("_propagate", "_propagate", "f64"),
        ("_f32_u", "", "uf32"),
        ("_u", "", "u"),
        ("_f32", "", "f32"),
    ):
        if name.endswith(suffix):
            return camel(name[: -len(suffix)] + tail), kind
    return camel(name), "f64"


def missing_reason(kind: str) -> str:
    """Return the reason text for a C function that the Java package does not have."""
    if kind in ("f32", "uf32"):
        return "the Java package has no single precision form of this call"
    return "the Java package has no call for this C function"


def tsv_text(methods: list[Method]) -> str:
    """Return the text of the list of C functions that the package does not have."""
    have = {(m.name, m.kind) for m in methods}
    rows = []
    for name in header_names():
        java_name, kind = c_to_java(name)
        if (java_name, kind) not in have:
            reason = FORMS_LATER if name.endswith(("_ratio", "_i64")) else missing_reason(kind)
            rows.append(f"{name}\t{reason}\n")
    return "".join(rows)


def read_blocks() -> dict[str, dict[str, str]]:
    """Return the labelled lines of each `###` block of functions.md, by normal name."""
    text = FUNCTIONS.read_text(encoding="utf-8")
    blocks: dict[str, dict[str, str]] = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, rest = block.partition("\n")
        lines = {}
        for line in rest.split("\n"):
            label = re.match(r"\*\*([^*]+):\*\*", line)
            if label and label.group(1) not in lines:
                lines[label.group(1)] = line.strip()
        lines["head"] = head.strip()
        blocks[norm(head)] = lines
    return blocks


def public_names() -> list[str]:
    """Return the lowercase names that src/lib.rs re-exports."""
    text = LIB_RS.read_text(encoding="utf-8")
    names: set[str] = set()
    for group in re.findall(r"^pub use \w+::\{?([^;]*?)\}?;", text, re.MULTILINE):
        names |= {n.strip() for n in group.split(",") if re.fullmatch(r"[a-z]\w*", n.strip())}
    # Number forms inherit their plain function's language documentation.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    return sorted(names - generated)


def signature(method: Method) -> str:
    """Return the short Kotlin call text of a method."""
    params = ", ".join(param_text(p) for p in method.params)
    return f"`{method.name}({params})` returns `{kotlin_type(method.ret)}`."


def section(head: str, method: Method, block: dict[str, str]) -> list[str]:
    """Return the page lines of one function section."""
    lines = [f"### {head}", "", signature(method), ""]
    if method.kind == "u":
        lines += ["This form takes `Measured` inputs and returns a `MeasuredResult`.", ""]
    for label in (PLAIN.strip("*:").strip(), "Inputs", "Result", "It fails when"):
        if label in block:
            lines.append(block[label])
    return [*lines, ""]


def find_method(methods: list[Method], name: str, kind: str) -> Method | None:
    """Return the method with this name and kind, or None."""
    return next((m for m in methods if m.name == name and m.kind == kind), None)


def section_text(methods: list[Method]) -> tuple[list[str], list[str]]:
    """Return the page sections and the names that have no Kotlin call."""
    blocks = read_blocks()
    heads = [b["head"] for b in blocks.values()]
    known = {norm(h) for h in heads}
    names = heads + [n for n in public_names() if norm(n) not in known]
    out: list[str] = []
    skipped: list[str] = []
    for name in names:
        is_u = name.endswith("_u") and not name.endswith("_propagate")
        java_name = camel(name[:-2] if is_u else name)
        method = find_method(methods, java_name, "u" if is_u else "f64")
        if method is None:
            skipped.append(name)
            continue
        out += section(camel(name), method, blocks.get(norm(name), {}))
    return out, skipped


def form_names(methods: list[Method], name: str) -> str:
    """Return the words for the forms of one function, in the order of the page."""
    words = {"f64": "Double", "f32": "Float", "u": "Measured"}
    kinds = {m.kind for m in methods if m.name == name}
    out = [words[k] for k in ("f64", "f32", "u") if k in kinds]
    if any(m.name == name + "Propagate" for m in methods):
        out.append("Propagate")
    return ", ".join(out)


def inputs_text(first: Method, block: dict[str, str]) -> str:
    """Return the inputs cell: the words of functions.md, or the names of the inputs."""
    if "Inputs" in block:
        return block["Inputs"].replace("**Inputs:** ", "")
    names = ", ".join(f"`{p.name}`" for p in first.params) or "none"
    return f"{names} (in the units that you use for the call)"


def propagate_text(methods: list[Method], name: str) -> str:
    """Return the table words for the Propagate call of a function, or an empty text."""
    method = find_method(methods, name + "Propagate", "f64")
    return f"Propagate call: {signature(method)} " if method else ""


def table_rows(methods: list[Method], blocks: dict[str, dict[str, str]]) -> list[str]:
    """Return the table rows: one for each function, with its forms on the same line."""
    rows = []
    names = sorted({m.name for m in methods if not m.name.endswith("Propagate")})
    for name in names:
        first = find_method(methods, name, "f64") or find_method(methods, name, "f32")
        if first is None:
            continue
        block = blocks.get(norm(name), {})
        result = block.get("Result", "").replace("**Result:** ", "")
        if not result:
            result = f"`{kotlin_type(first.ret)}`, in the unit of the inputs"
        cell = f"| {signature(first)} Forms: {form_names(methods, name)}. "
        cell += propagate_text(methods, name)
        cell += f"| {inputs_text(first, block)} | {result} |"
        rows.append(cell.replace("\n", " "))
    return rows


def page_middle(methods: list[Method]) -> str:
    """Return the generated text between the two page markers."""
    blocks = read_blocks()
    rows = table_rows(methods, blocks)
    head = [
        "| Call and forms | Inputs with units | Result with unit |",
        "| --- | --- | --- |",
    ]
    sections, skipped = section_text(methods)
    out = [*head, *rows, "", *sections]
    if skipped:
        out.append("Not in this language: " + ", ".join(skipped))
    return "\n".join(out).rstrip("\n") + "\n"


def page_text(methods: list[Method]) -> str:
    """Return the page text with the generated part between the markers."""
    page = PAGE.read_text(encoding="utf-8")
    before, _, rest = page.partition(START)
    _, _, after = rest.partition(END)
    return f"{before}{START}\n\n{page_middle(methods)}\n{END}{after}"


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    methods, records = parse_java(JAVA.read_text(encoding="utf-8"))
    files = {WRAPPER: wrapper_text(methods, records), TSV: tsv_text(methods)}
    if START in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = page_text(methods)
    return files


def main() -> int:
    """Write the files, or with `--check` compare them. Return the exit code."""
    check = "--check" in sys.argv[1:]
    bad = 0
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if check and old != text:
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs from the generated text")
            bad = 1
        elif not check and old != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
