# 0109. One HTTP connection keeps its replies in order

- Date of the decision: 2026-12-12
- Decided by: the designer, while Bob was away, on Coord-server's question (#26320) after server-session-concurrency
  joined.

## What changed in the spec

- Rule 20: over HTTP, requests on separate connections of one session run side by side, and the replies on one
  connection come back in the order its requests were sent. Amends 0106.

## Why

- 0106 said a session's requests run side by side on every transport. HTTP/1.1 requires a connection's responses in
  the order of its requests, so on one connection that cannot hold. A client that sends calls in parallel opens a
  connection for each, and those run side by side.
- Coord-server also asked about "notifications are handled in the order they arrive". Notifications give no output,
  so no test can see their order; the sentence stays as the rule the code keeps, and no spec change follows.
