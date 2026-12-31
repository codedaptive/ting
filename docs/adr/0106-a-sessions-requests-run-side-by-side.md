# 0106. One session's requests run side by side

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Coord-server's question (#26051) on Orc-Ting's order
  server-session-concurrency (#26042).

## What changed in the spec

- Rule 20: one session's requests run side by side over every transport (HTTP, the server's socket, `serve --mcp`'s
  stdio and its relay). Each reply goes out when ready, matched by its JSON-RPC id; `initialize` is answered before
  later requests are taken, notifications keep their order, and progress lines precede their own reply.
- No lock on a session's state is held while an answer is built. `explore` reads its session history at the start and
  records its emission at the end; overlapping answers may build on the same history.
- The tokens-saved credit stays exact: checking and recording a session's credited files is one step.

## Why

- The spec had no concurrency rule. Stdio and the socket answered one request at a time, in order, and `explore`
  held the session's lock through its whole answer, so one agent's parallel calls ran one after another.
- JSON-RPC and MCP allow replies out of order, and the fork's transport answers each request as its handler finishes.
  An agent that sends calls in parallel expects them to run in parallel.
- `explore`'s history only shapes how much source an answer repeats. Two overlapping answers built on the same
  history are each a correct answer; at worst they both show some source in full. Holding the lock to stop that
  turned every parallel call into a queue.
- The credit is different: rule 25 promises a file is credited once per session, and that is a count the record
  keeps, so its check and record stay one step.
