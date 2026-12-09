"""Build the C library with cargo and put it inside the pyrmathenergybasic wheel."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LIBRARY = {
    "darwin": "libricemath_energy_basic_capi.dylib",
    "win32": "ricemath_energy_basic_capi.dll",
}.get(sys.platform, "libricemath_energy_basic_capi.so")


def copy_licences() -> None:
    """Copy the repository licence files next to pyproject.toml for the metadata."""
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        source = ROOT / name
        if source.is_file():
            shutil.copyfile(source, HERE / name)


class BuildWithLibrary(build_py):
    """Run cargo in the repository root and copy the C library into the build copy."""

    def run(self) -> None:
        """Build the package files, then add the release C library under _lib/."""
        super().run()
        # rustup installs cargo in ~/.cargo/bin, which a build PATH may leave out.
        cargo = shutil.which("cargo") or shutil.which("cargo", path=Path.home() / ".cargo/bin")
        if cargo is None:
            message = "cargo is required to build the pyrmathenergybasic wheel"
            raise RuntimeError(message)
        command = [cargo, "build", "--release", "--locked", "-p", "ricemath-energy-basic-capi"]
        subprocess.run(command, cwd=ROOT, check=True)
        target = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / target / "release" if target else ROOT / "target/release"
        library = release / LIBRARY
        if not library.is_file():
            message = f"C library missing after cargo build: {library}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmathenergybasic" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / LIBRARY)


class PlatformDistribution(Distribution):
    """Mark the wheel as platform specific: it holds a native library."""

    def has_ext_modules(self) -> bool:
        """Report a native part so the wheel tag is never -any."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI, only the platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        return ("py3", "none", super().get_tag()[2])


copy_licences()
(ROOT / "target/python-build").mkdir(parents=True, exist_ok=True)
setup(
    # Keep build copies out of python/: a second package copy there confuses linters.
    options={
        "build": {"build_base": str(ROOT / "target/python-build")},
        "egg_info": {"egg_base": str(ROOT / "target/python-build")},
    },
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
)
