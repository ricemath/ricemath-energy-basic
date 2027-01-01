"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

A step of tools/gate.sh starts at a line `step "..."`; the first words of its title name its
language. Exit code 3 means that the whole gate must run: a changed file is not known, or git or
the shell reports an error.
"""

import asyncio
import os
import re
import shlex
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
WHOLE = 3
# Language: the start of its step titles, its folders, and the names of its pages and tools.
LANGUAGES = {
    "wasm": (r"WebAssembly|wasm", ("wasm/",), ("wasm",)),
    "excel": (r"Excel(?! XLL)", ("excel/",), ("excel",)),
    "xll": (r"XLL|Excel XLL", ("excel-xll/", "xll/"), ("excel-xll", "excel_xll", "xll")),
    "sheets": (r"Google Sheets", ("sheets/",), ("sheets",)),
    "libreoffice": (r"LibreOffice", ("libreoffice/",), ("libreoffice",)),
    "python": (r"Python|Notebook", ("python/", "notebooks/"), ("python", "notebook")),
    "go": (r"Go", ("go/",), ("go",)),
    "ada": (r"Ada", ("ada/",), ("ada",)),
    "r": (r"R|R package", ("r/",), ("r",)),
    "perl": (r"Perl", ("perl/",), ("perl",)),
    "java": (r"Java(?!Script)", ("java/",), ("java",)),
    "kotlin": (r"Kotlin", ("kotlin/",), ("kotlin",)),
    "csharp": (r"C#", ("csharp/",), ("csharp",)),
    "vb": (r"Visual Basic", ("vb/",), ("vb",)),
    "fortran": (r"Fortran", ("fortran/",), ("fortran",)),
    "cobol": (r"COBOL", ("cobol/",), ("cobol",)),
    "matlab": (r"MATLAB", ("matlab/",), ("matlab",)),
    "php": (r"PHP", ("php/",), ("php",)),
    "swift": (r"Swift", ("swift/",), ("swift",)),
}
# The steps of the key use what the steps of the value make or test.
NEEDS = {
    "excel": ("wasm",),
    "sheets": ("wasm",),
    "xll": ("excel",),
    "kotlin": ("java",),
    "vb": ("csharp",),
}
# Slow steps that a change of languages only does not need.
CORE = re.compile(
    r"(cargo (test|clippy|doc)|SIMD|no_std|ARM64|Microcontroller|(crate|crates\.io) package)\b"
)
NEUTRAL = ("CHANGELOG.d/", "PROVENANCE.d/", "CHANGELOG.md", "AGENTS.md", "README.md")
STEP = re.compile(r'^step "([^"]*)"')
PATH = re.compile(r"^(export )?PATH=", re.MULTILINE)
SETUP = re.compile(
    r"\s*(#.*|export( \w+)+|mkdir -p .*|\w+\(\) \{.*\}|"
    r'if \[ -d "\$HOME/[^"\n]+" \]; then|fi)?$'
)
END = re.compile(r"^(# A step of a task|for \w+ in tools/gate\.d/|printf '\\nGATE GREEN)")


def support_owner(name: str) -> str | None:
    """Return the language named by a gate part, a gap list or a lint configuration."""
    leaf = name.rsplit("/", 1)[-1]
    aliases = {"golangci.yml": "go", "tsconfig.lint.json": "wasm"}
    if leaf in aliases and name.startswith("tools/lint/"):
        return aliases[leaf]
    candidates = [
        (len(stem), lang)
        for lang, (_, _, stems) in LANGUAGES.items()
        for stem in stems
        if re.search(rf"(?:^|[._-]){re.escape(stem)}(?:[._-]|$)", leaf)
    ]
    return max(candidates)[1] if candidates else None


def owner(name: str) -> str | None:
    """Return the language of a changed file, "" for a neutral file and None otherwise."""
    if name.startswith("tests/"):
        return "rust"
    for lang, (_, folders, stems) in LANGUAGES.items():
        if name.startswith(folders):
            return lang
        for stem in stems:
            own = rf"(docs/{stem}\.md|docs/{stem}/.+|tools/{stem}/.+|tools/gen_{stem}\.\w+)"
            if re.fullmatch(own, name):
                return lang
    if name.startswith(("tools/gate.d/", "tools/language_gaps/", "tools/lint/")):
        return support_owner(name)
    if name.startswith(NEUTRAL) or name.startswith("docs/"):
        return ""
    return None


def kept(changed: list[str]) -> set[str] | None:
    """Return the languages whose steps run, or None for the whole gate."""
    owners = [owner(name) for name in changed]
    if not changed or None in owners:
        return None
    langs = {str(x) for x in owners if x}
    for _ in NEEDS:
        langs |= {use for lang in langs for use in NEEDS.get(lang, ())}
    return langs


def language(title: str) -> str | None:
    """Return the language of a step title; a title that names two languages belongs to none."""
    if title in {"Python: package name prefix is pyrmath", "Python lint v1"}:
        return None
    found = [
        k for k, (words, _, _) in LANGUAGES.items() if re.match(rf"(?:{words})(?![\w+#])", title)
    ]
    listed = re.match(r"[^:(]*(,| and )[^:(]*:", title) and not title.startswith(
        "MATLAB and Octave"
    )
    return found[0] if len(found) == 1 and not listed else None


def sections(text: str) -> list[tuple[str, str]]:
    """Return (title, lines) for the start, for each step and for the end of the gate."""
    out = [("", "")]
    for line in text.splitlines(keepends=True):
        match = STEP.match(line)
        if match:
            out.append((match[1], ""))
        elif len(out) > 1 and out[-1][0] and END.match(line):
            out.append(("", ""))
        out[-1] = (out[-1][0], out[-1][1] + line)
    # A title inside an `if` or another block that is still open is not the start of a step.
    whole = [out[0]]
    for title, body in out[1:]:
        if valid(whole[-1][1]):
            whole.append((title, body))
        else:
            whole[-1] = (whole[-1][0], whole[-1][1] + body)
    return [part for title, body in whole for part in split_setup(title, body)]


def setup_line(line: str) -> bool:
    """Recognize setup without treating an environment-prefixed test as an assignment."""
    if SETUP.fullmatch(line.rstrip()):
        return True
    try:
        words = shlex.split(line, comments=True)
    except ValueError:
        return False
    if words[:1] == ["export"]:
        words = words[1:]
    return bool(words) and all(re.match(r"[A-Za-z_]\w*=", word) for word in words)


def split_setup(title: str, body: str) -> list[tuple[str, str]]:
    """Return the step and, as a part with no title, the lines at its end that only set names."""
    lines = body.splitlines(keepends=True)
    at = len(lines)
    while at > 1 and setup_line(lines[at - 1]):
        at -= 1
    step, setup = "".join(lines[:at]), "".join(lines[at:])
    if title and setup.strip() and valid(step) and valid(setup):
        return [(title, step), ("", setup)]
    return [(title, body)]


def names(body: str) -> set[str]:
    """Return the variables and functions that the lines set."""
    variables = re.findall(r"^\s*(?:export\s+)?([A-Za-z_]\w*)\+?=", body, re.MULTILINE)
    functions = re.findall(r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\)", body, re.MULTILINE)
    return {*variables, *functions}


def uses(later: str, name: str) -> bool:
    """Tell whether the later lines use the name before they set it again."""
    use = re.search(
        rf"\$\{{?{name}\b|(?:^|[;&|(!]|\b(?:if|then|do|else)\b)\s*{name}(?![\w=+(-])",
        later,
        re.MULTILINE,
    )
    again = re.search(rf"^\s*(?:export\s+)?{name}(?:=|\s*\(\)).*$", later, re.MULTILINE)
    return bool(use and not (again and again.end() < use.start()))


def folders(body: str) -> set[str]:
    """Return the build folders that the lines name, for example target/wasm."""
    named = set(re.findall(r"\btarget/([\w.-]+)", body)) - {"release", "debug"}
    return named | set(re.findall(r"--target[ =]([\w.-]+)", body))


def shorten(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Return the gate without the steps that are not needed, and the titles of these steps."""
    # Expand task parts only in the review copy, preserving their subshell boundary.
    loop = re.compile(r"^for part in tools/gate\.d/.*?^done$", re.MULTILINE | re.DOTALL)
    if loop.search(text):
        bodies = []
        for part in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh")):
            lang = owner(part.relative_to(ROOT).as_posix())
            if lang is None or lang in langs:
                body, _ = shorten(part.read_text(), langs)
                bodies.append(f"(\n{body}\n)\n")
        # Insert after section selection so each part remains one subshell.
        text = loop.sub("GATE_SCOPE_PARTS", text)
    else:
        bodies = []
    parts = sections(text)
    out = {
        i
        for i, (title, _) in enumerate(parts)
        if title
        and (language(title) not in {None, *langs} or ("rust" not in langs and CORE.match(title)))
    }
    # The setup lines before a step belong to it.
    out |= {i for i, (title, _) in enumerate(parts) if i and not title and i + 1 in out}
    # A program of a later step can need a change of PATH, and no text shows that.
    out -= {i for i in out if PATH.search(parts[i][1])}
    # A step that sets a name or fills a build folder for a later step stays in the gate.
    for i in reversed(range(len(parts))):
        later = "".join(body for k, (_, body) in enumerate(parts) if k > i and k not in out)
        body = parts[i][1]
        shared = folders(body) & folders(later)
        if i in out and (shared or any(uses(later, name) for name in names(body))):
            out.remove(i)
    short = "".join(body for i, (_, body) in enumerate(parts) if i not in out)
    short = short.replace("GATE_SCOPE_PARTS", "".join(bodies))
    # The repository lint regression check stays; lint only the selected bindings.
    lint = " ".join(
        sorted(
            "excel-xll" if lang == "xll" else lang
            for lang in langs - {"rust", "python", "sheets", "libreoffice"}
        )
    )
    short = short.replace("sh tools/lint.sh --all", f"sh tools/lint.sh {lint}" if lint else ":")
    return short.replace("GATE GREEN", "GATE GREEN (SCOPED)"), [
        parts[i][0] for i in sorted(out) if parts[i][0]
    ]


async def _run(program: str, *args: str, text: str = "") -> tuple[int, str]:
    """Run a program with a text as its input; return its exit code and its output."""
    pipe = asyncio.subprocess.PIPE
    done = await asyncio.create_subprocess_exec(
        program, *args, cwd=ROOT, stdin=pipe, stdout=pipe, stderr=asyncio.subprocess.DEVNULL
    )
    out, _ = await done.communicate(text.encode())
    return done.returncode or 0, out.decode()


def changed_files(base: str) -> list[str]:
    """Return the changed files of base...HEAD; an empty list gives the whole gate."""
    if not re.fullmatch(r"[0-9a-f]{40}", base):
        return []
    code, out = asyncio.run(_run("git", "diff", "--name-only", f"{base}...HEAD"))
    return [] if code else out.splitlines()


def valid(text: str) -> bool:
    """Tell whether the shell can read the text."""
    return asyncio.run(_run("bash", "-n", text=text))[0] == 0


def check_owners() -> list[str]:
    """Check ownership for every binding and its support files."""
    errors = []
    for lang, (_, paths, stems) in LANGUAGES.items():
        paths_to_check = (
            f"{paths[0]}example",
            f"tools/gate.d/42-{stems[0]}.sh",
            f"tools/language_gaps/{stems[0]}.txt",
            f"tools/lint/{stems[0]}.toml",
        )
        errors.extend(
            f"{path}: wrong owner, wanted {lang}" for path in paths_to_check if owner(path) != lang
        )
    return errors


def check_selection(text: str, lang: str, selected: set[str]) -> list[str]:
    """Check that a real review gate retains prerequisites and repository checks only."""
    errors = []
    short, left_out = shorten(text, selected)
    if not valid(short):
        errors.append(f"{lang}: the shell cannot read the shorter gate")
    if any(language(title) in selected for title in left_out):
        errors.append(f"{lang}: its own step or prerequisite is left out")
    for line in short.splitlines():
        match = STEP.match(line)
        if match and language(match[1]) not in {None, *selected}:
            errors.append(f"{lang}: unrelated language step remains: {match[1]}")
    repository_checks = (
        "user pages: plain words, Languages line, footer (standard-library check)",
        "Python: package name prefix is pyrmath",
        "Python lint v1",
        "Language parity: the tool tests itself, then checks the languages and the C library",
        "Language lint: selection and failure regression tests",
    )
    errors.extend(
        f"{lang}: repository check is left out: {title}"
        for title in repository_checks
        if f'step "{title}"' not in short
    )
    if "wasm" not in selected and "node wasm/tests/number-forms.mjs" in short:
        errors.append(f"{lang}: unrelated wasm gate part remains")
    if "sh tools/lint.sh --all" in short:
        errors.append(f"{lang}: unrelated language linters remain")
    if "GATE GREEN (SCOPED)" not in short:
        errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    return errors


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = [
        f"{files}: wrong languages (wanted {want}, got {kept(files)})"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["capi/src/lib.rs"], None),
            (["unknown/file"], None),
            (["tools/gate.d/42-shared.sh"], None),
            (["tools/lint/clang-tidy.yaml"], None),
            (["php/a.php", "unknown/file"], None),
            ([], None),
            (["CHANGELOG.md"], set()),
            (["AGENTS.md", "README.md", "docs/guide.md"], set()),
            (["tests/daily.rs"], {"rust"}),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
            (["tools/gate.d/42-php.sh"], {"php"}),
            (["tools/language_gaps/go.txt"], {"go"}),
            (["tools/lint/golangci.yml"], {"go"}),
            (["tools/lint/php.ini"], {"php"}),
            (["docs/php.md"], {"php"}),
            (["kotlin/Test.kt"], {"kotlin", "java"}),
            (["excel/src/main.ts"], {"excel", "wasm"}),
            (["excel-xll/src/xll.c"], {"xll", "excel", "wasm"}),
            (["vb/Example.vb"], {"vb", "csharp"}),
            (["notebooks/example.ipynb"], {"python"}),
            (["php/a.php", "tests/daily.rs"], {"php", "rust"}),
        )
        if kept(files) != want
    ]
    sample = (
        'step "repository check"\necho repository\n'
        'step "cargo test"\necho rust\n'
        'step "PHP tests"\necho php\n'
        'step "Go tests"\necho go\n'
        "printf '\\nGATE GREEN\\n'\n"
    )
    for files, expected in (
        (["php/test.php"], {"repository check", "PHP tests"}),
        (["tests/daily.rs"], {"repository check", "cargo test"}),
        (["README.md"], {"repository check"}),
    ):
        selected = kept(files)
        if selected is None:
            errors.append(f"{files}: unexpectedly selects the whole gate")
            continue
        short, _ = shorten(sample, selected)
        got = {title for title, _ in sections(short) if title}
        if got != expected:
            errors.append(f"{files}: wrong steps: {got}, wanted {expected}")
    errors.extend(check_owners())
    for lang in [*LANGUAGES, "rust", ""]:
        selected = kept([f"{LANGUAGES[lang][1][0]}example"]) if lang in LANGUAGES else {lang} - {""}
        if selected is None:
            errors.append(f"{lang}: unexpectedly selects the whole gate")
            continue
        errors.extend(check_selection(text, lang, selected))
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


def main() -> int:
    """Write the shorter gate."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    langs = kept(changed_files(os.environ.get("SKYBUILD_REVIEW_BASE", "")))
    if langs is None or len(sys.argv) != 2:
        return WHOLE
    short, left_out = shorten(GATE.read_text(), langs)
    if not left_out or not valid(short):
        return WHOLE
    Path(sys.argv[1]).write_text(short)
    print("\n".join(f"STEP {re.sub(r'[^A-Za-z0-9]+', '-', t)[:70]} skipped 0" for t in left_out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
