# 0113. A test file declares itself and its level

- Date of the decision: 2026-12-15
- Decided by: Bob, in the Jin design discussion of that day: one comment line in a test file says "this file
  implements a test"; Ting records it when it sees it and requires nothing.
- Status: implemented for Jin. Rule 66's comment output remains unbuilt.

## What changed in the spec

- New rule 68: a file whose leading comments hold the line `codechi:test <level>` is a test file, and `<level>` is
  the level it declares. Ting records both when it parses the file, in the pass it already makes.
- Rule 58: "its file is a test file" is true for a declared file whatever its path. A file with no declaration is
  judged by its path, as before.
- New answer `ccting tests`: every test file the index holds, with its level and whether the file declared it or
  the path rule found it. `--level <word>` keeps one level.
- Rules 48 and 49: `affected` gives each listed test's declared level and takes `--level <word>`.
- `impact` marks each entry that lies in a test file, so the radius in product code and the radius in test code can
  be read apart.
- Rule 66: the declaration line is a `directive`, so a comment strip keeps it.

## Why

- Ting decides today whether a file is a test from its path and name (`crates/shared/src/is_test_path.rs`). That is
  a guess, and `orphans`, `references`, `reachable` and `affected` all rest on it. A file that says what it is
  removes the guess from those answers.
- A level cannot be guessed from a path at all. Ting's own tests carry it in their names (`zut_`, `zit_`), which no
  tool reads. Written once in the file, it gives a list of every test at a level and an `affected` answer for one
  level.
- Product code and test code are two graphs with different questions: what a change breaks, and which tests reach a
  change. Knowing for certain which files are tests lets Ting answer each apart.
- Ting already reads and parses every file, comments included, so this adds no file read.
- Ting gains this for its own answers and would want it with no other tool installed. It requires the line of
  nobody. A tool above Ting may refuse to run a test file that lacks one; that is that tool's rule, not Ting's.

## Choices made in the text

- The line is `codechi:test <level>`, written in the language's own comment form (`// codechi:test zut`,
  `# codechi:test zit`). The name is the family's, not Ting's or Jin's, since more than one tool reads it.
- The level is a word to Ting: lowercase letters, digits and hyphens. Ting stores it and compares it, and does not
  know which words exist or what order they have. Ting knows no zones (ADR 0101), and it knows no test levels.
- The declaration is for a whole file. A file is a test file or it is not.
- A declaration wins over the path rule. A file the path rule calls a test, with no declaration, is still a test
  file and is listed as found by its path.

## Implementation notes

- Ting checks the leading comments in the text already passed to the file-record builder. It accepts a complete
  line comment or a one-line block comment. It skips ordinary block headers without looking for declarations
  inside them. Nested blocks and language-specific prologues other than a shebang may stop the scan early.
- Schema 10 adds a nullable `files.test_level`. Existing rows have no level. Run `ccting index .` once on
  an older project to parse unchanged files too.
- `tests --json` returns `tests` entries with `path`, `level` (null for a path match), and `source`.
  Text uses the same order, separated by tabs, with an empty level for a path match.
- `affected` keeps its path list and adds `testLevels` keyed by path when any listed test declares a level.
  Filtering happens after the walk. Quiet output stays paths only. The existing explicit `--filter` glob
  still chooses which files count for that walk.
- To preserve answers on repositories without declarations, `impact` adds marks only when the index has
  a declaration. Then both declared and path-matched entries carry `[test]` in text and `"isTest": true` in JSON.

## Against the fork

- The fork has no declaration. On a repository with no such line every answer is the fork's, so parity is
  untouched. With the line, a declared file outside the fork's path conventions is a test where the fork says it is
  not. This is a deliberate difference, for parity's list of known differences.

## Not in this ADR

- Whether a use reaches another unit through its public surface or around it. Rule 67 (`ccting interface`,
  accepted, not built) lists the uses other units make of each public item; uses of items that are not public are a
  separate decision.
- Tests written inside a product file.
