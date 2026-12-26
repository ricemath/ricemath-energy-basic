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
    '["beta"]\nkind = "published"\nrefs = [{ work = "w1", locator = "p. 1", read = "direct", role = "formula" }]\n'
)
METHODS = "# M\n\n## alpha\n\nText.\n"


class Sample(unittest.TestCase):
    def setUp(self):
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

    def tearDown(self):
        shutil.rmtree(self.dir)

    def put(self, rel, text):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def write(self):
        self.assertEqual(bib.main(["--write", "--root", self.dir]), 0)

    def faults(self):
        return "\n".join(bib.faults_of(self.root))

    def test_sample_is_clean(self):
        self.assertEqual(self.faults(), "")

    def test_new_function_without_entry_is_named(self):
        self.put("src/lib.rs", SRC + "/// Gamma.\npub fn gamma(x: f64) -> f64 { x }\n")
        self.assertIn("gamma", self.faults())
        self.assertIn("no entry", self.faults())

    def test_gap_name_not_in_first_gaps_fails(self):
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        self.assertIn("beta is complete", self.faults())
        self.put("docs/missing-citations.txt", "gone\tx\n")
        self.assertIn("gone does not exist", self.faults())

    def test_incomplete_function_must_be_in_gap_list(self):
        self.put(
            "docs/bibliography/functions.toml",
            FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
        )
        self.write()
        self.assertIn("beta: not complete", self.faults())
        self.put("docs/missing-citations.txt", "beta\tnot read\n")
        self.assertIn("not in first-gaps.txt", self.faults())
        self.put("docs/bibliography/first-gaps.txt", "beta\tnot read\n")
        self.write()
        self.assertEqual(self.faults(), "")

    def test_complete_function_in_gap_list_fails(self):
        self.put("docs/missing-citations.txt", "alpha\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "alpha\tx\n")
        self.assertIn("alpha is complete", self.faults())

    def test_name_not_in_src_fails(self):
        self.put("docs/bibliography/functions.toml", FUNCS + '\n["ghost"]\nkind = "definition"\n')
        self.assertIn("ghost", self.faults())

    def test_ref_names_no_work(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('work = "w1"', 'work = "nope"'))
        self.assertIn("names no work", self.faults())

    def test_via_and_heading_missing(self):
        text = FUNCS.replace('read = "direct"', 'read = "via"')
        self.put("docs/bibliography/functions.toml", text)
        self.assertIn("needs `via`", self.faults())
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/methods/m.md", "# M\n")
        self.assertIn("add the heading alpha", self.faults())

    def test_direct_ref_needs_locator(self):
        self.put("docs/bibliography/functions.toml", FUNCS.replace('"p. 1"', '"missing"'))
        self.assertIn("needs a locator", self.faults())

    def test_written_file_must_match(self):
        self.put("docs/bibliography/works.bib", "hand edit\n")
        self.assertIn("works.bib: differs", self.faults())

    def test_spec_read_may_not_exceed_register(self):
        self.put(
            "docs/bibliography/functions.toml",
            FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 1"', '"missing"'),
        )
        self.put("docs/missing-citations.txt", "beta\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "beta\tx\n")
        self.put("spec/s.yaml", 'citations:\n  - source: "x"\n    work: w1\n    read: direct\n')
        self.assertIn("says more than the register", self.faults())

    def test_rustdoc_references_are_written(self):
        text = (self.root / "src/lib.rs").read_text(encoding="utf-8")
        self.assertIn("/// # References", text)
        self.assertIn("docs/methods/m.md#alpha", text)


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Sample))
