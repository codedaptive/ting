# 0117. Name-only covers every edge kind

- Date of the decision: 2026-12-17
- Decided by: creator (#27019): "an edge with no import behind it is never given to Jin as certain. Mark it
  uncertain, the way Jin already reports 'reached through uncertain edges', or don't make it." Written by the
  designer while Bob is away, who chose marking over dropping.

## What changed in the spec

- Rule 50: the name-only test judges an edge of any kind but `contains` and `exports`, not only a call edge, and a
  `function-ref` binding to a symbol in another file is name-only too. An `imports` edge bound by `exact-match` is
  named as one. `suspects` still lists call edges only, as the fork's does.
- Rule 46: the `name-only` reason says what may be a same-named symbol elsewhere, or one the index does not hold: a
  callee, an imported name, a function passed as a value or a type.

## Why

- Rule 50's test (`is_candidate_edge.rs:12`) returned false for every edge that is not a call. On Dan's index
  (`dan-2x` at `70526d15cc`, write 1), 2,290 cross-file edges of other kinds were bound by name and reached `affected`
  as sure:
  - 1,855 `imports` edges by `exact-match` at 0.9;
  - 399 `references` edges by `function-ref` at 0.8;
  - 36 `instantiates`, `decorates` and `extends` edges by `exact-match` at 0.8 or 0.9.
- Some of them are wrong, and `affected` listed the files that hold them with no `uncertainTests`, so Jin took them as
  sure uses:
  - `lib/dan/runtime/session.py:2`, `from threading import Lock`, bound to the `Lock` in
    `lib/dan/landing/landing/workspace.py`;
  - `v2/tests/test_own_paste_deliver.py:5`, `from dan.testing import scheduler as loop`, bound to a function named
    `loop` in a test file;
  - `lib/dan/adapters/wuji.py:216`, a parameter named `squash`, bound to `squash` in `lib/dan/wujiflow/squashes.py`.
- The marks add to an answer and change no entry, so the edges still match the fork's. Jin already handles a test
  reached only through uncertain edges (SPEC-jin rule 6.6), so marking is enough to meet the ruling.
- The edges creator named (`adapters/proc.py`, `adapters/clock.py`, `fakes/team.py`, `manifest/reader.py`) were
  already marked. They are calls bound by `instance-method` or `exact-match` at 0.65 or 0.7, below rule 50's 0.8, and
  `affected` lists those files in `uncertainTests`. Jin's `init` counted them as uses anyway; that is Jin's to settle,
  not this rule's.
