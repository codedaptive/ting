# 0118. Python reach through a run-time global and a path load; Python scripts without an extension are indexed

- Date of the decision: 2026-12-12
- Decided by:
  - Rules 69 and 70: Bob (creator #26759, 16:45), on Orc-Ting's question (#26700) from Coord-resolve (#26699), for
    the asks from Dan's land lane (#26694) and Orc-Dan (#26695).
  - Rule 71: the designer, while Bob was away, on the same question.
  - Rule 16's sentence: the designer, answering Coord-sync (#26688).
  - Rule 46's cut lines: the designer, on Orc-Ting's question (#26719) from parity (#26717).
- Written 2026-12-12 as ADR 0113 with rules 68 to 70; renumbered 2026-12-17 when it joined after 1.0.1 had taken ADR
  0113 and rule 68 (Orc-Ting #27141, parity #27137). The text is unchanged.

## What changed in the spec

- Rule 69 (new): a Python call `<name>.<function>(...)` whose `<name>` the file only declares or never binds, and is
  not a builtin, binds to every module-level function named `<function>` defined in a file named `<function>.py`,
  as the by-name guess binds a lone method (`instance-method`, 0.7), so each edge is marked name-only and
  low-confidence.
- Rule 70 (new): `importlib.util.spec_from_file_location` with a location ending in string pieces naming a `.py` path
  is an import of that file, and the module loaded from it binds as `import <file> as <name>`.
- Rule 71 (new): a file with no extension whose first line is a Python shebang is indexed as Python.
- Rules 69 to 71 are rows in parity's known differences.
- Rule 16: the priority order is among jobs running or ready to run; a job waiting out its retry backoff is ahead of
  nothing.
- Rule 46, `cut-short`: every list that stops at its limit says how to show all in the words 0112 gives `callers`
  and `callees`, with the same split at 100. The several-definitions list's `- … +N more (pass `limit` to widen)`
  becomes `- … +N more; pass limit: M to show all.` Amends 0112.

## Why

- Dan's `land_v55` loads each file as a fresh module and sets `module.host` before it runs; each file declares
  `host: object` and calls its siblings as `host.die(...)`. Its tests load source with `spec_from_file_location`. No
  import or type says where those calls go, so `ccting affected` on Dan answered no tests with `host.<name>`
  unresolved, Jin could not pick tests, and every Dan change reran whole groups (45-minute runs, Bob 16:45).
- The designer first wrote rule 69 to bind every plain function of the name anywhere in the project. Bob's ruling
  narrows the targets to functions in a file of their own name, the one-function-per-file layout Dan uses, so a
  `run` in `jobs.py` is never a target of `host.run()`.
- Several targets (Dan defines `die` in two `die.py` files) are all bound: for reach, a missed target drops a test
  that should run, and every edge is marked, so `callers` still tells the asker it was a guess.
- The receiver condition is narrow: a name the file imports, assigns or takes as a parameter resolves as before.
- Dan's entry point `bin/codeteam-land` has no extension and was never indexed, so nothing it calls had a caller.
  Linguist identifies such files by their interpreter, and rule 46 already counts a file Ting parses as a source file.
- Rule 16: Coord-sync read "lowest priority" as waiting behind a catch-up in retry backoff, which a retry without
  limit would turn into maintenance never running. The order is among runnable work.
- Rule 46: 0112's reason holds for any cut list: the reader needs to see from the answer how to get the rest, and one
  form is one thing to learn and to test. Parity already judges the several-definitions line that way.
