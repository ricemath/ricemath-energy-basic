#!/usr/bin/env python3
"""Check a vendor folder against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file of the folder. A missing,
extra, changed or linked file fails, and the message names the file. The self-test works on
copies below target/.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Return a list of problems (each names a file) for the folder."""
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return ["SNAPSHOT: missing"]
    expected = {}
    with open(snap, encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                expected[parts[2]] = parts[1]
    problems = []
    found = set()
    for base, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                problems.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT":
                found.add(rel)
    for rel in sorted(expected):
        if rel not in found:
            if not os.path.islink(os.path.join(folder, rel)):
                problems.append(f"{rel}: missing")
            continue
        with open(os.path.join(folder, rel), "rb") as handle:
            if hashlib.sha256(handle.read()).hexdigest() != expected[rel]:
                problems.append(f"{rel}: changed")
    for rel in sorted(found - set(expected)):
        problems.append(f"{rel}: extra")
    return problems


def report(folder):
    """Print each problem to stderr; return the exit status."""
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


def self_test():
    """Check the folder, then break copies of it below target/ and expect each failure."""
    work = os.path.join(ROOT, "target", "check_core_snapshot_selftest")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)

    def fresh(name):
        dest = os.path.join(work, name)
        shutil.copytree(DEFAULT, dest)
        return dest

    ok = check(fresh("clean")) == []
    changed = fresh("changed")
    with open(os.path.join(changed, "src", "measured.rs"), "ab") as handle:
        handle.write(b" ")
    ok &= check(changed) == ["src/measured.rs: changed"]
    missing = fresh("missing")
    os.unlink(os.path.join(missing, "src", "dual.rs"))
    ok &= check(missing) == ["src/dual.rs: missing"]
    extra = fresh("extra")
    with open(os.path.join(extra, "src", "new.rs"), "w", encoding="utf-8") as handle:
        handle.write("\n")
    ok &= check(extra) == ["src/new.rs: extra"]
    linked = fresh("linked")
    target = os.path.join(linked, "src", "dual.rs")
    os.unlink(target)
    os.symlink(os.path.join(linked, "src", "lib.rs"), target)
    ok &= any(p.startswith("src/dual.rs") for p in check(linked))
    shutil.rmtree(work, ignore_errors=True)
    print("self-test ok" if ok else "self-test FAILED")
    return 0 if ok else 1


def main(argv):
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    return report(argv[1] if len(argv) > 1 else DEFAULT)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
