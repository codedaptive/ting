# 0147. `status` reads through an open of its own

- Date of the decision: 2026-12-19
- Decided by: Bob, through creator (#28985, point 7: "One repository's build or catch-up must not slow another
  repository's status: status reads use their own connection and never wait behind the builder"). Server built it
  (#29009). Orc-Ting asked for the spec line (#29014), and the designer wrote it while Bob was away. Bob reviews the
  wording on his return.

## What changed in the spec

- **Rule 10, the four requests that never queue on a builder.** A new line about `status`:
  - It reads each index through an open that only `status` uses, never the open the tool calls share. So no tool
    call's open or read makes it wait, whether on that repository or another.
  - A rebuild or removal (rule 40) that closes the server's handles on an index waits for any `status` read already
    under way on it. The 2-second bound ends that read.
  - A `status` that comes while the rebuild or removal runs reads nothing, as the line before says.

## Why

- **What server found.** `status` took the project the tool calls share. It waited on the table of open projects
  while another call opened the same root. Then it read through the 4 readers that every tool call on that repository
  takes in turn (#29009, `status_cli_command.rs:117`). So a busy repository, or another call's open, made `status`
  late.
- **Bob's word.** Point 7 of #28985 names the result and the way: `status` reads through its own connection.

## Choices the designer made

- **An open of its own, not a fresh one each call.** The line says only that tool calls never share the open
  `status` reads through. Server is moving from a private open per call to one cached open per repository for
  `status` alone. Both meet the line. Server named the risk that a fresh open costs time on big overlays.
- **The release waits only for a read already under way.** Rule 40 already has the server open nothing on an index
  being removed, and rule 10 already has `status` read nothing then. So steady `status` calls can never hold a rebuild
  or removal off. Server named that as a risk (`open_projects_release_in.rs:36`).
