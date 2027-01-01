"""Register of the sources and methods of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail, with the name and what to write, on any fault
python3 -I tools/bibliography.py --write   write the generated files from the register

The form of the register is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from collections.abc import Iterator
from pathlib import Path
from typing import Any

Table = dict[str, Any]
ROOT = Path(__file__).resolve().parent.parent
BIB = "docs/bibliography"
NOT_IN_GIT = (f"{BIB}/works.bib", "docs/pages/bibliography.md")
KINDS = ("published", "textbook", "derived", "definition", "algorithm", "constants", "same-as")
WORK_KINDS = ("paper", "book", "standard", "report", "dataset", "web", "code")
READS = ("direct", "via", "none")
ROLES = ("formula", "algorithm", "constants", "range", "see-also")
RANK = {"none": 0, "via": 1, "direct": 2}
WORDS = {
    "direct": "read directly",
    "via": "known only through another work that was read",
    "none": "not read; the formula is not yet traced to this work",
}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?(\w+)")


def _tick(text: str) -> str:
    """Put code identifiers (snake_case words) in backticks for rustdoc."""
    return re.sub(r"\b[a-z0-9]+(?:_[a-z0-9]+)+\b", lambda m: "`" + m.group(0) + "`", text)


def load(root: Path, rel: str) -> Table:
    """Read one TOML file under `root`."""
    with (root / rel).open("rb") as handle:
        return tomllib.load(handle)


def scan(root: Path) -> Table:
    """Map each public function name to (file, line); methods are `Type::method`."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        # Generated number forms inherit the citation of their plain function.
        if rel.startswith(("src/simd/", "src/generated/")):
            continue
        owner = None
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            impl = IMPL_RE.match(line)
            if impl:
                owner = impl.group(1)
            elif line.startswith("}"):
                owner = None
            hit = FN_RE.match(line)
            if hit:
                name = hit.group(2)
                if hit.group(1) and owner:
                    name = f"{owner}::{name}"
                elif hit.group(1):
                    continue
                found.setdefault(name, (rel, number))
    return found


def read_gaps(root: Path, rel: str) -> Table:
    """Read a gap list: name to reason."""
    gaps = {}
    path = root / rel
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    return gaps


def entry_for(funcs: Table, name: str) -> Table | None:
    """Return the register entry of `name`, or None."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", 1)[0] + "::*")
    return None


def has_good_ref(entry: Table) -> bool:
    """Tell whether `entry` has a source that counts."""
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def complete(funcs: Table, name: str, seen: tuple[str, ...] = ()) -> bool:
    """Tell whether the entry of `name` is complete."""
    entry = entry_for(funcs, name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(funcs, entry.get("of", ""), (*seen, name))
    if kind in ("definition", "derived"):
        return bool(entry.get("method"))
    return has_good_ref(entry)


def headings(root: Path, rel: str) -> set[str]:
    """Return the heading anchors of a methods file."""
    path = root / rel
    if not path.exists():
        return set()
    return {
        re.sub(r"[^\w\- ]", "", m.group(1)).strip().lower().replace(" ", "-")
        for m in re.finditer(r"^#+\s+(.+?)\s*$", path.read_text(encoding="utf-8"), re.MULTILINE)
    }


def spec_citations(root: Path) -> Iterator[tuple[str, str, str]]:
    """Yield (file, work key, read) for each spec citation that has a `work:` line."""
    for path in sorted((root / "spec").glob("*.yaml")):
        cite = {}
        for line in path.read_text(encoding="utf-8").splitlines():
            if re.match(r"^\s+- source:", line):
                cite = {}
            elif cite is not None:
                for field in ("work", "read"):
                    hit = re.match(rf"^\s+{field}:\s*(\S+)", line)
                    if hit:
                        cite[field] = hit.group(1)
                        if field == "read" and "work" in cite:
                            yield path.name, cite["work"], cite["read"]


def work_faults(works: Table) -> list[str]:
    """Return the faults of the works table."""
    errors = []
    for key, work in works.items():
        errors.extend(
            f"works.toml [{key}]: add the key {field}"
            for field in ("kind", "authors", "title", "year", "checked")
            if field not in work
        )
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"works.toml [{key}]: kind must be one of {', '.join(WORK_KINDS)}")
    return errors


def ref_faults(name: str, ref: Table, works: Table) -> list[str]:
    """Return the faults of one reference."""
    where = f"functions.toml [{name}]"
    read = ref.get("read")
    checks = [
        (ref.get("work") not in works, f"the ref names no work: {ref.get('work')}"),
        (read not in READS, "read must be direct, via or none"),
        (ref.get("role") not in ROLES, f"role must be one of {', '.join(ROLES)}"),
        (read == "via" and ref.get("via") not in works, "read via needs `via` = the key of a work"),
        (
            read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"),
            f"a {read} ref needs a locator",
        ),
    ]
    return [f"{where}: {msg}" for bad, msg in checks if bad]


def name_faults(name: str, src: Table) -> list[str]:
    """Return the faults of one function name."""
    where = f"functions.toml [{name}]"
    if name.endswith("::*"):
        if not any(n.startswith(name[:-1]) for n in src):
            return [f"{where}: no such type in src/"]
    elif name not in src:
        return [f"{where}: the name does not exist in src/; remove it"]
    return []


def entry_faults(
    root: Path, name: str, entry: Table, tables: tuple[Table, Table, Table]
) -> list[str]:
    """Return the faults of one register entry."""
    works, funcs, src = tables
    where = f"functions.toml [{name}]"
    errors = name_faults(name, src)
    kind = entry.get("kind")
    if kind not in KINDS:
        errors.append(f"{where}: kind must be one of {', '.join(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in funcs and entry.get("of") not in src:
            errors.append(f"{where}: `of` names no function")
        return errors
    method = entry.get("method", "")
    rel, _, anchor = method.partition("#")
    if method and anchor not in headings(root, rel):
        errors.append(f"{where}: add the heading {anchor} to {rel}")
    elif not method and kind in ("definition", "derived"):
        errors.append(f"{where}: write method = docs/methods/<module>.md#<heading>")
    for ref in entry.get("refs", []):
        errors += ref_faults(name, ref, works)
    return errors


def gap_faults(funcs: Table, src: Table, gaps: Table, first: Table) -> list[str]:
    """Return the faults of the missing-citations list."""
    errors = []
    for name in src:
        found = entry_for(funcs, name) is not None
        if not found and name not in gaps:
            errors.append(
                f'{name} ({src[name][0]}): no entry; add ["{name}"] to {BIB}/functions.toml '
                f"or a line `{name}<TAB>reason` to docs/missing-citations.txt"
            )
        elif found and not complete(funcs, name) and name not in gaps:
            errors.append(
                f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
            )
    for name in gaps:
        if name not in src:
            errors.append(f"missing-citations.txt: {name} does not exist in src/; remove the line")
        elif complete(funcs, name):
            errors.append(f"missing-citations.txt: {name} is complete; remove the line")
        if name not in first:
            errors.append(
                f"missing-citations.txt: {name} is not in first-gaps.txt; "
                "the list only gets shorter"
            )
    errors += [
        f"first-gaps.txt: {n} does not exist in src/; remove the line"
        for n in first
        if n not in src
    ]
    return errors


def spec_faults(root: Path, works: Table, funcs: Table) -> list[str]:
    """Return the faults of the spec citations."""
    best = {}
    for entry in funcs.values():
        for ref in entry.get("refs", []):
            best[ref.get("work")] = max(best.get(ref.get("work"), 0), RANK.get(ref.get("read"), 0))
    errors = []
    for spec, key, read in spec_citations(root):
        if key not in works:
            errors.append(f"spec/{spec}: citation work {key} is not in works.toml")
        elif RANK.get(read, 0) > best.get(key, 0):
            errors.append(f"spec/{spec}: read {read} for {key} says more than the register")
    return errors


def faults_of(root: Path) -> list[str]:
    """Return the faults of the register against src/, the gap lists and the generated files."""
    works = load(root, f"{BIB}/works.toml")
    funcs = load(root, f"{BIB}/functions.toml")
    src = scan(root)
    gaps = read_gaps(root, "docs/missing-citations.txt")
    first = read_gaps(root, f"{BIB}/first-gaps.txt")
    errors = work_faults(works)
    for name, entry in funcs.items():
        errors += entry_faults(root, name, entry, (works, funcs, src))
    errors += gap_faults(funcs, src, gaps, first)
    errors += spec_faults(root, works, funcs)
    if errors:
        return errors
    for rel, text in generated(root, works, funcs, src, gaps).items():
        path = root / rel
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if rel in NOT_IN_GIT:
            if old != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        elif old != text:
            errors.append(
                f"{rel}: differs from the register; run python3 -I tools/bibliography.py --write"
            )
    return errors


def author_line(work: Table) -> str:
    """Return the author names of `work` in one line."""
    return "; ".join(work["authors"])


def cite(work: Table) -> str:
    """Return the citation text of `work`."""
    parts = [author_line(work), f"({work['year']})", work["title"]]
    if work.get("container"):
        place = work["container"]
        if work.get("volume"):
            place += f" {work['volume']}"
        if work.get("issue"):
            place += f"({work['issue']})"
        if work.get("pages"):
            place += f", {work['pages']}"
        parts.append(place)
    if work.get("doi"):
        parts.append(f"doi:{work['doi']}")
    return ", ".join(parts)


def bib_text(works: Table) -> str:
    """Return the text of the generated bibliography."""
    kinds = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc"}
    out = []
    for key in sorted(works):
        w = works[key]
        fields = [
            ("author", " and ".join(w["authors"])),
            ("title", w["title"]),
            ("year", str(w["year"])),
            ("journal", w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("publisher", w.get("publisher")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
        ]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v)
        out.append(f"@{kinds.get(w['kind'], 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def users(funcs: Table) -> Table:
    """Map each work key to the functions that use it."""
    used = {}
    for name, entry in sorted(funcs.items()):
        for ref in entry.get("refs", []):
            used.setdefault(ref["work"], []).append((name, ref))
    return used


def page_text(works: Table, funcs: Table) -> str:
    """Return the text of the generated page."""
    used = users(funcs)
    lines = [
        "# Sources",
        "",
        "Each work below is a source that a function of this library names. The read state says",
        "whether the formula was traced to the work. A work that was not read is a gap, and its",
        "functions stay in the list of open gaps.",
        "",
    ]
    for key in sorted(works):
        w = works[key]
        lines += [f"## {key}", "", cite(w), "", f"Publication data checked: {w['checked']}.", ""]
        for name, ref in used.get(key, []):
            lines.append(
                f"- `{name}`: {ref['role']}, {WORDS[ref['read']]}"
                + ("" if ref.get("locator", "missing") == "missing" else f" ({ref['locator']})")
            )
        if not used.get(key):
            lines.append("- No function uses this work yet.")
        lines.append("")
    return "\n".join(lines)


def refs_block(name: str, funcs: Table, works: Table, gaps: Table) -> list[str]:
    """Return the lines of the `# References` part of a function's rustdoc."""
    entry = entry_for(funcs, name)
    if entry is None:
        return []
    lines = ["///", "/// # References", "///"]
    if entry.get("kind") == "same-as":
        lines.append(f"/// - Same method as `{entry['of']}`.")
    else:
        if entry.get("method"):
            lines.append(f"/// - Method: `{entry['method']}`.")
        for ref in entry.get("refs", []):
            w = works[ref["work"]]
            place = "" if ref.get("locator", "missing") == "missing" else f", {ref['locator']}"
            lines.append(
                f"/// - {author_line(w)} ({w['year']}), {w['title']}{place} ({WORDS[ref['read']]})."
            )
        if not entry.get("refs"):
            lines.append(f"/// - Kind: {entry.get('kind')}; no outside source is named.")
    if name in gaps:
        lines.append(f"/// - Open gap: {_tick(gaps[name])}.")
    return lines


def splice_refs(out: list[str], name: str, funcs: Table, works: Table, gaps: Table) -> None:
    """Replace the `# References` part of the doc block that ends `out` (before attributes)."""
    j = len(out)
    while j > 0 and out[j - 1].lstrip().startswith("#["):
        j -= 1
    k = j
    while k > 0 and out[k - 1].startswith("///"):
        k -= 1
    doc = out[k:j]
    for n, d in enumerate(doc):
        if d.strip() == "/// # References":
            doc = doc[: n - 1] if n and doc[n - 1].strip() == "///" else doc[:n]
            break
    if doc:
        out[k:j] = doc + refs_block(name, funcs, works, gaps)


def rewrite_src(text: str, rel: str, src: Table, tables: tuple[Table, Table, Table]) -> str:
    """Return `text` with the `# References` part of each documented function set."""
    funcs, works, gaps = tables
    lines = text.splitlines()
    out = []
    owner = None
    i = 0
    while i < len(lines):
        line = lines[i]
        impl = IMPL_RE.match(line)
        if impl:
            owner = impl.group(1)
        hit = FN_RE.match(line)
        if hit and not line.lstrip().startswith("//"):
            name = hit.group(2)
            if hit.group(1) and owner:
                name = f"{owner}::{name}"
            in_file = src.get(name, (None,))[0] == rel
            if in_file and entry_for(funcs, name) is not None and not hit.group(1):
                splice_refs(out, name, funcs, works, gaps)
        out.append(line)
        i += 1
    return "\n".join(out) + ("\n" if text.endswith("\n") else "")


def sources_line(name: str, funcs: Table, works: Table, gaps: Table) -> str | None:
    """Return the Sources line of one function."""
    entry = entry_for(funcs, name)
    if entry is None:
        return None
    if entry.get("kind") == "same-as":
        return f"**Sources:** same method as [{entry['of']}](#{entry['of']})."
    bits = [
        f"{works[ref['work']]['title']} ({WORDS[ref['read']]})" for ref in entry.get("refs", [])
    ]
    text = "; ".join(bits) if bits else f"{entry.get('kind')} (no outside source is named)"
    tail = f" Open gap: {gaps[name]}." if name in gaps else ""
    return f"**Sources:** {text}.{tail} Method: `{entry.get('method', 'none')}`."


def page_functions(text: str, funcs: Table, works: Table, gaps: Table) -> str:
    """Return `text` with the function sources set."""
    out = []
    current = None
    for line in text.splitlines():
        head = re.match(r"^### (\w+)\s*$", line)
        if head:
            current = head.group(1)
        if line.startswith("**Sources:**"):
            continue
        out.append(line)
        if line.startswith("**Method:**") and current:
            extra = sources_line(current, funcs, works, gaps)
            if extra:
                out.append(extra)
    return "\n".join(out) + "\n"


def generated(root: Path, works: Table, funcs: Table, src: Table, gaps: Table) -> Table:
    """Return the generated files as a map of path to text."""
    files = {
        f"{BIB}/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(works, funcs),
    }
    for rel in sorted({v[0] for v in src.values()}):
        text = (root / rel).read_text(encoding="utf-8")
        new = rewrite_src(text, rel, src, (funcs, works, gaps))
        files[rel] = new
    page = root / "docs/pages/functions.md"
    if page.exists():
        files["docs/pages/functions.md"] = page_functions(
            page.read_text(encoding="utf-8"), funcs, works, gaps
        )
    return files


def main(argv: list[str]) -> int:
    """Run the command line and return the exit code."""
    root = ROOT
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        works = load(root, f"{BIB}/works.toml")
        funcs = load(root, f"{BIB}/functions.toml")
        src = scan(root)
        gaps = read_gaps(root, "docs/missing-citations.txt")
        for rel, text in generated(root, works, funcs, src, gaps).items():
            path = root / rel
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
        return 0
    errors = faults_of(root)
    for error in errors:
        print(f"bibliography: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
