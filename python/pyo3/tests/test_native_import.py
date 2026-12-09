"""The built module imports and has an abi3 tag."""

from test_package_layout import built, run_python


def test_native_module_imports_abi3() -> None:
    """Given the built wheel, the import succeeds and the library has an abi3 tag."""
    assert "-abi3-" in built()["wheel"].name
    libraries = list((built()["site"] / "pyrmathenergybasic").glob("_native_pyo3*"))
    assert len(libraries) == 1
    assert ".abi3." in libraries[0].name
    result = run_python(built()["site"], "import pyrmathenergybasic._native_pyo3")
    assert result.returncode == 0, result.stderr
