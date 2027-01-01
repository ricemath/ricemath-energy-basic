"""Check that the import of the package does not turn the GIL on."""

from gil_probe import agree


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when it is compared, then it is not accepted."""
    assert not agree((False, True), "locked")
    assert not agree((True, False), "locked")
    assert not agree((True, True), "free")
    assert not agree((False, True), "free")
    assert agree((True, True), "locked")
    assert agree((False, False), "free")
