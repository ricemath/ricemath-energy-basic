"""Check that the npm and C package recipes copy the root licence files and NOTICE.

A wheel is checked by the gate after it is built. The npm package and the C archive are
checked here by their recipes: each must copy LICENSE-MIT, LICENSE-APACHE and NOTICE.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def main() -> int:
    """Return 0 when every recipe names all three files."""
    recipes = {
        "wasm/build-npm.sh": (ROOT / "wasm/build-npm.sh").read_text(encoding="utf-8"),
        "wasm/js/package.json": (ROOT / "wasm/js/package.json").read_text(encoding="utf-8"),
        ".github/workflows/c-release.yml": (ROOT / ".github/workflows/c-release.yml").read_text(
            encoding="utf-8"
        ),
    }
    status = 0
    for path, text in recipes.items():
        for name in FILES:
            if name not in text:
                print(f"check_notice_copies: {path} does not carry {name}")
                status = 1
    return status


if __name__ == "__main__":
    sys.exit(main())
