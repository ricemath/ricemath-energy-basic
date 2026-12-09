"""Source scan of python/pyo3/src: no unsafe, no numpy, and the GIL is released in the math."""

import re

from test_package_layout import PYO3_DIR


def test_no_unsafe_no_numpy_gil_released() -> None:
    """Given the Rust source, it has no unsafe, no numpy, and the scalar macro releases the GIL."""
    text = "\n".join(p.read_text(encoding="utf-8") for p in (PYO3_DIR / "src").glob("*.rs"))
    code = re.sub(r"//.*", "", text)
    assert not re.search(r"\bunsafe\b", code)
    assert "numpy" not in (PYO3_DIR / "Cargo.toml").read_text(encoding="utf-8")
    # pyo3 0.30 names `allow_threads` as `detach`; both release the GIL.
    assert code.count("py.detach(") >= 9
    assert "PyBuffer" in code
