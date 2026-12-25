# Sources and methods of the public functions

Each public function shows where its method comes from and how it works inside. The statement must be true, so a
gap stays visible until it is closed. The website reads these files.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard,
  report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`,
  `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data were checked and the date, or "no".
  Checked data prove the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the
  plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of
  `{work, locator, read, via, role}`, `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read)
  or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind`: published (a correlation or standard), textbook, derived (this repository derives it), definition (a
  definition or simple helper), algorithm, constants, same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `../methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with
  symbols and units, the steps the code does, the valid range and errors, and the derivation or the source.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.

## Complete

A function is complete when it is: definition or derived, with the definition or a full derivation from stated
starting equations in its section; or another kind with one ref that has a locator and `read` direct or via; or
same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read: "none"` and
`locator: "missing"`.

## Commands

- `python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References`
  part of each rustdoc, the Sources line of each function in `docs/pages/functions.md`, and one README line.
- `python3 -I tools/bibliography.py --check` fails, with the name and what to write, when an entry or a section is
  missing, a complete function is in the gap list, a gap is not in `first-gaps.txt`, a name is not in `src/`, a ref
  names no work, a locator or `via` is missing, a spec `work:` read says more than the register, or a written file
  differs from what `--write` gives.
- `python3 -I tests/bibliography/check_bibliography.py` proves each failure on a small sample.

## Sources rule

Owner decision of 2026-12-25: use only public papers, government publications and open source works under a licence
that fits MIT OR Apache-2.0. A function whose only named source is a paid standard stays in the gap list.
A free paper gives the formula, not the right to copy its text, tables or figures.
