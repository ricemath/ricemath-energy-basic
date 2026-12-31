"""Tests of tools/bibliography.py on a small sample (standard library only).

Run: python3 -I tests/bibliography/check_bibliography.py
Each test builds a tiny repository in a temporary folder and proves one failure of `--check`.
"""

import importlib
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
bib = importlib.import_module("bibliography")

SRC = "/// Alpha.\npub fn alpha(x: f64) -> f64 { x }\n/// Beta.\npub fn beta(x: f64) -> f64 { x }\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "derived"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\n'
    'refs = [{ work = "w1", locator = "p. 1", read = "direct", role = "formula" }]\n'
)
METHODS = "# M\n\n## alpha\n\nText.\n"


class Sample(unittest.TestCase):
    """One sample repository per test."""

    def setUp(self) -> None:
        """Build the sample repository."""
        self.dir = tempfile.mkdtemp()
        self.root = Path(self.dir)
        self.put("src/lib.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/methods/m.md", METHODS)
        self.put("docs/missing-citations.txt", "")
        self.put("docs/bibliography/first-gaps.txt", "")
        (self.root / "spec").mkdir()
        self.write()

    def tearDown(self) -> None:
        """Remove the sample repository."""
        shutil.rmtree(self.dir)

    def put(self, rel: str, text: str) -> None:
        """Write one file of the sample."""
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def write(self) -> None:
        """Run --write on the sample."""
        assert bib.main(["--write", "--root", self.dir]) == 0

    def faults(self) -> str:
        """Return the faults of the sample as text."""
        return "\n".join(bib.faults_of(self.root))

    def test_sample_is_clean(self) -> None:
        """Test sample is clean."""
        assert self.faults() == ""

    def test_generated_forms_inherit_citations_but_handwritten_forms_need_entries(self) -> None:
        """Given generated and handwritten forms, only generated forms inherit citations."""
        self.put("src/generated/sample.rs", "pub fn alpha_ratio() {}\npub fn alpha_f32() {}\n")
        assert self.faults() == ""
        self.put("src/handwritten.rs", "pub fn beta_ratio() {}\n")
        assert "beta_ratio" in self.faults()
        assert "no entry" in self.faults()

    def test_new_function_without_entry_is_named(self) -> None:
        """Test new function without entry is named."""
        self.put("src/lib.rs", SRC + "/// Gamma.\npub fn gamma(x: f64) -> f64 { x }\n")
        assert "gamma" in self.faults()
        assert "no entry" in self.faults()

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Test gap name not in first gaps fails."""
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        assert "beta is complete" in self.faults()
        self.put("docs/missing-citations.txt", "gone\tx\n")
        assert "gone does not exist" in self.faults()

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        """Test incomplete function must be in gap list."""
        self.put(
            "docs/bibliography/functions.toml",
            FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
        )
        self.write()
        assert "beta: not complete" in self.faults()
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        assert "not in first-gaps.txt" in self.faults()
        self.put("docs/bibliography/first-gaps.txt", "beta\tnot read\n")
        self.write()
        assert self.faults() == ""

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Test complete function in gap list fails."""
        self.put("docs/missing-citations.txt", "alpha\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "alpha\tx\n")
        assert "alpha is complete" in self.faults()

    def test_name_not_in_src_fails(self) -> None:
        """Test name not in src fails."""
        self.put("docs/bibliography/functions.toml", FUNCS + '\n["ghost"]\nkind = "definition"\n')
        assert "ghost" in self.faults()

    def test_ref_names_no_work(self) -> None:
        """Test ref names no work."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace('work = "w1"', 'work = "nope"'))
        assert "names no work" in self.faults()

    def test_via_and_heading_missing(self) -> None:
        """Test via and heading missing."""
        text = FUNCS.replace('read = "direct"', 'read = "via"')
        self.put("docs/bibliography/functions.toml", text)
        assert "needs `via`" in self.faults()
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/methods/m.md", "# M\n")
        assert "add the heading alpha" in self.faults()

    def test_direct_ref_needs_locator(self) -> None:
        """Test direct ref needs locator."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace('"p. 1"', '"missing"'))
        assert "needs a locator" in self.faults()

    def test_written_file_must_match(self) -> None:
        """Test written file must match."""
        self.put("src/lib.rs", SRC)
        assert "src/lib.rs: differs" in self.faults()

    def test_check_writes_the_files_not_in_git(self) -> None:
        """Test check writes works.bib and the page, and does not compare them."""
        self.put("docs/bibliography/works.bib", "hand edit\n")
        (self.root / "docs/pages/bibliography.md").unlink()
        assert "differs" not in self.faults()
        assert "hand edit" not in (self.root / "docs/bibliography/works.bib").read_text()
        assert (self.root / "docs/pages/bibliography.md").is_file()

    def test_spec_read_may_not_exceed_register(self) -> None:
        """Test spec read may not exceed register."""
        self.put(
            "docs/bibliography/functions.toml",
            FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
        )
        self.put("docs/missing-citations.txt", "beta\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\tx\n")
        self.put("spec/s.yaml", 'citations:\n  - source: "x"\n    work: w1\n    read: direct\n')
        assert "says more than the register" in self.faults()

    def test_rustdoc_references_are_written(self) -> None:
        """Test rustdoc references are written."""
        text = (self.root / "src/lib.rs").read_text(encoding="utf-8")
        assert "/// # References" in text
        assert "docs/methods/m.md#alpha" in text


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Sample))
