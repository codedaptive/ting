# 0096. Two builder runners: small jobs never wait behind a large cold build

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Orc-Ting's questions (#25913, made urgent in #25915 from Orc-Xiu
  #25914).
- Amends: rule 10 as first written.
- Replaced by 0123 (2026-12-17).

## What changed in the spec

- Rule 10: the builder process runs two runners. The main runner takes cold builds of large roots, then maintenance.
  The second runner takes every sync-class job (open, seed, catch-up, sync, watch-sync) and the cold build of a small
  root: fewer than 1,000 files that version control tracks, counted when the build is queued (a folder outside
  version control is walked up to that bound). One job per root at a time, and no preemption.

## Why

- One runner for the whole machine let a running cold build hold every team's syncs for its whole length, up to
  10 minutes, so "small syncs go ahead of cold builds" held only at lease time.
- Xiu's `ccting init -y` on a fresh tiny repo, with no sibling to copy, waited behind 18 queued cold builds and
  stopped Xiu's landing tests. A small root's cold build takes seconds and belongs beside the syncs.
- Rule 9 asks for one builder process, not one job at a time. Two different roots write two different databases.
- Tracked files, not source files: the server can count them before any parse. 1,000 is the designer's bound, set so
  a small repo's build stays in seconds.
- Large cold builds stay one at a time: each already uses all cores but one.
