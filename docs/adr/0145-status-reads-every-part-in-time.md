# 0145. `status` reads every part in time, on every folder

- Date of the decision: 2026-12-19
- Decided by: Bob, through creator (#28941: "Status must answer every field, quickly, on these folders"). The
  designer wrote the line while Bob was away. Bob reviews the wording on his return.

## What changed in the spec

- **Rule 10, `status` within 2 seconds.** A new line: `status` reads every part within the bound on every folder Ting
  serves, whatever its size and while builds run. Leaving a part out is rule 74's `status-deadline` fault, never the
  way `status` answers a big folder. The `Not read in time:` line and `"notReadInTime"` stay as they were: they are
  what `status` says when the fault happens.

## Why

- **What was seen.** All night on omega, `status` left out `pendingChanges`, `reindexRecommended` and
  `filesNeedingReindex` on big folders:
  - team-moot's overlays (34,000 files, a 1.2 GB index);
  - moot's `zwt/GeniusLocusKit` and `wo/GeniusLocusKit/*`;
  - the aimodel folders.

  Jin read each such answer as an incomplete index and fell back to running everything.
- **The text let it pass.** The spec said what `status` leaves out when it runs out of time, and rule 74 already
  logged that as a fault. But nothing said it must not be the normal answer on a big folder. So code that left these
  parts out on every big folder still met the text.
- **Bob's word is plain.** "Ting must work, and nothing may go around it."

## Choices the designer made

- **The line sets the result, not the method.** How each part is read within the bound is the lanes' choice. Develop
  already holds three such speedups:
  - a file whose size and modification time match the index's record is not hashed (`cb9ce4df59`);
  - an overlay counts only the paths changed since its layer's recorded revision (`34b71ee0c4`);
  - a quiet watch at the recorded commit skips the count (`10f7e0c685`, `ea8ff5a532`).

  The layered counts are faster too (`e047828b92`), but that came after `814c0c19fc`, the build installed on Zeta.
- **"While builds run"** keeps creator's 1.1.4 smoke condition: `status` answers within 2 seconds while builders and
  `uninit` run.
