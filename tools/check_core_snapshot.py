"""Check a vendor folder against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file of the folder. A missing,
extra, changed or linked file fails, and the message names the file. The self-test works on
copies below target/.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def _expected(snap: Path) -> dict[str, str]:
    """Map each path of the SNAPSHOT file to its sha256."""
    result = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            result[parts[2]] = parts[1]
    return result


def _scan(folder: Path, problems: list[str]) -> set[str]:
    """Return the regular files below folder; add each link to problems."""
    found = set()
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            problems.append(f"{rel}: is a link")
        elif full.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    return found


def check(folder: str | Path) -> list[str]:
    """Return a list of problems (each names a file) for the folder."""
    folder = Path(folder)
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return ["SNAPSHOT: missing"]
    expected = _expected(snap)
    problems = []
    found = _scan(folder, problems)
    for rel in sorted(expected):
        if rel in found:
            if hashlib.sha256((folder / rel).read_bytes()).hexdigest() != expected[rel]:
                problems.append(f"{rel}: changed")
        elif not (folder / rel).is_symlink():
            problems.append(f"{rel}: missing")
    problems.extend(f"{rel}: extra" for rel in sorted(found - set(expected)))
    return problems


def report(folder: str | Path) -> int:
    """Print each problem to stderr; return the exit status."""
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


def self_test() -> int:
    """Check the folder, then break copies of it below target/ and expect each failure."""
    work = ROOT / "target" / "check_core_snapshot_selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)

    def fresh(name: str) -> Path:
        dest = work / name
        shutil.copytree(DEFAULT, dest)
        return dest

    ok = check(fresh("clean")) == []
    changed = fresh("changed")
    with (changed / "src" / "measured.rs").open("ab") as handle:
        handle.write(b" ")
    ok &= check(changed) == ["src/measured.rs: changed"]
    missing = fresh("missing")
    Path(missing, "src", "dual.rs").unlink()
    ok &= check(missing) == ["src/dual.rs: missing"]
    extra = fresh("extra")
    with (extra / "src" / "new.rs").open("w", encoding="utf-8") as handle:
        handle.write("\n")
    ok &= check(extra) == ["src/new.rs: extra"]
    linked = fresh("linked")
    target = linked / "src" / "dual.rs"
    target.unlink()
    target.symlink_to(linked / "src" / "lib.rs")
    ok &= any(p.startswith("src/dual.rs") for p in check(linked))
    shutil.rmtree(work, ignore_errors=True)
    print("self-test ok" if ok else "self-test FAILED")
    return 0 if ok else 1


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    return report(argv[1] if len(argv) > 1 else DEFAULT)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
