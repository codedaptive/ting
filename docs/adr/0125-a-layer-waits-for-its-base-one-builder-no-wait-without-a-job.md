# 0125. A layer waits for its base, an overlay folder holds only its layer, one builder process, no wait without a job

- Date of the decision: 2026-12-18
- Decided by: creator (#27641, from Ting-Creator, on Orc-Ting's 1.1.2 report #27631), for Ting 1.1.3. Written in by
  the designer while Bob was away; the designer's choices in the wording are listed last.

## What changed in the spec

- Rule 9, new bullet: one builder process per state folder. A server that starts while an earlier server's builder
  process still runs on its state folder stops it and starts its own once it has ended; it never runs one beside it
  and never refuses to start its own. Jobs the old process was running are cut short and run again under rule 56.
- Rule 10, three bullets under "A repo's two builders run side by side": a layer whose base has no finished index and
  no build queued or running queues the base's build ahead of its own and waits for it. A base with no index never
  fails the layer's build. The overlay builder runs its other jobs meanwhile. When the base's build finishes, the
  layer's runs without another call; when it fails, the layer's build stays queued and the next open of the folder
  queues the base's build again.
- Rule 11, new bullet: a folder registered as an overlay never has a full index in its own folder. Every job on it,
  `init` and `index` included, writes the layer only, even while its base has no index. A full index found there is a
  defect, not a fallback. Rule 12 says the same for `init` and `index`.
- Rule 40, new bullet: a command waits only while a job it waits for is queued or running on a builder. When there is
  none, the server queues the work again and the command answers at once with rule 39's building or queued note.

## Why

- Orc-Ting's in-use check of 1.1.2 (#27631, `Orc-Ting/ledger/reports/demo-112-014401.txt`) failed both cases:
  - an overlay registered over a base with no index had its layer's build fail at once (`no index at
    <base>/.ccting-demo/ccting.db`), and it stayed failed after the base was built;
  - an overlay whose own cold build was cancelled by the registration got a full 16,128-file index in its own folder
    once its base had built.
- In production, `ccting sync zwt/tools` hung for 30 minutes with no builder job. After a server restart the old
  builder process stayed up and the new one refused to start (`another index builder (pid 35490) runs`), so every
  index write stopped until it was killed by hand.
- Creator ruled a fix forward as 1.1.3, with no rollback to 1.1.1, which has the stuck-`building` and `in use`
  register bugs 1.1.2 fixed.

## Choices the designer made in the wording

- "The base's build" is the build the base's own registration gives it: its layer when the base is itself an
  overlay, otherwise its first build, a copy from a sibling or a cold build, as rule 12 decides when the job starts.
- A layer's build waiting for its base does not hold the overlay builder. Bob's item 2 (rule 9) says no layer waits
  behind a base build, so the other layers of the repo must not wait behind this one; this matches a base builder
  that runs its other jobs while a cold build waits for a slot.
- A base's build that fails is queued again by the next open of the folder, as a failed layer's build already is
  (rule 10), and never by the waiting layer in a loop. Creator's #27621 (an old-format index re-queued in a loop) shows
  what a loop costs.
- `init` and `index` on a folder registered as an overlay build its layer, as rule 56's rebuild of an old-format
  overlay already does (0120), since neither may write a full index there.
- A full index found in an overlay's folder is named a defect in Ting, as creator wrote it. The spec gives it no
  behaviour of its own: it must not occur.
- The old builder process is stopped when the new server starts, not when it first needs a builder, so the old one
  holds no index while the new server runs.
- A command with no job behind it gets the note at once only after the server has queued the work again, so the note
  never names a build that nobody will run (rule 10's last bullet).
