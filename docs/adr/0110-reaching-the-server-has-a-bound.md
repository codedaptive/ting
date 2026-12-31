# 0110. Reaching the server has a bound

- Date of the decision: 2026-12-12
- Decided by: Orc-Ting, on Coord-server's order server-first-call-hang (#26326, #26328), where no spec line settled
  it; the designer wrote it into the spec while Bob was away.

## What changed in the spec

- Rule 44: a command or `serve --mcp` that must reach or start the server has a working server within 30 seconds
  (started, hello answered, index opened) or fails with the reason. A job it then waits on is not under this bound.
  A client waiting after the hello fails when the server stops answering its pings.
- Rule 44: a client replaces an older server and does not use a newer one. When it does not use it, or the
  replacement or the hello fails, it names both versions and `ccting daemon --stop`, and fails.

## Why

- On gammaAI the first `ccting changed` with no server running started the server and builder and gave no answer
  for over two minutes (creator #26284). Rule 44 said a command that can neither reach nor start the server fails,
  but nothing said how long to try, so a stuck start looked like a slow one forever.
- 30 seconds covers a cold start, the hello and opening an index. A first build or a catch-up can take longer and has
  its own rules (the call's time bound: rule 36 for `symbol`, rule 55 for every answer that shows source, rule 11 for a
  layer's catch-up), so it is outside this bound. The spec gives the call's time bound no number; this decision does
  not set one.
- A server of another version answered nothing useful and said nothing about why. The message names the versions
  and the command that clears it.
