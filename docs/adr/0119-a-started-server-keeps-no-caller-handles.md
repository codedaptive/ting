# 0119. A server a command starts keeps none of the caller's handles

- Date of the decision: 2026-12-12
- Decided by: Orc-Ting (#26757), on Orc-Xiu's report (#26645) and Coord-server (#26755); written in by the designer
  while Bob was away.
- Written 2026-12-12 as ADR 0114; renumbered 2026-12-17 when it joined after 1.0.2 had taken ADR 0114 (Orc-Ting
  #27141). The text is unchanged.

## What changed in the spec

- Rule 44, new bullet: a command that starts the server ends without leaving it any of the caller's handles, so a
  caller reading through a pipe sees end-of-file when the command ends.

## Why

- On Windows, a piped `ccting init -y` that started the server never reached end-of-file: the detached server
  inherited the caller's pipe handles and held them open after the command ended, so Xiu's piped calls hung. The
  server must outlive the command; the caller's pipe must not.
