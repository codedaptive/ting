# 0103. An on-demand server ends when idle, and an idle index's builder hold ends

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Orc-Ting's question (#26050, from Orc-Xiu #26049).

## What changed in the spec

- Rule 1: the login service's server is the standing one and runs until the service stops it. Any other server (one
  a command or `serve --mcp` started, and every server on Windows) stops its builder and exits once it has had no
  client for 10 minutes and its builder has no job queued or running. A server whose state directory is gone exits
  with its builder, checked at least once a minute.
- Rule 2: closing an idle index also ends the builder's hold on that root and folder (watcher and writer lock). A
  hold with no open index is idle from the end of its last job. Pinned roots (rule 13) are never closed for idleness.
- Rule 40: `uninit` on a root whose writer lock another live process holds fails with the fork's message, `--force`
  included. The server never reaches into another server.

## Why

- Xiu's acceptance runs ran `ccting` under scratch homes. Each started its own detached server, whose builder held
  the root's `writer.pid` for good: ten such servers lived 5.5 hours in deleted folders, and `uninit -f` from the
  caller's own server failed "writer lock held" (evidence:
  `team-xiu/workcrews/cli/scratchpad/xiu-accept-a1*-33194-*/ting-teardown-evidence.txt`).
- No rule said when a server or a builder hold ends. Rule 2's 10-minute idle already closed the server's databases;
  a builder hold on the same root outliving it kept the lock with nobody using it.
- Rule 1 means one standing server per machine, the one the login service keeps. A server started on demand has no
  one to stop it, so it stops itself once nothing uses it; the next call starts one again.
- Orc-Ting also proposed that `uninit -f` ask the holding server to let go. Declined: `writer.pid` names a process,
  not the state directory that would reach its server, and the fork fails here in the same words. With the idle end
  and the gone-state-directory exit, the holder lets go on its own; a test that made its own state directory stops
  its server, or runs `uninit` under that state directory, before it removes its folder.
