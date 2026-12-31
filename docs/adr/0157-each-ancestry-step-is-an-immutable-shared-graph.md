# 0157. Each ancestry step is an immutable shared graph, pinned where the folder needs it

- Date of the decision: 2026-12-21; approved by Bob 2026-12-21
- Decided by: Bob, step 2 of the revision-aware graph work (Director-Ting #31111), on the gap analysis the designer
  returned for step 1 (#31099). The designer drafted the text and made the choices marked below.
- Status: **Accepted.** Bob approved the revision as submitted (creator #31642, 2026-12-21 23:35 CST: "he approved
  the 1.2 spec revision when it was submitted ... nothing waits on him for it. Proceed."). The choices marked below as
  the designer's are approved with it. It revises ADR 0150.

## What changed in the spec

- **Rule 11, the chain.** A folder's stack is now a graph for each step of its lineage below its own, the root graph
  at the bottom, and the folder's own layer on top. Each step is pinned at the commit the folder needs (its required
  commit): the step just below the own layer at the merge base of HEAD and that step's tip, and each step below at the
  merge base of the required commit above it and its own tip. ADR 0150 put each ref's layer at its branch's tip.
- **Rule 11, a branch that moves.** A new graph for the branch's new commit is prepared at once, in the background,
  beside the old one, from a copy of the branch's newest graph, and published. The folders over the branch stay pinned:
  no folder's pins move for it, and no folder is touched.
- **Rule 11, a folder's pins move.** Only a change in the folder's own ancestry moves its pins (a merge, rebase or
  pull that brings newer commits of a branch below, a branch switch, a detached HEAD, a parent or trunk recorded
  anew). Its own layer is then prepared beside the one it answers from and switched in one registry write.
- **Rule 11, no mixed revisions.** A graph's identity names its content, and a published graph never changes, so a
  view is one state from the root graph to the top. The `content_epoch` identity of ADR 0150 is replaced by the
  graph's identity, and the own layer's identity made when it is first built.
- **Rule 10.** No layer waits while a graph below it is written, since no published graph is written. A layer waits
  for an unpublished graph of its chain as it waited for an unbuilt layer below. A graph's preparation and a pin move
  have the 20-minute deadline.
- **Rule 9.** The builder keeps the graph registry. A cold build is a root graph's build from nothing, or a flat
  folder's. New bullet: **speed before space**.
- **Rules 17 and 40.** Maintenance checkpoints own layers and flat indexes only, retires graphs and reconciles the
  registry. `index` rebuilds the own layer and prepares again only the graphs that are in an older format or cannot
  be read.
- **Rule 52.** A graph's state is fixed when it is published.
- **Rule 56.** The layout is store format 15. Format 14 (ADR 0150's) was never released. It also says what format 15
  records.
- **New rule 77:**
  - a graph's identity (a digest of the store format, the extraction version, the repository, the commit, the scope
    digest, the parent's identity and the inputs from outside the repository);
  - an own layer's key and its generations;
  - the registry `ccting-graphs.db`, with each store's state;
  - publication by preparing beside, recording the intent, and switching in one transaction while the target is
    still current;
  - concurrency, with one content job per preparation;
  - leases taken with the view in one transaction.
- **New rule 78:** what a call reads when the folder is clean, dirty, updating or not built. Past the call's bound, a
  folder whose pins are moving gets guidance in place of entries, never entries from its earlier pins.
- **New rule 80:**
  - retention: a graph is kept while active or referenced, and otherwise retired by age;
  - a flat folder's index is retired by age alone;
  - a graph of landed or squashed work is retired only once its replacement is usable and nothing depends on it;
  - no space cap;
  - the periods are proposals;
  - incompatible stores are deleted and rebuilt beside, never migrated;
  - recovery.

## Why

- **Bob's brief and step 2.** Adopt "immutable shared graph revisions with pinned parents, atomic publication and safe
  retirement", "speed before space", and preserve compatible locked work (#31111). Define identity, concurrency,
  freshness and retention.
- **Sibling isolation across joins.** Under ADR 0150, a zone's tip that moves forward moves the layer every folder
  in the zone reads. Each folder then catches up over its sibling's work: a pin-only catch-up whose cost grows with
  the folders in the zone (step-1 report, objective 10). Pinned at the merge base, a folder's view does not change
  when a sibling joins, so it does no work.
- **No mixed revisions without waiting.** ADR 0150 kept one mutable layer per branch. A folder whose layer below was
  being written had to wait, or give guidance in place of entries (rule 10's wait while a layer below is written;
  rule 11's guidance). An immutable graph is never written while it is read, so the wait for a layer below goes. What
  remains is a folder's own pin move, during which a call waits within its bound and gets guidance past it (rule 78).
- **Speed before space.** A new graph is a copy (a clone on APFS) of the branch's last one, brought forward by the
  locked catch-up. Several graphs of one branch may exist at once, one for each commit some folder needs. They cost
  disk, never a caller's wait, and retention gives the disk back.

## Choices the designer made

- **The pins are merge bases, chosen once and recorded.** The brief asks for parents "pinned" without saying where.
  The merge base is the commit a folder's own changes are made against, so the own layer holds exactly the folder's
  own work. ccvcslib gives the first one (`base`) and the rest with `merge_base`. A merge base taken afresh against a
  moving tip is not stable, though: a sibling cut from this folder's own commits that joins the zone moves it (blind
  review, finding 1). So the chain is chosen when the folder's ancestry is set, recorded with its own generation, and
  chosen anew only on the folder's own events, tested with ccvcslib's `is_ancestor`.
- **A graph's identity is content-addressed.** The same commit over the same parent, with the same scope and the
  same inputs from outside the repository, is one graph, so two folders cut from one commit share it without any
  coordination. No branch name is in the identity; the registry records which branches each graph was prepared for.
  The extraction version and store format are in it, so a Ting upgrade never reads an old graph as current. The
  outside inputs were added after the blind review (finding 2): a graph reads them from the disk, so without them two
  preparations under one identity could bind differently. The fields are length-prefixed in a fixed order.
- **An own layer has a key for its life and a file per generation.** The draft named a prepared own layer by an
  identity it kept for life, so a pin move's file took the name of the file readers held (blind review, finding 3).
  Now each prepared file is a generation of its own, switched in with its pins in one transaction.
- **Publication and retirement are recorded as intents.** A store is recorded `publishing` before its file is named
  and `retiring` before its file is removed, and recovery resumes the recorded operation. A finished file with no row
  is removed, never published, since a file alone cannot tell a graph about to be published from one being retired
  (blind review, finding 5). Publication moves a pointer only while its target is still current, so a slower
  preparation for an older tip never overwrites a newer one (finding 12). A store is prepared from a consistent
  snapshot, its write-ahead log included, and made durable before the registry commit (finding 20).
- **Leases are kept in the registry with the reader's process and its start time,** so a crash of the server leaves
  nothing held: a lease whose process is gone, or whose pid was reused by a process with another start time, is
  released. A view is taken and leased in one transaction, written by the server itself, and retirement checks again
  in its own (blind review, finding 4). So the registry has two writers, the builder and each server for its own
  leases, which the draft's "only the builder writes it" did not allow; a lease through the builder would make
  `status` wait behind its jobs (rule 10).
- **Edits stay in place in the own layer.** Only pin moves prepare a copy. An edit sync is small and a copy is not,
  and rule 54 already guarantees an answer reads one state of a store written in place.
- **Store format 15, not 14.** Format 14 was never released, but files of ADR 0150's layout may exist on machines
  that ran 1.2 branches. A new number makes them rebuild rather than be misread.
- **A graph made from a copy keeps the locked algorithm.** The ref move by blob ids and the catch-up steps 1-9 run
  unchanged on the copy. Only what they run on changes.

## Bob's rulings (2026-12-21, Director-Ting #31266)

1. **When a branch moves:** "Prepare immediately in background on branch movement; existing dependents stay pinned."
   Rule 11, A branch that moves.
2. **A call that cannot wait for a pin move:** "If requested pin unavailable within bound give guidance, not stale
   entries." Rules 78 (Updating), 10 (`status` and asked-for jobs) and 74 (`not-ready`).
3. **Pruning:** "Reference-aware pruning: age-based plain; VCS keep active or referenced, otherwise age-based; Wuji
   landed/squashed only when replacement usable and no readers or descendants depend. No numeric cap or exact idle
   period explicitly chosen; label defaults as proposals." Rule 80. The designer read the parts this way:
   - "plain" is a flat folder's index;
   - "active" is a lease or a job reading the graph;
   - "referenced" is a pin, a parent link, or the newest graph of a branch in a recorded folder's lineage;
   - "landed/squashed" is a graph that positive evidence of a land or squash names, read through ccvcslib. The draft
     read it as a commit that left its branch's history, which the blind review showed cannot tell a land, a squash
     and a reset apart (finding 11). ccvcslib gives no such evidence today, so until it does such graphs follow the
     ordinary rule. Bob is asked whether the clause retires earlier than the age rule (question R12-LANDED);
   - "descendants" are the own layers and graphs built over it.

   The 24-hour and 30-day periods are proposed defaults.
4. **Incompatible stores:** "Delete and rebuild incompatible graphs, no format migrations, protect live readers and
   dependencies." Rule 80, Incompatible stores are rebuilt, never migrated. A graph, own layer or flat index in
   another store format is deleted and rebuilt beside, once no lease holds it and nothing kept depends on it.

## What is left

- **Both lines on one machine.** This decision governs 1.2. How a 1.1.x binary treats a format 15 store stays as
  that line has it until it is changed, and the 1.1.x line takes bug fixes only (blind review, finding 50).
- **The blind review of a58a9721c9** found the draft NOT READY, with 52 findings. The designer's response, finding by
  finding, is `ledger/reports/1.2-revision-graph/review-response.md` in the designer's ledger. The four findings that
  waited on Bob (R12-LANDED, R12-OWN-AGE, R12-PREPARE-UNHELD and R12-TELEMETRY-FLOORS) he ruled in his follow-up below.
- **Then:** Bob approved the revision (creator #31642), and Orc-Ting cuts the work orders from the disposition of the
  1.2 branches (the review pack's `disposition.md`; Orc-Ting #31644).

## Bob's follow-up to the blind review (2026-12-21, Director-Ting #31426)

Bob's rulings, quoted as Director-Ting relayed them, replace three of the designer's readings (questions R12-LANDED,
R12-OWN-AGE and R12-PREPARE-UNHELD):

- "explicit retirement command for any driver or human, nightly ccvcslib discovery queues overlooked candidates,
  per-repo disable, never delete while dependencies remain". Rule 80's landed-work line now has a command any driver or
  person runs, the daily maintenance window's discovery through ccvcslib for what the command missed, a per-repository
  switch, and ruling 3's dependency check before any removal. The designer's earlier reading, that only ccvcslib's
  evidence could retire landed work early, is replaced: the caller's word is enough, since the dependency check keeps it
  safe.
- "Age out idle checkout graphs subject to protection". Rule 80's own-layer line says so, with the period Bob confirmed
  as 10 days (Director-Ting #31445).
- "disabling automatic does not disable explicit" (Director-Ting #31445). The per-repository switch turns off only the
  nightly discovery; `ccting retire` still works in that repository, under the same dependency check. This replaces the
  designer's reading that the switch covers both (question R12-RETIRE-OFF).
- "preemptively prepare recorded branch movements via ccvcslib independent of open readers". Rule 11's line on
  learning of a move says so; the catch-up when the server starts stays the designer's.

Proposed by the designer, not ruled: the command's name `ccting retire` and its output; the switch's name
`"discoverLanded": false`; "protection" read as rule 40's removal (no reader, job or hold); the name
`CCTING_OWN_IDLE_MS`.

## Two readings settled before the join (2026-12-22, Orc-Ting #31664, from store #31661)

Store's first order (format 15's identity) found two places the text left open. Orc-Ting answered both and the
designer put the answers in the spec:

- **Where "unavailable to new views" is kept** (rule 80, Incompatible stores): the registry's `retiring` state for a
  graph, and for an own generation that it is no longer current; never a mark written into the old file. A flat
  folder's index is kept from new readers by its format.
- **A file whose recorded identity does not match its name** (rule 77, Identity) is an incompatible store under rule
  80: unavailable, replaced beside it, deleted once no lease holds it and nothing kept depends on it.
