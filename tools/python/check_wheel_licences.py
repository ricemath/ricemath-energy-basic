#!/usr/bin/env python3
"""Check that every wheel carries the repository licence texts."""

from __future__ import annotations

import pathlib
import sys
import zipfile


ROOT = pathlib.Path(__file__).resolve().parents[2]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {pathlib.Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(sys.argv[1])
    wheels = sorted(folder.glob("*.whl")) if folder.is_dir() else []
    if not wheels:
        print(f"no wheel files found in {folder}", file=sys.stderr)
        return 1
    expected = {name: normalized((ROOT / name).read_bytes()) for name in LICENCES}
    for wheel_path in wheels:
        try:
            with zipfile.ZipFile(wheel_path) as wheel:
                names = wheel.namelist()
                for name in LICENCES:
                    matches = [
                        item for item in names
                        if item.endswith(f".dist-info/licenses/{name}")
                    ]
                    if len(matches) != 1:
                        raise ValueError(
                            f"must contain exactly one .dist-info/licenses/{name}"
                        )
                    if normalized(wheel.read(matches[0])) != expected[name]:
                        raise ValueError(f"licence differs from repository root: {name}")
        except (OSError, zipfile.BadZipFile, ValueError) as error:
            print(f"{wheel_path}: {error}", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
