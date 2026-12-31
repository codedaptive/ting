# 0128. A held port with a Ting server on it: the command tries the socket again within the reach bound

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away, on server's question #27683 (the preflight of server-port-held-http,
  Orc-Ting #27682). A reading of rules 39 and 44 made plain.

## What changed in the spec

- Rule 39, first sentence: a command whose socket is unreachable while the port is held starts nothing, as before.
- Rule 39, new bullet "A held port": a command that has an HTTP form uses it, and `botlink` is the only one. Every
  other command is answered only through the socket. When the port's holder answers as a Ting server, the command
  tries the socket again until it connects or rule 44's 30-second bound to reach the server runs out. When the holder
  does not answer as a Ting server, or the bound runs out, it explains why it cannot connect.

## Why

- The case seen: the socket was unreachable for a moment while the server holding the port was alive, and trying the
  socket again worked. The command had failed at once.
- Rule 39 said such a command "uses HTTP when supported", but no command other than `botlink` has an HTTP form.
  Rule 39 puts every command that is not a tool's answer on the CLI's control connection, and the server takes
  `ccting/cliCommand` only from a control client (`crates/server-host/src/protocol/session_cli_command.rs:23-26`).
- Rule 44 already gives a command 30 seconds to reach the server. Failing at the first unreachable socket while a Ting
  server holds the port gave up well inside that bound.
- The server can already tell a Ting server on the port from another holder
  (`crates/server-host/src/http/http_probe.rs:5-12`: `Serves`, `Other`, `Nothing`).

## Choices the designer made in the wording

- No HTTP route is added for the other commands. That would be a new interface, and nothing asked for one.
- A port held by something that does not answer as a Ting server, or by nothing that answers, is explained without
  waiting, since trying the socket again cannot help.
