# 0126. Two readings of the building note made plain

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away, on Orc-Ting's two 1.1.2 choices (#27575, answered #27577). These are
  readings of rules 39 and 56 as they stood; the text now says them.

## What changed in the spec

- Rule 39, the JSON bullet: `context --format json` is a command asked for JSON, beside `--json` and `-j`, so it gives
  the JSON note and exits 75.
- Rule 39, the first-build bullet: a root whose index no job has finished, while rule 56's sync on it is queued, is a
  queued first build, so its note gives `indexBuild: "queued"` and its `queuePlace`.
- Rule 56: until that sync finishes, an index no job has finished is a first build and gives the building note; one
  made before rule 56 gives `incomplete-index` as before.

## Why

- `context` asks for JSON with `--format json`, not `--json`
  (`crates/cli-nav/src/explore_commands/context/context_cli_command.rs:27`). A program reading it needs the same note
  and exit code as any other JSON command.
- An index no job has finished has write count 0, which rule 39 already called a first build while a build holds it.
  Rule 56's sync on it is that first build, queued; answering `incomplete-index` until it runs would show a build that
  has not happened as a finished index with missing edges.
