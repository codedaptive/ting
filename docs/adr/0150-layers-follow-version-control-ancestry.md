# 0150. Layers follow version control ancestry

- Date of the decision: 2026-12-20
- Decided by: Bob (creator #29885, the overlay design review; brief
  `/Users/bob/dev_docs/code-chi.ai/work/BRIEF-ting-overlay-design-review-2026-12-20.md`), for Ting 1.2.0 (Bob via creator
  #29960: 1.1.x takes bug fixes only, and 1.2.0 starts on this design).
  The designer wrote the design and its wording where the brief leaves them open, revised after Neon's six
  independent reads (creator #29928, #29945, #29967, #30004, #30047, #30057) and Orc-Ting's findings (#29898). Those choices are listed last.
  Committed as spec at Orc-Ting's request (#29972), so the 1.2 orders cite the spec. Neon's seventh read found the
  catch-up ready to build, and the design was accepted and locked for Ting 1.2.0 (creator #30062). From then on, the
  1.1.x line takes bug fixes only (Bob, creator #29960).

## What changed in the spec

- **Rule 11 is rewritten.**
  - A folder's index is a stack of layers that follows its lineage as ccvcslib answers it (question 93): the root,
    a layer for each branch in its lineage, and the folder's own layer.
  - A query reads from the top down, and the first layer that holds a path answers for it.
  - Each layer holds exactly the paths whose content differs from its parent's. Deletions are tombstones, and nodes
    that only moved are paired with their ids below. No row is copied.
  - A layer's job is one index's sync, read through the view and written into the layer. Every edge into a node it
    replaces is moved or resolved again, as one index's sync does. A layer holds an override for exactly the
    references below that its reach (its definition delta, its module configurations, its unpaired nodes) makes
    bind otherwise, and each override lives while the part of the reach that holds it does. Parked references below
    are resolved in the layer's view, and only those that bind are written. A catch-up keeps the layer's edges into a
    moved layer by pairing through the move. The promise stays rule 11's: one index synced with the same changes,
    with one exception added for the order of equal-scored search hits.
  - Root and ref layers are read from their commit through one file source, sizes first, kept once per repository in
    the state folder, and shared.
  - A chain that changes shape rebuilds the own layer. A sparse folder's committed changes outside its cone are read
    from HEAD. Each layer has its own search index, scored with the whole view's totals.
  - A folder that ccvcslib answers `flat` for has one plain index.
- **Rule 3:** a folder in version control answers for its whole chain, a sparse one included.
- **Rule 9:**
  - A builder per repository, and the base/overlay split, give way to layers that build side by side, up to
    `CCTING_LAYER_JOBS` per repository.
  - Each job runs in a worker process that runs no other job meanwhile.
  - The cap of 3 cold builds stays, for roots and flat folders.
- **Rule 10:**
  - A job past its deadline that does not stop ends its worker alone.
  - Jobs for gone folders are dropped, and jobs on one layer coalesce.
  - A cold build's memory share is the memory available less the reservations of the cold builds already running
    in memory, not a third of it.
  - `project register` records nothing for one release and says why.
- **Rules 12 and 13 are removed:** no copy-in and no pins.
- **Rules 0, 2, 7, 16, 17, 34, 39, 40, 46, 52, 55 and 56** follow:
  - the register method's one-release answer;
  - no pinned roots;
  - maintenance over layers, and removal of unused ref layers;
  - the index folder's name for the own layer only;
  - `init`, `index` and `uninit` on the own layer, with shared layers as one job each;
  - no copied-in state;
  - no pre-switch registration;
  - format 14 for the layout; format 13 never reached the store, and rule 75's column rides format 14 when it lands,
    so 1.2.0 asks one rebuild.
- **New rule 76:** the measured targets.
- **Replaces** 0095 (`init` copies from a sibling), 0096 and 0123 (runners and builders per repo), 0124 (registering
  drops the folder's index), and 0130 and 0131 (the pinned pass).
- **Amends:**
  - 0142 (the cold build's share);
  - 0120 (an old-format index is rebuilt under the new layout);
  - 0071 (the index folder names only the own layer);
  - 0127 (a full index in a layered folder is an older-format index; the no-loop part stands);
  - 0053, 0122, 0125, 0129, 0132 and 0134 (layer jobs stand over a chain, not a registered base);
  - 0146 (a base job's catch-ups become a moved layer's).

## Why

- **The overlays were piecemeal.** Neon's speed report and the designer's check of it (12-20) found 364 overlays,
  none stacked, each over a main checkout that lagged its develop (Ting 2,758 files, tao 1,358).
  - Each overlay held that whole lag again.
  - Each copied about 295k parked references (RC1) and rescanned its overrides on every commit (RC2).
  - Rows were probed one at a time (RC3), and one runner per repository made opens wait for hours (RC5).
- **Ancestry makes the right chain the only one.** A branch's layer follows the branch whatever is checked out, and
  every folder on the chain shares it.
- **The sync's own invalidation bounds a layer's work.** It is proven on one index: the definition delta, the
  per-name ceilings and the module-configuration step. The layered job reuses it, so it adds no drift of its own.
- **Bob's items of 12-17 were tactical** (creator #29878). Rule 9's builders per repository and the pre-switch
  registration were the running line's fix, not standing rules.

## Choices the designer made

- **One store file per layer** over one store per repository with a layer column: separate writers, removal by
  file, and the root's plain format and cold-build path kept. Neon agreed.
- **A layer's job is the sync, not a new rule.** Revision 1's changed-name set (old ∪ new, plus a supertype clause)
  was too broad and incomplete (Neon B1). The sync's definition delta, ceilings and module-config step replace it.
  The four classes the sync does not reach on one index either are routed as resolver work, not drift of the
  layers.
- **Pairing, not copies, for line-moved nodes** (Neon B2). Node ids keep the fork's form. A layer pairs a moved
  node with its id below, as the sync pairs them, and reads map edges below through the pairing both ways.
- **Every edge into a replaced node is kept as the sync keeps it** (Neon's second read, N1). `reattach_edges` stays
  for each store's own rows; an edge below into a node with no pair is resolved again in the layer's view.
- **Overrides live by their cause** (Neon B3; second read, N2). The cause is the part of the layer's reach that
  makes the reference bind otherwise: a name in the layer's definition delta, a language's module configuration, or
  a node with no pair. An override records every cause that holds it and is dropped when the last one leaves the
  reach (Coord-store #29982), so a rule 62 override outlives catch-ups that leave the configuration different.
- **Parked references below are resolved in memory** (second read, N3), and only those that bind are written.
  Pending references below stay that layer's work.
- **A catch-up pairs through the move** (second read, N4; third read, 1, 2 and 4). It reads the moved paths at the
  commit it recorded for its parent and pairs their nodes as the sync does, rewriting every key the layer holds that
  names a moved node below (its overrides' hidden targets, and its own edges' targets in inherited paths), so it
  holds however many moves the layer skipped. Overrides from moved paths are dropped, held and tombstoned moved paths
  are paired and counted again, and the references in reach in moved paths it does not hold are resolved again. The one-write
  catch-up runs only when the move reaches none of these. When the recorded commit is gone, the layer is built again.
  This replaces `reopen_held_edges`.
- **A catch-up first sorts the moved paths** (fourth read, 1 to 4). The moved paths are those the view immediately
  below the layer changed, so a move further down that the parent took in reaches no layer above it. Each is compared
  with the layer's own content: it enters, stays in or leaves the layer, or is inherited where the layer moved with
  its parent. So a branch or folder not rebased takes in every path its parent's move changed, and the parent's new
  code never shows through it. Only inherited paths change the layer's view. So the layer's own edges move, and
  references in moved paths are resolved again, only there. Every override whose reference starts in a moved path
  is dropped before any key moves, whether it hides an edge or a parked reference. A moved module configuration also
  reaches the references below in the layer's reach.
- **The layer's view before and after drive its own keys and references; the view below drives the rest** (fifth
  read, 1 to 4). The layer's own content can change in the same stretch (a rebase, an edit not yet synced). So the
  layer's own edges pair from its view before to its view after at every moved path where the two differ, and its own
  references follow the names and configurations that changed between them. What changed below, at every moved path
  and not only inherited ones, reaches the references below that the layer's reach holds, and its overrides.
  Nothing is resolved until every path is written, so no reference binds in a half-moved view. A scope file that
  changed below rebuilds the layer, because which paths left or entered scope cannot be read from the commits alone.
  Scope changes are rare, and a rebuild is the smallest correct answer.
- **A name whose node lost its pair counts as changed** (sixth read, 1). A function that became a method keeps its
  name in the (file, name) set, but the edges into it are lost. So the definition delta counts a name whose node has
  no pair on the other side, for the reach and for a move alike. Edges from a path that leaves are not moved,
  because the path takes them with it (sixth read, 2). Override edges move like the layer's own (sixth read, 3).
- **Pairs are made against the layers below as they stand** (third read, 3), never through the layer's earlier
  version, so a symbol removed and restored pairs again.
- **Search scores with the whole view's totals** (second read, N5). Each layer records its totals and the totals of
  what it hides, so BM25 equals one index's. Only the order of hits with equal scores can differ, since rows are
  ordered layer by layer.
- **No shared extraction store** (revision 1's D6, Neon B5). Extraction is cheap (about 1-3 s for 2,530 files in
  parallel). A cross-process store would need a writer and a GC.
- **Reservations, not thirds, for cold-build memory** (Neon P1). A lone build gets all the memory available, and
  close starts still cannot overcommit, since each reserves its estimate when it starts.
- **A reusable worker per running job** (Neon P3). It meets Bob's line, "a deadline ends only that job", without a
  cold process start and a cold shadow load for every small job.
- **Ancestor layers live in the server's state folder,** each in a folder of its own, named by a hash of the shared
  git directory and the branch. A folder's own layer stays in its index folder.
- **A sparse folder answers for its whole chain** (rule 3), as one over a base already did. Its committed changes
  outside its cone are read from HEAD.
- **`CCTING_LAYER_JOBS` defaults to 2 until validation measures it** (rule 76; Orc's thresholds M1-M5).
- **`project register` answers for one release that registration is no longer needed,** and changes nothing, so
  callers do not fail while they are updated.
- **ccvcslib's `lineage` (93) is the one source of the chain.** Ting never names a chain itself (rule 14). The
  trunk key is set in every team repository (creator #29915). Wuji's parent key gives the shared zone layer.
