# 0107. The home is found as the fork finds it

- Date of the decision: 2026-12-12
- Decided by: the designer, while Bob was away, on Orc-Ting's questions (#26288, #26301) after creator's run on
  gammaAI (#26284) and Coord-server's reading of the code (#26299); first raised by Coord-server (#24367).

## What changed in the spec

- Install spec item 2: `~` is the user's home, found as the fork's `os.homedir()` finds it. On macOS and Linux:
  `HOME` when set and not empty, otherwise the account's home. On Windows: `USERPROFILE` when set and not empty,
  otherwise the account's profile folder; `HOME` is not read. With no home at all, the command fails naming the
  folder it could not place. Install, the server, the CLI and the store all read the home this one way.

## Why

- Ting read the home three ways. `shared`'s `real_home` and `cli-support`'s `effective_home` already followed the
  platform's lookup, but the state directory a command reaches the server through (`command_state_dir`) read `HOME`
  alone. On gammaAI, `ccting init` and `ccting changed` run from a scheduled task with no `HOME` failed with "Cannot
  find the home directory for ~/.local/state/ccting", so Ting did not work there at all.
- The fork uses `os.homedir()`, and the spec follows the fork where it does not say otherwise. Following it gives no
  known difference and never picks a folder the platform would not.
- The first version of this decision, earlier the same day, preferred `HOME` on Windows and failed on Unix with no
  `HOME`. Coord-server showed that two of Ting's readers already used the account's home on Unix, and Orc-Ting
  showed that the fork prefers `USERPROFILE` on Windows, so it was changed before it landed.
- This was held for Bob on 2026-12-10 as a spec change. It became a live fault on the Windows target, and the
  fork's own lookup settles it, so it was decided while he was away.
