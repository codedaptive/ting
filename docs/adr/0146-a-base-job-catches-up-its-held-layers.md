# 0146. A base's finished job catches up the held layers over it

- Date of the decision: 2026-12-19
- Decided by: Coord-sync built it (#29005), and Kong asked for the spec line. Orc-Ting passed it to the designer (#29007),
  who wrote the line while Bob was away. Bob reviews the wording on his return.

## What changed in the spec

- **Rule 11, No mixed revisions.** A new line covers when a job on a base finishes:
  - The builder queues a catch-up for each overlay over that base that it holds and whose base has moved from the
    revision its layer records. It does this without waiting for a call.
  - An overlay it does not hold catches up on its next open (rule 10).
  - It queues none for a layer whose last catch-up, over the base as it now stands, failed. That one waits for the next
    open or command (rule 10).
  - Such a catch-up is the layer's catch-up, as any other is: a call that finds it queued or running asks for it, and
    answers as No mixed revisions says.

## Why

- **What was seen.** In team-moot, `ccting index` was run on the base `zwt/LatticeLib`. After it, `status` on the overlay
  `zwt/LocusKit` failed with "pinned to base content revision". Nothing queued its catch-up. Until then, only the
  server's open hook did that, on a first tool call (#29005).
- **The text said what, not when.** Rule 11 said a layer whose base has moved is brought up to date before it answers.
  It did not say what starts that catch-up while the folder is held and no new open comes.

## Choices

- **Held overlays only.** This was sync's choice. To queue a catch-up for an overlay the builder does not hold, the
  builder would have to take a hold on it, and no server row would ever release that hold. Rule 10 already catches up
  an unheld overlay on its next open.
- **No retry of a failed catch-up.** Rule 10 says a failed job is never queued again by Ting on its own. So a later
  base job that leaves the base where it was does not queue again a catch-up that failed over it. A base that moves
  again brings new work, and its catch-up is queued.
- **`caughtUp` counts it.** The spec does not name the builder's `caughtUp`. What it fixes is the call: a call through
  the folder treats this catch-up as the layer's catch-up, asks for it so it runs first (rule 10), and answers as No
  mixed revisions says. So the builder's wait for a held root's catch-up counts it as it counts any other.
