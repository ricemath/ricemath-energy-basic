"""Register of the sources and methods of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail, with the name and what to write, on any fault
python3 -I tools/bibliography.py --write   write the generated files from the register

The form of the register is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIB = "docs/bibliography"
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
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?(\w+)")
def _tick(text) -> str:

def _tick(text):
    """Put code identifiers (snake_case words) in backticks for rustdoc."""
    return re.sub(r"\b[a-z0-9]+(?:_[a-z0-9]+)+\b", lambda m: "`" + m.group(0) + "`", text)


def load(root, rel):
    with open(root / rel, "rb") as handle:
        return tomllib.load(handle)


def scan(root):
    """Map each public function name to (file, line); methods are `Type::method`."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith("src/simd/"):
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


def read_gaps(root, rel):
    gaps = {}
    path = root / rel
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    return gaps


def entry_for(funcs, name):
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::")[0] + "::*")
    return None


def has_good_ref(entry):
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in entry.get("refs", [])
    )


def complete(funcs, name, seen=()):
    entry = entry_for(funcs, name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(funcs, entry.get("of", ""), seen + (name,))
    if kind in ("definition", "derived"):
        return bool(entry.get("method"))
    return has_good_ref(entry)


def headings(root, rel):
    path = root / rel
    if not path.exists():
        return set()
    return {
        re.sub(r"[^\w\- ]", "", m.group(1)).strip().lower().replace(" ", "-")
        for m in re.finditer(r"^#+\s+(.+?)\s*$", path.read_text(encoding="utf-8"), re.MULTILINE)
    }


def spec_citations(root):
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


def work_faults(works):
    errors = []
    for key, work in works.items():
        for field in ("kind", "authors", "title", "year", "checked"):
            if field not in work:
                errors.append(f"works.toml [{key}]: add the key {field}")
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"works.toml [{key}]: kind must be one of {', '.join(WORK_KINDS)}")
    return errors


def ref_faults(name, ref, works):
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


def name_faults(name, src):
    where = f"functions.toml [{name}]"
    if name.endswith("::*"):
        if not any(n.startswith(name[:-1]) for n in src):
            return [f"{where}: no such type in src/"]
    elif name not in src:
        return [f"{where}: the name does not exist in src/; remove it"]
    return []


def entry_faults(root, name, entry, works, funcs, src):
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


def gap_faults(funcs, src, gaps, first):
    errors = []
    for name in src:
        found = entry_for(funcs, name) is not None
        if not found and name not in gaps:
            errors.append(
                f"{name} ({src[name][0]}): no entry; add [\"{name}\"] to {BIB}/functions.toml "
                f"or a line `{name}<TAB>reason` to docs/missing-citations.txt"
            )
        elif found and not complete(funcs, name) and name not in gaps:
            errors.append(f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt")
    for name in gaps:
        if name not in src:
            errors.append(f"missing-citations.txt: {name} does not exist in src/; remove the line")
        elif complete(funcs, name):
            errors.append(f"missing-citations.txt: {name} is complete; remove the line")
        if name not in first:
            errors.append(f"missing-citations.txt: {name} is not in first-gaps.txt; the list only gets shorter")
    errors += [f"first-gaps.txt: {n} does not exist in src/; remove the line" for n in first if n not in src]
    return errors


def spec_faults(root, works, funcs):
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


def faults_of(root):
    """Return the faults of the register against src/, the gap lists and the generated files."""
    works = load(root, f"{BIB}/works.toml")
    funcs = load(root, f"{BIB}/functions.toml")
    src = scan(root)
    gaps = read_gaps(root, "docs/missing-citations.txt")
    first = read_gaps(root, f"{BIB}/first-gaps.txt")
    errors = work_faults(works)
    for name, entry in funcs.items():
        errors += entry_faults(root, name, entry, works, funcs, src)
    errors += gap_faults(funcs, src, gaps, first)
    errors += spec_faults(root, works, funcs)
    if errors:
        return errors
    for rel, text in generated(root, works, funcs, src, gaps).items():
        path = root / rel
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{rel}: differs from the register; run python3 -I tools/bibliography.py --write")
    return errors


def author_line(work):
    return "; ".join(work["authors"])


def cite(work):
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


def bib_text(works):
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


def users(funcs):
    used = {}
    for name, entry in sorted(funcs.items()):
        for ref in entry.get("refs", []):
            used.setdefault(ref["work"], []).append((name, ref))
    return used


def page_text(works, funcs):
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


def refs_block(name, funcs, works, gaps):
    """Return the lines of the `# References` part of a function's rustdoc."""
    entry = entry_for(funcs, name)
    if entry is None:
        return []
    lines = ["///", "/// # References", "///"]
    if entry.get("kind") == "same-as":
        lines.append(f"/// - Same method as [`{entry['of']}`].")
    else:
        if entry.get("method"):
            lines.append(f"/// - Method: `{entry['method']}`.")
        for ref in entry.get("refs", []):
            w = works[ref["work"]]
            place = "" if ref.get("locator", "missing") == "missing" else f", {ref['locator']}"
            lines.append(f"/// - {author_line(w)} ({w['year']}), {w['title']}{place} ({WORDS[ref['read']]}).")
        if not entry.get("refs"):
            lines.append(f"/// - Kind: {entry.get('kind')}; no outside source is named.")
    if name in gaps:
        lines.append(f"/// - Open gap: {_tick(gaps[name])}.")
    return lines


def splice_refs(out, name, funcs, works, gaps):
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


def rewrite_src(text, rel, src, funcs, works, gaps):
    """Return `text` with the `# References` part of each documented function set from the register."""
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
            if src.get(name, (None,))[0] == rel and entry_for(funcs, name) is not None and not hit.group(1):
                splice_refs(out, name, funcs, works, gaps)
        out.append(line)
        i += 1
    return "\n".join(out) + ("\n" if text.endswith("\n") else "")


def sources_line(name, funcs, works, gaps):
    entry = entry_for(funcs, name)
    if entry is None:
        return None
    if entry.get("kind") == "same-as":
        return f"**Sources:** same method as [{entry['of']}](#{entry['of']})."
    bits = [f"{works[ref['work']]['title']} ({WORDS[ref['read']]})" for ref in entry.get("refs", [])]
    text = "; ".join(bits) if bits else f"{entry.get('kind')} (no outside source is named)"
    tail = f" Open gap: {gaps[name]}." if name in gaps else ""
    return f"**Sources:** {text}.{tail} Method: `{entry.get('method', 'none')}`."


def page_functions(text, funcs, works, gaps):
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


def readme_text(text, works, funcs, src, gaps):
    complete_n = sum(1 for n in src if complete(funcs, n))
    line = (
        f"{BEGIN}\nSources and methods: {complete_n} of {len(src)} public functions have a complete "
        f"source or derivation; {len(gaps)} are open gaps. See "
        "[docs/bibliography/README.md](docs/bibliography/README.md) and "
        "[docs/pages/bibliography.md](docs/pages/bibliography.md).\n" + END
    )
    if BEGIN in text:
        return re.sub(re.escape(BEGIN) + ".*?" + re.escape(END), lambda _: line, text, flags=re.DOTALL)
    marker = "\n## Install"
    return text.replace(marker, "\n" + line + "\n" + marker, 1)


def generated(root, works, funcs, src, gaps):
    files = {
        f"{BIB}/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(works, funcs),
    }
    for rel in sorted({v[0] for v in src.values()}):
        text = (root / rel).read_text(encoding="utf-8")
        new = rewrite_src(text, rel, src, funcs, works, gaps)
        files[rel] = new
    page = root / "docs/pages/functions.md"
    if page.exists():
        files["docs/pages/functions.md"] = page_functions(page.read_text(encoding="utf-8"), funcs, works, gaps)
    readme = root / "README.md"
    if readme.exists():
        files["README.md"] = readme_text(readme.read_text(encoding="utf-8"), works, funcs, src, gaps)
    return files


def main(argv):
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
