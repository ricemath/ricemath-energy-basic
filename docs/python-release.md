# Releasing pyrmathenergybasic to PyPI

The wheels workflow (`.github/workflows/wheels.yml`) builds the platform wheels and, on a
`py-v*` tag, publishes them to PyPI with trusted publishing. No token or secret is stored.

## Steps

1. The Python version follows the crate version: `version` in `python/pyproject.toml` must equal `version` in the root `Cargo.toml` (the gate checks this), and the tag must match it exactly. The first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `publish` job checks the version against the tag, then uploads the wheels.

## PyPI trusted publisher (set up once, before the first tag)

The publisher must exist on PyPI before the tag is pushed. Fields:

- PyPI project: `pyrmathenergybasic`
- Owner: `ricemath`
- Repository: `ricemath-energy-basic`
- Workflow: `wheels.yml`
- Environment: `pypi`
