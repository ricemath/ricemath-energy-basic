"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt has the functions that this language does not have yet: a comment
line, then one function name on each line. The file name is the language. A language with no gap
has no file. This list only becomes shorter: --write takes lines away, changes only the files of the
languages whose list changes, removes a file whose list is empty, and makes the folder when there
is none.
--root DIR checks another tree (the tests use it).
--exports compares the header with the names in the compiled C library.
"""

import re
import sys
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
OLD_GAPS = "tools/language_gaps.txt"
HEAD = (
    "# Functions of the C header that this language does not have yet. "
    "Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def gap_errors(folder: Path) -> list[str]:
    """Return the errors of the gap folder: an old list file or a file that no language has."""
    fix = (
        "run `python3 -I tools/check_language_functions.py --write` "
        "after you take the base version"
    )
    out = []
    if (folder.parent / Path(OLD_GAPS).name).exists():
        out.append(
            f"{OLD_GAPS} must not exist: the lists are in {GAPS}/LANGUAGE.txt; "
            f"{fix}, or `git rm` it"
        )
    if folder.is_dir():
        out += [
            f"{GAPS}/{p.name}: the file name is not a language; {fix}"
            for p in sorted(folder.iterdir())
            if p.stem not in LANGUAGES or p.suffix != ".txt"
        ]
    return out


def read_gaps(folder: Path) -> set[tuple[str, str]]:
    """Return the list of functions that are not written yet: (language, function)."""
    found: set[tuple[str, str]] = set()
    if not folder.is_dir():
        return found
    for path in sorted(folder.glob("*.txt")):
        if path.stem not in LANGUAGES:
            continue
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                found.add((path.stem, line.strip()))
    return found


def write_gaps(folder: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Write the gap files; a list that exists only becomes shorter."""
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    old = read_gaps(folder)
    if folder.is_dir():
        now &= old
    folder.mkdir(parents=True, exist_ok=True)
    for language in sorted(LANGUAGES):
        before = {n for x, n in old if x == language}
        after = {n for x, n in now if x == language}
        path = folder / f"{language}.txt"
        if after == before and (path.is_file() or not after):
            continue
        if after:
            path.write_text(HEAD + "".join(f"{n}\n" for n in sorted(after)), encoding="utf-8")
        else:
            path.unlink(missing_ok=True)


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def dynamic_names(library: str) -> set[str]:
    """Return the defined `rm_` names in the dynamic symbols of a 64-bit little-endian ELF file."""
    data = Path(library).read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit(f"{library}: not a 64-bit little-endian ELF file")
    shoff, shentsize, shnum = (
        int.from_bytes(data[o : o + n], "little") for o, n in ((0x28, 8), (0x3A, 2), (0x3C, 2))
    )
    sections = []
    for i in range(shnum):
        head = data[shoff + i * shentsize : shoff + (i + 1) * shentsize]
        kind, offset, size, link = (
            int.from_bytes(head[o : o + n], "little")
            for o, n in ((4, 4), (0x18, 8), (0x20, 8), (0x28, 4))
        )
        sections.append((kind, offset, size, link))
    found: set[str] = set()
    for kind, offset, size, link in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        _, str_offset, _, _ = sections[link]
        for at in range(offset, offset + size, 24):
            name_at = int.from_bytes(data[at : at + 4], "little")
            defined = int.from_bytes(data[at + 6 : at + 8], "little") != 0
            end = data.index(b"\0", str_offset + name_at)
            name = data[str_offset + name_at : end].decode("ascii", "replace")
            if defined and name.startswith("rm_"):
                found.add(name)
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = dynamic_names(library)
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    args = sys.argv[1:]
    root = ROOT
    if args[:1] == ["--root"] and len(args) >= 2:
        root, args = Path(args[1]).resolve(), args[2:]
    all_names, rows, gap_file = functions(root), exceptions(root), root / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(root, x) for x in LANGUAGES if (root / x).is_dir()}
    mode = args[0] if args else ""
    if mode == "--exports":
        errors = exports(root, args[1])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = gap_errors(gap_file) + check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
