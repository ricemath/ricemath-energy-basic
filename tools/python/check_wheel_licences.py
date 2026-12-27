#!/usr/bin/env python3
"""Check that every wheel carries the repository licence texts."""

from __future__ import annotations

import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize common line endings for licence comparison."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def wheel_problem(wheel_path: pathlib.Path, expected: dict[str, bytes]) -> str | None:
    """Return a description when a wheel licence is absent or differs."""
    try:
        with zipfile.ZipFile(wheel_path) as wheel:
            names = wheel.namelist()
            contents = {name: wheel.read(name) for name in names}
    except (OSError, zipfile.BadZipFile) as error:
        return str(error)

    for name in LICENCES:
        matches = [
            item for item in contents
            if item.endswith(f".dist-info/licenses/{name}")
        ]
        if len(matches) != 1:
            return f"must contain exactly one .dist-info/licenses/{name}"
        if normalized(contents[matches[0]]) != expected[name]:
            return f"licence differs from repository root: {name}"
    return None


def main() -> int:
    """Check all wheel archives in the supplied folder."""
    if len(sys.argv) != 2:
        print(f"usage: {pathlib.Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(sys.argv[1])
    wheels = sorted(folder.glob("*.whl")) if folder.is_dir() else []
    if not wheels:
        print(f"no wheel files found in {folder}", file=sys.stderr)
        return 1
    try:
        expected = {name: normalized((ROOT / name).read_bytes()) for name in LICENCES}
    except OSError as error:
        print(f"cannot read repository licence: {error}", file=sys.stderr)
        return 1
    for wheel_path in wheels:
        problem = wheel_problem(wheel_path, expected)
        if problem is not None:
            print(f"{wheel_path}: {problem}", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
