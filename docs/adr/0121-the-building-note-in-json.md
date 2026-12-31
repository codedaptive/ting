# 0121. A command asked for JSON gives the building note as JSON, with exit 75

- Date of the decision: 2026-12-17
- Decided by: creator (#27252, from Dan-Creator, marked required), with the shape from Orc-Ting (#27255); the designer
  renamed two keys (#27258) while Bob was away. The queued place: the designer, on Coord-sync's question (#27272),
  while Bob was away.

## What changed in the spec

- Rule 39, new bullet: a command asked for JSON gives the building or queued note as one object,
  `{"indexBuild", "root", "queuePlace" (queued only), "message"}`, and exits 75 (`EX_TEMPFAIL`). In text the note and
  its exit code are unchanged. Amends 0083, which kept the exit code in both forms.
- Rule 39: a queued build's place counts the jobs waiting ahead of it on its runner, not a job already running, so
  place 0 means none waits ahead. Amends 0097.

## Why

- With 1.1.0 every index 1.0.2 wrote is rebuilt on first access (0120), so for a while every root answers the
  building note. Jin's `--json` calls got it as plain text, failed to parse it (`Ting failed: expected value at line 1
  column 1`) and refused the proof, on several teams at once, when it should have waited.
- Exit 75 is the usual code for "try again later", so a program can wait without reading the object.
- `indexState` is rule 53's array of layer states in every JSON answer, so a string under that key would break a
  reader that parses it as an array. The word goes under `indexBuild`, and the note under `message`, as rule 53's
  guidance answers give theirs.
- Text mode stays as it was, so a person or a hook sees the same note as before.
- The place is the build's place in the queue (0097), and a running job has left the queue. Since 0116 the main
  runner runs several cold builds at once, so counting running jobs would mix the queue's order with how many builds
  happen to run. The code counted them, so two roots queued behind one running build read 1 and 2; they read 0 and 1.
