# 0114. One Ting server per machine: the port is the lock

Decision of 2026-12-16. This changes the startup and install rules in ADR 0025.

## Incident

On 2026-12-16 a sandbox blocked access to Ting's Unix socket, so `ccting init` started a second server.
The new server took the socket while the first kept the builder and its lease, leaving `init` reporting that the builder was down.

## Decision

1. Start on first use without a login service. Exit after a day with no activity and no connected clients.
2. Bind the recorded loopback port first and hold it through shutdown. If taken, name the port and exit before touching the socket, builder or lease.
3. Start a server only when the socket is absent or refuses connections and the port is free. Use the running server over HTTP if the client supports it. Otherwise explain why it cannot connect and start nothing.
