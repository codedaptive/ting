# 0143. `status` trusts a quiet watch only at the recorded commit; every process raises its open-files limit

- Date of the decision: 2026-12-19
- Decided by: creator's fast fixes (#28767), built by server and sync (Orc-Ting #28770, #28785, #28786, #28832). The
  designer wrote the spec lines from server's wording (Orc-Ting #28847).

## What changed in the spec

- **Rule 1.** A new line: every `ccting` process raises its open-files limit when it starts.
  - On Unix it raises its soft limit to its hard limit.
  - On macOS the limit goes no higher than `kern.maxfilesperproc`, or `OPEN_MAX` (10240) when that cannot be read.
  - It never lowers the limit.
  - A failure is printed once on stderr and is not fatal.
  - Windows is unchanged.
- **Rule 10, `status` within 2 seconds.** A new line under "It never says an index is up to date unless it read what
  shows it":
  - `status` may skip counting the changes on disk when the builder's watch on the root has nothing pending;
  - it does so only while the folder's HEAD equals the commit its index records;
  - when HEAD has moved or cannot be read, or the index records no commit, it counts the changes within the 2-second
    bound.
- **Rule 10, asked-for jobs.** `status` asks for nothing as a command or as a tool.

## Why

- **A quiet watch can miss a checkout.** A checkout, merge or rebase made while nothing watched the folder moves HEAD
  and its files, and the watch sees neither. After joins in a team-tao worktree, Jin read Ting as stale while Ting
  said it was up to date (creator #28767 (2)). Comparing HEAD with the recorded commit costs one read and catches
  this case.
- **The inherited open-files limit stopped the server and a build.** A Ting server started by launchd inherits a soft
  limit of 256 open files. On alpha it held 283 files and stopped answering, and a full `ccting index` failed with
  "Too many open files" at 1,501 of 3,381 files (creator #28767 (1)). Ting should not depend on a user's shell setup
  to raise the limit.
- **The status tool was the gap.** The asked-first line already named `status`. The tool answers through the same
  path as other tools, and every other tool's call asks for a queued job when it answers in the job's place, so the
  line now says the tool asks for nothing too.

## Choices the designer made

- **Server's first line was not added.** It listed the calls that ask for their folder's queued job. Rule 10's
  asked-first line and rule 40's line on `init` and `index` already say this.
- **The HEAD line sits under rule 10's 2-second bound, not under rule 56.** It says what shows that an index is up to
  date, which that bound's last line names.
