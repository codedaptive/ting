# docs/lanes/store.md (draft for the orchestrator to place; replaces the store-schema draft)

## Purpose
`crates/store/src` is Ting's index database, its own format on PersistenceKit (MISSION, "What it must match" item 3 and "What it's built from" item 2). It holds:
- the format: tables and indexes as a Kit `SchemaDeclaration`, its kit id and version;
- `Store`: opening the index as the one writer (the builder) or as a reader (the server), batched writes in one
  transaction, the lookups other lanes need, deleting a file's rows for a sync, parking failed references, counts;
- where the index file is (`<project>/.ccting/ccting.db`, `CCTING_DIR`, the WSL rule) and how it is
  discarded;
- graph identity (SPEC rule 77), the identity-named graph and own-generation files, and the graph registry
  (`<state>/ccting-graphs.db`) that prepares, publishes, recovers and adopts them;
- the mapping between `crate::shared` types and column values, and the tails failed references are parked under.

Design and Kit evidence: `workcrews/store/ledger/reports/store-core-design.md` (with the measurement).

## Boundary
- **Owns:** `crates/store/src/`, `crates/store/tests/store/`, `crates/store/tests/validation/`.
- **Uses:** `crate::shared` unchanged; `persistence-kit` (git dependency on the public `moot-system`, tag `v1.1.8`) for every database access (R-12,
  R-13). No production code reaches SQLite beside the Kit; `rusqlite` is used by tests only (oracles and fixtures).
  Deleting a closed, discarded index's files (`remove_database_files`, `remove_directory`) is not Kit access (S-49).
- **Not here:** traversal algorithms and text search (tools lane; CorpusKit for search), the builder queue (sync).

## Public surface
- `store::Store`:
  - `open_writer(path)`: creates the file and its folder if missing, runs the Kit's `open` (tables, indexes and
    version in one DDL step from nothing, `fresh_store_ddl`); waits up to 30 s for SQLite's lock. A new file (no
    store version recorded) gets its BM25 counts flagged pending, with no revision moved (S-630).
  - Format 15 (`STORE_SCHEMA_VERSION`, SPEC rule 56): the store writes format 15 and never migrates. A writer open
    of any file at an older or newer version (plain store, overlay or identity-named file) is `SchemaVersion`,
    refused before the Kit's `open` and left on disk; no store open deletes a file. An older plain store still
    answers `needs_rebuild` true; its delete is rule 80's own step (the replacement built beside it, the old file
    deleted once no lease holds it). A reader refuses every version but 15 (`SchemaVersion`).
  - `fill_search_counts()`: writer only; in one write transaction, deletes every count row, writes every stored
    node's counts and clears the pending flag; an error rolls all of it back and keeps the flag. Its caller is
    milestone 2's builder step; until then a new index keeps its counts pending.
  - `open_writer_with_busy_timeout(path, Duration)`: the same with a busy timeout of the caller's choosing, for a
    sync that retries with its own backoff; the connection a failed `COMMIT` reopens (`reconnect`) keeps it.
  - `open_reader(path)`: `open_layer_reader(path, false)`. A missing file is `NoIndex`; never calls the Kit's `open`;
    when a version is recorded, checks the layer kind first (an overlay is `OverlayNeedsBase` at any recorded
    version), then the recorded version (`SchemaVersion`). Its readers hold no read transaction between calls (the
    Kit's reads step each statement to the end), so between calls they pin nothing. `open_layer_reader(path, overlay)`
    is the crate-private read-only open; `LayeredStore::open_reader` calls it with `true`, which refuses a file that
    records a version but is not marked as an overlay (`NotAnOverlay`, at any version) before the version check; an
    overlay at another version is `SchemaVersion`.
  - Either open of a file whose `layer_kind` is overlay is `StoreError::OverlayNeedsBase { path }`: an overlay opens
    only as a `LayeredStore` over its base (`LayeredStore::open` or `LayeredStore::open_reader`; `LayeredStore::create`
    makes a new one). The reader checks the layer kind first at any recorded version; the writer refuses a version
    newer than its own (`SchemaVersion`) first, then checks the kind.
  - `close()`, `path()`, `schema_version()`.
- Writes (writer only, else `StoreError::ReadOnly`):
  - `write_batch(&StoreBatch { nodes, edges, references, files }) -> BatchReport`: one transaction, of one file's
    rows or of several files gathered (see Bulk load).
  - `with_cold_build(build) -> Result<T, StoreError>`, `build: FnOnce(&Store) -> Result<T, StoreError>`: runs `build`
    once inside the Kit's `Storage::with_bulk_writes`. The WAL auto-checkpoint bound is raised to the Kit's 32,768
    pages (about 128 MB; not turned off) for the build, then restored, and a TRUNCATE checkpoint runs at the end, also
    when `build` fails or panics (a panic unwinds through the Kit's bracket, which closes on the way out and lets the
    panic carry on; the store catches and resumes nothing). Call it outside any write transaction. A commit that fails inside it swaps the store to a new connection at the default
    auto-checkpoint, so any later write `build` makes runs at the default auto-checkpoint. The store does not stop
    `build` after a write error: `build` decides, and its error is returned as it is. The index build ends on a failed
    write during extraction, but after a failed resolve commit it carries on, reports the failure in its result and
    makes its closing writes on the new connection, ignoring their errors. Sync runs every cold build inside it
    (`crates/index/src/project_index/build_project_index.rs:70`). A WAL checkpoint valve (the fork's
    `WalCheckpointValve`: auto-checkpoint off, Passive checkpoints on a second Kit connection, Truncate at writer
    barriers) was measured against this bracket on mootx01-ce and dropped (store-wal-checkpoint-valve): peak WAL 523-605
    MiB against 160 MiB, wall not resolved.
  - `with_bulk_index_window(f) -> Result<T, StoreError>`, `f: FnOnce(&Store) -> Result<T, StoreError>`: writer only
    (a reader gets `ReadOnly`; `f` never runs). Runs `f` inside the Kit's `Storage::with_indices_dropped` over
    `schema::BULK_WINDOW_INDEXES`, the seven non-unique indexes a full resolve run maintains and does not look up, and
    recreates them when `f` ends, on a panic too. `f`'s value or error is returned unchanged; a Kit failure to drop,
    or to recreate after `f` succeeded, is `StoreError::Kit`. Nests with itself and with `with_cold_build`. Call it
    outside `write_transaction`. After a crash inside the window, the next `open_writer` recreates the indexes.
    On a writer with no busy handler (a busy timeout under a millisecond, zero included), a brief SQLITE_BUSY on the
    window's drop or recreate is retried: a drop reruns the whole window, and a recreate after `f` succeeded reruns an
    empty window. The waits are `window_busy_pause`'s 1, 2, 4, 8 and 16 ms; past them the BUSY returns
    `StoreError::Kit`. `f` runs at most once, and its own error and any other error are never retried. A writer with a
    busy timeout of a millisecond or more waits in SQLite and gets one attempt.
  - `delete_file_rows(path) -> usize`.
  - `replace_file_rows(&[path], &StoreBatch) -> ReplaceReport { deleted_nodes, written: BatchReport }`: each path's
    rows deleted (as `delete_file_rows`, in the order given), then the batch written (as `write_batch`), in one
    transaction, so a reader sees each file as it was or as it is now, never absent or half-written, and the
    revision moves once. One path is a sync's one-file replace; several paths with their bundles gathered is the
    per-batch replace (sync's `files_per_batch`, under the advised bound in Bulk load). The batch may hold files
    not in `paths`, and `write_batch` stays the cold build's path.
  - `park_references(&[UnresolvedReference]) -> usize`, by `row_id`.
  - `requeue_parked_references(Option<&[&str]>) -> usize`: parked (`failed`) references back to `pending`, one
    transaction: `None` all of them, `Some(names)` those whose `name_tail` (what `park_references` parked them
    under) is one of `names`, one `UPDATE` per 30,000 names. `name_tail` and `module_parked` stay as they are, as the
    fork's re-open leaves its tail; both are only read with `status = 'failed'`. Returns the rows re-opened.
  - `requeue_parked_references_by_language(language, Option<&[&str]>) -> (usize, BTreeSet<String>)`: failed rows of
    that language back to pending in one writer transaction. `None` matches all; `Some(&[])` none; `Some(parts)`
    matches any whole, case-sensitive part of `reference_name.split('.')`, including empty parts. Returns the updated
    count and distinct matched files for either form; pending rows, other languages and parked tail columns stay
    unchanged. Like the other write transactions, even an empty match moves the revision once.
  - `requeue_retryable_parked_references(names, per_name_ceiling, per_module_ceiling) -> usize`: the requeue form of
    the fork's retryable-failed selection. Failed `name_tail` matches, module-parked whole `reference_name` matches,
    and dotted module-parked `member_tail` matches are counted before updates. Non-module tail and member lookups
    share their combined population; whole-name lookups use their own name ceiling; only module-tail lookups use
    their own module ceiling. Module-parked references in each ASCII receiver's `[name + '.', name + '/')` range
    have an independent name ceiling. Over-ceiling keys are skipped whole, equal ceilings are kept, and overlapping
    passes update each row once. Selection and status-only updates share one writer transaction; tails and payload
    stay unchanged, and even empty input commits a revision. Empty-string keys remain valid lookup keys.
  - `delete_edges_by_id(&[i64]) -> usize`: the fork's `deleteEdgesByIds`, by `ResolutionEdge::edge_id`, one
    transaction, chunks of 30,000; returns the rows removed.
  - `replace_edges_with_references(&[i64], &[UnresolvedReference]) -> usize`: the fork's
    `replaceResolutionEdgesWithUnresolvedRefs`, which `resurrectStaleResolutionEdges` calls: the edges deleted and
    the references stored pending in one transaction; returns the edges removed.
  - `delete_references_by_row_id(&[i64]) -> usize`: the references a resolution pass processed, by `row_id`, one
    transaction, chunks of 30,000; siblings of the same caller and name stay; returns the rows removed.
  - `persist_resolve_batch(&[Edge], resolved_row_ids: &[i64], failed: &[UnresolvedReference]) -> ResolveBatchReport
    { written: BatchReport, deleted: usize, parked: usize }`: one resolve batch in one writer transaction, in this
    order: the edges written (as `write_batch` with edges only: duplicates kept, counted in `duplicate_edges`), the
    `unresolved_refs` rows with those row ids deleted (as `delete_references_by_row_id`), the failed references
    parked by row id under their tail (as `park_references`). The revision moves once. On the overlay write handle,
    the copy of any base reference it names is part of the same transaction. A failure in any step rolls
    back all three, so unlike the three calls in sequence it never leaves the edges written without the rows
    deleted; a re-run resolves those rows again. `write_batch`, `delete_references_by_row_id` and `park_references`
    remain, each its own transaction.
  - `set_metadata(key, value, updated_at)`: its own commit; it moves neither revision. On the overlay write handle it
    writes the overlay only and refuses `BASE_CONTENT_REVISION_KEY` with `StoreError::PinBySetMetadata`; a store with
    no layer writes that key.
  - `write_batch_with_metadata(&StoreBatch, metadata: &[(&str, &str)], updated_at) -> BatchReport`: the batch
    written as `write_batch` and each (key, value) set as `set_metadata`, in one write transaction: all of it or, on
    an error, none, so a sync records the revision it landed beside the rows that land it (server spec rule 11). The
    revision moves once; the content revision moves only when the batch changes index content (metadata is not
    content). On the overlay write handle it is `LayeredStore::write_batch_with_metadata`.
  - `clear_name_segment_vocab()` and `prune_name_segment_vocab()` (writer only; a reader gives `ReadOnly`), and
    `heal_segment_vocab_if_empty_before(before_write)` (the caller holds the index lock; `Ok(true)` when the
    table has rows or was empty and is rebuilt here, in pages of 2000 node rows; `Ok(false)` when the graph has no
    nodes; on a reader it opens its own writer at `path()`,
    fork index.ts:2835-2840; an overlay heals through a writable store). Every node write also fills
    `name_segment_vocab` (`insert_nodes`; file and import nodes skipped). Clear and prune move `revision`, and heal
    moves it only when it writes a vocabulary row; a page where no name gives a segment opens no write transaction;
    none moves `content_revision`.
    `heal_segment_vocab_if_empty_before(before_write: impl FnOnce() -> Result<(), StoreError>) -> Result<bool,
    StoreError>`: the heal above, with `before_write` called once, immediately before the first vocabulary row is
    written (single store, reader, overlay handle). It is never called when no row is written: the vocabulary has
    rows, there are no nodes, or no segmentable name gives a segment, the first emptiness read errs, or an overlay layer is
    read-only. Its error stops the heal with no row written and is returned.
  - `replace_synthesized_edges(&[Edge], input_files: &[&str]) -> SynthesisReplaceReport { removed_edges,
    inserted_edges, duplicate_edges, inputs }`: the fork's synthesis publish (`src/db/synthesis-stage.ts`) in one
    transaction: deletes every edge with a top-level `synthesizedBy`, inserts the new set in chunks of 2,000 (stored
    duplicates counted), and rewrites `synthesis_inputs` with the input files that are in `files`.
  - `was_synthesis_input(path) -> bool` and `has_synthesized_edges_touching_file(path) -> bool` (the fork's query,
    with the `registeredAt` `{path}:` prefix case): the synthesis gate's reads. Call them before a file's rows are
    replaced: `delete_file_rows` and `replace_file_rows` drop the file's input row, as the fork does.
- Index state (server spec rules 46 and 52 to 56): each store's write count (the index jobs finished on it) and its
  incomplete mark (set while a job runs), in its own `project_metadata`:
  - `begin_index_job(updated_at)`: sets the incomplete mark as its own commit, like `set_metadata` (it moves neither
    revision); a reader is `ReadOnly`. `with_cold_build` calls it before its bracket opens and never clears the mark:
    the build calls `finish_index_job` as its last write when the job finished, so a build cut short leaves it set.
  - `finish_index_job(&StoreBatch, metadata, updated_at) -> (BatchReport, u64)` and
    `finish_index_job_removing(&StoreBatch, metadata, removed: &[&str], updated_at) -> (BatchReport, u64)`: a job's
    last rows, its metadata set (and, for `_removing`, each key of `removed` deleted; a key with no row is skipped),
    the write count raised by one and the incomplete and copied-in marks cleared, in one write transaction: all of
    it or, on an error, none. Returns the batch's report and the new count. `finish_index_job` is `_removing` with
    nothing removed. Before anything is written, a key of `removed` that is reserved (`base_content_epoch`,
    `content_epoch`, `base_content_revision`, `indexed_at_commit`, `write_count`, `index_incomplete`, `copied_in`,
    `layer_kind`, `revision`, `content_revision`, `search_counts_pending`: eleven keys) is
    `StoreError::ReservedMetadataKey { key }`, and a key both set and removed is
    `StoreError::MetadataSetAndRemoved { key }`; the reserved check comes first. A reader is `ReadOnly`. The revision
    moves once; the content revision moves only when the batch changes index content.
  - `finish_index_job_recording(&StoreBatch, metadata, removed, &IdentityRecord, updated_at) -> (BatchReport, u64)`,
    on `Store` and `LayeredStore` (on the overlay handle, in the layer's transaction): `finish_index_job_removing`
    plus the file's identity record in the same transaction. `IdentityRecord::Graph(GraphIdentityFields)` writes
    the `graph_identity` row (the same identity again is left as it is; a `store_format` other than 15 is
    `SchemaVersion`); `IdentityRecord::Own { generation, inputs, layers_below }` writes the `own_generation` row
    (one row per key, inputs replaced) and replaces the file's layers below. Another identity already recorded is
    `IncompatibleStore { path, expected: <recorded>, found: Some(<new>) }` and nothing is written. The record is not
    checked against the file's name, so a preparing file takes it and publication names the file later.
  - `indexed_at_commit` (`INDEXED_AT_COMMIT_KEY`) is the generation's HEAD and `indexed_dirty_paths` its dirty set
    (designer #32531); both ride the finish's `metadata`. `indexed_dirty_paths` is sync's key
    (`repo_state::INDEXED_DIRTY_PATHS_KEY`): store neither defines nor reserves it.
  - Copied-in mark (rule 55): `COPIED_IN_KEY` (`"copied_in"`) marks an index copied in from a sibling whose catch-up
    has not finished. `Store::mark_copied_in(updated_at)` sets it in its own commit, moving neither revision; on an
    overlay handle it writes the overlay's own; a reader is `ReadOnly`. `Store::copied_in() -> Result<bool,
    StoreError>` reads this store's own mark; `LayeredStore::copied_in()` reads the overlay's own after the pin check
    (`StaleLayer`). Read it
    inside `read_one_state`: the layer stamps carry each layer's mark, so setting or clearing it sends the read round
    (rule 54). It is cleared by the first finished job (`finish_index_job`, `finish_index_job_removing`, on `Store`
    and `LayeredStore`, in the write that raises the count and clears the incomplete mark) and by
    `Store::record_caught_up(metadata, updated_at)`, the no-row write: the metadata set and the mark deleted in one
    write transaction, no incomplete mark, the count and the content revision unchanged. Reserved: a removal list
    naming it is `ReservedMetadataKey`.
  - `write_count() -> u64`: the count, 0 on an index no job has finished on, including one made before the count.
  - `completion() -> IndexCompletion`: from the store's own metadata, never a merged view: `Incomplete` when the mark
    is set, else `Complete` when a write count is recorded, else `Unrecorded` (no job has finished on the index,
    including an index made before rule 56).
  - `read_one_state(read) -> StateRead<T>`: runs `read` inside a bracket of stamp reads, since the Kit has no read
    snapshot; it takes no writer lock and writes nothing, so it works on a reader. `StateRead::Read { value, states }`
    when no layer's stamps moved while it read, else `StateRead::Unsettled { states }` (no value) after
    `STATE_READ_TRIES` (3) tries. `states` holds one `LayerState { layer, recorded_revision, writes, completion }` per
    layer, top first.
  - On a `LayeredStore`, and on its `into_store` handle: `begin_index_job`, `finish_index_job` and
    `finish_index_job_removing` write the overlay's own mark, count, rows and metadata (removals delete overlay rows
    only), never the base's, and check no pin; a read-only layer is `ReadOnly`. `write_count` answers the overlay's own
    count. `completion` combines every layer's: `Incomplete` when any layer is, else `Unrecorded` when any layer is,
    else `Complete`. Both check the pin first (`StaleLayer`). `read_one_state` brackets every layer's stamps, the
    overlay first, and works on an overlay opened read-only.
- Lookups:
  - `node_by_id`, `nodes_by_ids`;
  - `nodes_by_name`, `nodes_by_qualified_name`, `nodes_by_lower_name` (ASCII case, ruling S-4);
  - `nodes_by_name_prefix(prefix, limit)` (a range, not `LIKE`);
  - `nodes_by_name_substring(substring: &str, options: &NameSubstringOptions) -> Result<Vec<NameSubstringMatch>, StoreError>`:
    SQLite `LIKE '%substring%'`, optional `NOT LIKE 'substring%'` prefix exclusion, optional kinds AND languages,
    ordered by SQLite name length. Equal lengths retain native scan order, not lexical name order. `%`/`_` remain
    wildcards, ASCII case is folded and Unicode case is not. `limit: i64` defaults to 30; 0 means none, negative
    means unbounded. Every hit carries the full node and score 1.0. Eligible reader calls use the store-owned
    in-memory name index; other calls keep the native scan (see Name-substring index below);
  - `dominant_file() -> Result<Option<DominantFileResult>, StoreError>`: all files ranked by in-file edges descending,
    then path; store filters indexed generated flags, shared **wide** `is_test_file` (tests/examples/samples/fixtures/
    benchmarks/demos), singular `__test__/` folders and shared generated paths. Candidate batches of 20 continue
    until two survive. None below 20 edges; otherwise file/count and useful runner-up count (0 if absent);
  - `generated_paths_among(paths: &[&str]) -> Result<BTreeSet<String>, StoreError>`: indexed generated flags only,
    deduplicated bounded lookups in chunks of 500; no column means no flags, so path-only filtering still works.
    A missing column is checked again on the next call. These three reads propagate database/decoding errors;
  - `nodes_by_file`;
  - `nodes_by_kind(kind)`: every node of a kind, by file, start line, id (byte-wise), no limit;
  - `distinct_node_names() -> Result<Vec<String>, StoreError>`: every distinct node name once, ascending by byte, read
    from `idx_nodes_name` alone; resolve's `StoreContext` builds its known-names set from it once per context;
  - `cobol_files_by_stem(member)`: COBOL `file` nodes named `<member>.<ext>`, ASCII case ignored, by file path (a
    range on `name_lower`);
  - `edges_out` / `edges_in (id, kinds)` in the fork's order; `edges_out_of` / `edges_into (ids, kinds)`, batched
    for traversal, by (endpoint, kind, `edges.id`) (on a `LayeredStore`, base rows before overlay rows on ties);
    `edges_of_kind(kind)`: every edge of a kind, base rows then overlay rows on a `LayeredStore`, each in `edges.id`
    order;
  - `pending_references_after(after_row_id, limit, prerequisites)`;
  - `pending_references_in_files_after(files, after, limit, prerequisites)`: the same rows restricted to
    `file_path IN files`, in row id order across chunks of 500 files (the fork's `getUnresolvedReferencesByFiles`
    chunk), keyset-merged; no files read nothing, a repeated file counts once (store-pending-refs-in-files);
  - `failed_references_named(tails)`: the failed references whose name tail is any of `tails`, each paired with its
    stored from-node, by name tail, row id; a reference whose from-node is not stored is left out (the fork's
    `failedRefsNamed`, an inner join; for tool-orphans); no tails read nothing;
  - `failed_references_with_full_name(names)` (`Store` only, not part of `ReferenceReads`): the failed references
    whose `reference_name` is exactly one of `names`, any kind, each paired with its stored from-node (one without a
    stored from-node is left out), by reference name, row id; no names read nothing. It finds what a tail cannot
    single out: an ObjC selector such as `doThing:with:` is parked under the empty tail, and a dotted path shares its
    tail with every path ending the same way. Served by `idx_unresolved_name` (callers-unlinked). On an overlay write
    handle (`LayeredStore::into_store`) it answers the stack's merged view in layered row ids, the same ids
    `failed_references_named` answers there;
  - `failed_references_from_nodes(ids, kinds)`: the failed references of `kinds` held by `ids`, by node id, row id
    (the fork's `externalConformances`, which fixes the kinds to implements and extends); no ids or no kinds read
    nothing;
  - `references_from(node_id, kinds)` and `references_from_nodes(ids, kinds)`: references of any status from one node
    or many, ordered by (node id,) reference name, row id; no kinds read nothing;
  - `file_by_path`, `all_files`, `file_hashes`;
  - `file_paths() -> Result<Vec<String>, StoreError>`: every indexed file path, ascending by byte, read from `files.path`
    alone (no language column, so no row is refused); a read-only handle keeps it by content revision; a
    `LayeredStore` answers the base's paths the overlay does not shadow plus the overlay's; resolve-base reads it
    beside `file_language_counts`;
  - `failed_parse_count() -> usize`: how many files the fork's getIndexHealth lists, as needing a re-index or as having
    parse errors (`shared::missing_symbols`; tools' count of the "failed to parse" files in rule 46's `not-indexed`
    reason). Store decodes only rows with no nodes or with errors (a clean file stores no errors). On a `LayeredStore`
    it counts the base minus the rows the overlay shadows, plus the overlay's own rows. On `FileReads` it is a
    provided method whose default decodes `all_files`, so outside implementers need no change;
  - `no_extractor_count() -> usize`: files stored with no symbols because no extractor reads their language (rule 46's
    `not-indexed`): no nodes, a `no_extractor` entry, and not marked by `shared::missing_symbols`, so it never
    overlaps `failed_parse_count`. A provided method on `FileReads` (the default decodes `all_files`); `Store` decodes
    only rows with `node_count = 0 AND errors IS NOT NULL`; `LayeredStore` takes the base's count, removes the
    shadowed paths' count and adds the overlay's;
  - `fallback_only_count() -> usize`: files read only by the fallback walker (rule 46's `not-indexed`): an errors
    entry with code `fallback_only`, not marked by `shared::missing_symbols` and not a no-extractor file, so it overlaps
    neither count above; no node-count condition, since a fallback-walked file keeps its nodes (`is_fallback_only`). A
    provided method on `FileReads` (the default decodes `all_files`); `Store` decodes only rows with `errors IS NOT
    NULL`; `LayeredStore` takes the base's count, removes the shadowed paths' count and adds the overlay's. Tools'
    `stored_not_indexed_count` (tool-support `completeness/`) adds it to the two counts above;
  - `metadata(key)`;
  - `is_name_segment_vocab_empty() -> bool`: a reader may ask; a missing table is empty;
  - `name_segment_vocab_after(after, limit) -> Vec<(segment, name)>` (S-167): at most `limit` vocab rows after the
    `(segment, name)` pair `after` (`None` starts), in `(segment, name)` order, paged by key (`segment > a OR (segment
    = a AND name > b)`; an empty page is the end). No join to nodes, so stale rows are kept, as the fork counts them; a
    reader may ask; a missing table is empty. Also the trait `SegmentVocabReads` (below);
  - `node_catalog_after(after_row_id, limit)`: at most `limit` nodes with a row id above `after_row_id`, in row id
    order (the order nodes were first stored), each as a `CatalogNode` (row id, id, name, qualified name, kind,
    language, file path; no other column read). A keyset seek on the unique index on `nodes.row_id` (the declared column equal to the rowid): start at 0, pass each page's last
    `row_id`, an empty page is the end. Pages are separate reads; a caller wanting one consistent catalog checks
    `revision` before and after;
  - `node_catalog_of_file(path)`: the same for one file's nodes, in row id order;
  - `revision()`: the change stamp (see Invariants), 0 before any commit;
  - `content_revision()`: the content stamp (see Invariants), 0 before any commit that changed index rows;
  - `max_edge_id() -> i64`: the greatest id of a stored edge, or 0 with no edges (not the allocation sequence).
  - `resolution_edges_by_source_language(language) -> Vec<ResolutionEdge>`: edges from stored source nodes of that
    language, excluding `contains` and heuristic provenance, keeping null provenance. Missing source nodes are
    excluded; target nodes need not exist. Each result carries the stored edge id, source file and source language.
    Order is unspecified, as in the fork's query.
  - `imports_into(target_id, except_file) -> Vec<ImportInto>`: import edges into a target from stored sources in
    other files, with source file/language and `metadata.refName` as SQL TEXT (a decoded string, or compact JSON
    text for an array/object; numeric, boolean, null, missing and malformed values give `None`). No target join,
    provenance filter or deduplication; duplicate importer rows are retained and order is unspecified.
  - `resolution_edges_through(file_path, names) -> Vec<(ResolutionEdge, String)>`: resolution edges from stored
    sources in the file with stored targets, returning each target's file beside its edge. The fork's
    `THROUGH_NAMES` matches extracted `refName` exactly against text names, or its nonempty first-dotted prefix;
    numeric scalars are coerced only by the dotted-prefix branch, as in SQLite. Excludes `contains` and heuristic
    edges, retains null provenance, and has unspecified order. Empty names read nothing.
  - `resolution_edges_by_target_name(names, per_name_ceiling, counted_up_to_edge_id) -> Vec<ResolutionEdge>`: the
    fork's `getResolutionEdgesByTargetName` (the stale-edge rebind's read): edges into nodes named one of `names`
    (exact), without `provenance` `heuristic`, each with its `edge_id`, source file and source language. A name with
    more than `per_name_ceiling` edges (the fork passes 500) is left out whole; with `counted_up_to_edge_id`, only
    edges up to that id count, and a name none of whose edges count is left out (the fork's `GROUP BY` gives it no
    row). An edge whose source node is not stored counts but is not returned (the fork's join). A repeated name is
    read once (the fork would return its edges twice across its chunks). Ordered by name as `kept_target_names`
    gives them (byte-wise up to 500 names; past that, the fork's 500-name chunks, each sorted), then target node
    row, edge kind, edge id: the fork's query has no `ORDER BY`, and this is the order its plan walks (the sorted
    `IN` list, `idx_nodes_name`, `idx_edges_target_kind`), made explicit. No joins in the Kit, so three reads: the target
    nodes by name, the edges into them, their source nodes.
- The layered read API (R-24 D4), re-exported from the crate root: `IndexRead`, which has as supertraits `IndexLayer`
  (`layer_id`, `revision`, `content_revision`, `last_indexed_at`) and the seven part traits `NodeReads`, `EdgeReads`,
  `FileReads`, `ReferenceReads`, `CountReads`, `CatalogReads` and `StatsReads`; and `LayerId` (a layer named by its database file). `SegmentVocabReads`
  (`name_segment_vocab_after`) is a read trait of its own, outside `IndexRead`, on `Store` and `LayeredStore`: generic
  code over a single or layered store that reads the vocab bounds `IndexRead + SegmentVocabReads`. Each method
  has the `Store` method's signature; `Store` implements them all as the single layer by delegating, and the traits
  are object-safe. Callers move from `&Store` to `&dyn IndexRead`, a generic `T: IndexRead`, or one part trait;
  inherent methods still win method lookup, so existing calls are unchanged.
- The layered write API (R-24, store-index-write), re-exported from the crate root: `IndexWrite`, which has as
  supertraits the five part traits `FileWrites` (`write_batch`, `replace_file_rows`, `delete_file_rows`), `EdgeWrites`
  (`delete_edges_by_key`, `max_edge_id`), `ReferenceWrites` (`park_references_by_key`, `delete_references_by_key`,
  `requeue_parked_references`, `requeue_parked_references_by_language`, `requeue_retryable_parked_references`,
  `replace_edges_by_key_with_references`), `MetadataWrites` (`set_metadata`; `LayeredStore`'s refuses
  `BASE_CONTENT_REVISION_KEY` with `StoreError::PinBySetMetadata`) and `SynthesisWrites`
  (`replace_synthesized_edges`); `Store` implements each by calling its inherent method. Rows are named by key, not
  rowid: `EdgeKey` (source, target, kind, line, col; `From<&Edge>`) and `ReferenceKey` (from_node_id,
  reference_name, reference_kind, line, col; `From<&UnresolvedReference>`). A reference key names every identical
  duplicate row together (the table has no unique constraint on those columns, S-120). The rowid forms
  (`delete_edges_by_id`, `delete_references_by_row_id`, `park_references`, `replace_edges_with_references`,
  `persist_resolve_batch`) are inherent on `Store`. On the overlay write handle they take layered row ids, act on the
  merged view and write only the overlay. A base reference they name is copied into the overlay with its whole key
  group and its key hidden, in the write's own transaction. A base edge is hidden by its key. No base row id is
  written into an overlay.
- The overlay (R-24 S3), re-exported from the crate root: `LayeredStore` with `create(overlay_path, Box<dyn
  OverlayBase>)` and `open(overlay_path, Box<dyn OverlayBase>)` (the overlay opened as writer over its base),
  `open_reader(overlay_path, Box<dyn OverlayBase>)` (read-only, as `Store::open_reader`: no Kit `open`; a missing
  file is `NoIndex`, a file not marked as an overlay `NotAnOverlay`, another schema version
  `SchemaVersion`, contention past the busy timeout the retryable `StoreError::Kit`; every write is `ReadOnly`,
  refused before any base read), `base_pin`, `clear_overlay_removing(removed: &[&str])` (clears and unpins in one
  transaction, and deletes the overlay's metadata row for each key of `removed`; a reserved key is
  `ReservedMetadataKey` before anything is deleted; the layer kind and other metadata stay), `write_batch_with_metadata` (a batch and metadata in one overlay transaction), `write_batch_pinned` (a batch
  and the pin in one), `own_metadata(key)` (the overlay's own value for the key, `None` when the overlay has none, never the
  base's; pin checked, `StoreError::StaleLayer`), `relabel(branches: Vec<String>)` (consumes the view and replaces
  the branch names of its pinned graph layers in memory, root first; identities and the own layer stay; opens no file
  and makes no SQLite call; a non-graph layer consumes its position unchanged; a count other than the pinned depth is
  `StoreError::Unreadable` with the view's own path and the reason `<n> branches for <depth> pinned layers`, before
  any label changes; on a shared base every holder sees the new labels) and `into_store` (below). `OverlayBase`
  (`IndexRead + SegmentVocabReads + SyncReads`), sealed by `LayerDepth`, `LayeredRowIds` and `LayerBranches` (the
  relabel step down the chain), implemented by `Store` and `LayeredStore`. `SyncReads` (`metadata`,
  `distinct_node_names`, `pending_references_in_files_after`, `has_synthesized_edges_touching_file`,
  `was_synthesis_input`) is the reads a sync makes beyond `IndexRead`; `Store` calls its inherent methods and
  `LayeredStore` answers the merged view (`metadata`: the overlay's key, else the base's); `LayeredStore::own_metadata`
  reads the top layer alone. `set_metadata` refuses `BASE_CONTENT_REVISION_KEY` with `StoreError::PinBySetMetadata`:
  the pin is written by `create`, by `write_batch_pinned`, and by a `write_batch_with_metadata` or
  `finish_index_job_removing` whose metadata carries it.
  `LayeredStore` implements `IndexRead` and `IndexWrite` as a stack: reads merge the
  layers and hide what the overlay shadows, writes go to the overlay by key. The segment vocab is the union of base and overlay rows, each pair once, in
  `(segment, name)` order, with nothing shadowed (S-167: it has no file key); the pin is checked first, as for every
  layered read. `create` pins the base's content revision
  and refuses an existing path (`LayerExists`); a read before `write_batch_pinned` (or a `write_batch_with_metadata`
  carrying the pin) on a moved base is `StaleLayer`. Layered row ids
  are `depth << 40 | rowid`. `max_edge_id` on a stack is `encode(depth, overlay's highest edge id)`. It is above every
  base id and below every overlay edge written later, so a rebind's `counted_up_to` counts what one index's watermark
  counts (server spec rule 11).
  A removal deletes overlay rows only: the removed key's `own_metadata` is then `None` and the merged `metadata`
  answers from the next layer down that holds it, else the base (server spec rule 46). A sync that needs a layer's own count or
  value reads it with `own_metadata`, never the merged `metadata`.
  `LayeredStore::into_store` turns a stack into the overlay write handle, a `Store` whose methods with a layered-trait
  counterpart answer the merged view or write the overlay only, never the base; its connection is the overlay's. The
  row-id writes (above) and the resolution-edge reads (`resolution_edges_by_source_language`,
  `resolution_edges_by_target_name`, `resolution_edges_through`) and the failed-reference reads
  (`failed_references_named`, `failed_references_with_full_name`) take and hand out layered row ids.
  `write_batch_with_metadata` writes a batch and metadata in one overlay transaction; `write_batch_pinned` writes a
  batch and the pin in one.
  `store::layer_file::LayerFileReads` and `LayerFileWrites` are the traits sync's catch-up reads and writes the layer
  records through (below), on the layer handle and on `LayeredStore`; on a `Store` with no layer each call is
  `NotAnOverlay`. Reads: `layer_identity`, `layers_below_nearest_first`, `search_totals`, `held_paths`,
  `tombstones`, `pairs_of_layer_nodes`, `pairs_of_base_nodes`, `edge_overrides`, `reference_overrides`, `hides`.
  Writes, each one layer transaction: `replace_held_paths`, `replace_node_pairs`, `replace_edge_overrides`,
  `replace_reference_overrides`, `drop_own_edges`, `retarget_own_edges`, `drop_edge_overrides`,
  `drop_reference_overrides`, `retarget_edge_overrides`, `retarget_reference_overrides`, `drop_override_causes`,
  `replace_layers_below` (a pin move under the incomplete mark), `write_search_totals`.
  An overlay's copy of a base reference carries `unresolved_refs.copy_ordinal`, the base row's index among the base's
  `references_from` rows of its key. A copy answers under the id of the base row at its ordinal. A row without one is
  the overlay's own and keeps its layered id. Deleting a copy hides its base row and moves no other. The ordinal is not
  a base row id.
  Where it answers differently from one full store (server spec rule 11, named limits): a synthetic node id written at
  two paths, then deleted at the old one, hides that node's base edges; `nodes_by_name_substring` ties of equal length
  put a re-homed node at the overlay's scan position; and the requeue scan misses references whose `from_node_id` is
  not a node.
  `failed_references_named` and `failed_references_with_full_name` pair each failed reference with its from-node on
  the merged view, so a base reference whose from-node only the overlay holds is paired with that node (server spec rule 11).
  A `files` row whose `content_hash` equals the base's record at its path, with no nodes of the batch at that path, is a
  stat record: it replaces the base's file record and leaves the base's nodes, edges and references there visible
  (`content_paths`, `stat_paths`). Any other row content-shadows its path. A path deleted first (`delete_file_rows`, or
  `replace_file_rows` with no content row for it) is tombstoned and stays content-shadowed even when a same-hash row
  follows. The stat refresh (`refresh_stats`) writes back every merged candidate; over the handle each unchanged one is
  a stat record.
- Graph identity and the layer file (format 15, SPEC rules 56 and 77):
  - `store::identity::graph_identity(&GraphIdentityFields) -> String`: the SHA-256, lowercase hex, of rule 77's
    fields (`store_format`, `extraction_version`, `repository`, `commit`, `scope_digest`, `parent` (empty for a
    root), `outside_inputs_digest`), each preceded by its UTF-8 length as 8 bytes big-endian. Also
    `IdentityRecord`, `RecordedIdentity`, `OwnGeneration { folder, index_folder, generation }` and
    `OwnGenerationInputs { scope_digest, outside_inputs_digest, sparse_membership }`.
  - A graph's file is `<state>/graphs/<identity>.db`; an own generation's is `<index folder>/ccting-own-<n>.db`,
    `<n>` canonical decimal. Each file records its identity (`graph_identity` or `own_generation` table), and every
    open of an identity-named file checks the record against the name: a mismatch, or no record, is
    `StoreError::IncompatibleStore { path, expected, found }`. The `Store` opens never pick a generation number: the
    path names it (the registry's `prepare_own_generation` hands out the next one).
  - `Store::open_graph_reader(state_dir, identity)` and `LayeredStore::open_graph_reader(state_dir, identity, base)`
    open `graphs/<identity>.db` for reading: no file is `NoIndex`, another recorded identity `IncompatibleStore`.
  - A layer records its node pairs (`layer_node_pairs`: layer node, base node), held paths with their blob
    (`HeldPath { path, blob_id }`), the layers below (`LayerBelow { depth, identity, commit, scope_digest }`) and
    its edge and reference overrides with their causes (`OverrideCause::{Name, ModuleConfigurationFile,
    UnpairedNode}`). An edge below into a paired node reads as an edge into the layer's node. An override is
    dropped with its last cause (`drop_override_causes`).
  - Publication files: `Store::seal_graph_file(self, named)` and `LayeredStore::seal_graph_file(self, named)` consume
    the writer: TRUNCATE checkpoint, close, `-wal` empty (else `StoreError::NotCheckpointed { path }`), sync, rename
    the file and its search index file to `named` and `search_index_file_path(named)`, sync both folders (Unix),
    both read-only; a reader is `ReadOnly`, an existing target `LayerExists`, refused before anything is written.
    `LayeredStore::seal_generation_file(&self)` checkpoints and syncs an own generation in place, left writable.
    `snapshot_graph(&self, dest)` (`Store`, `LayeredStore`) copies a checkpointed graph and its search index file
    to `dest` (a writer under SQLite's write lock, a sealed reader without one; an existing `dest` is
    `LayerExists`); the copy is writable, its identity cleared for a preparing path and rewritten for a
    `ccting-own-<n>.db` one.
- `store::registry` (SPEC rules 77 and 80): `Registry` (Send + Sync) over `<state>/ccting-graphs.db`, kit
  `tessera.registry`, registry version 1. Each write is one transaction that advances a revision counter.
  - `Registry::open(state_dir)` never creates: a missing, zero-byte or unversioned file is `NoIndex`, another
    version `SchemaVersion`. `Registry::open_rebuilding(state_dir, now)` is the builder's: a registry that cannot be
    read is made again (removed first when present), recording `RegistryState.rebuilt_at`. A registry file removed
    or replaced while open is `StoreError::RegistryReplaced { path }` on every later call.
  - `read() -> RegistryState { graphs, branches, own_layers, jobs, rebuilt_at }`, with no transaction and no lock:
    revision, tables, revision again; three tries that all moved are `StoreError::RegistryUnsettled { tries }`.
  - Graphs: `prepare_graph(&PreparingGraph) -> (graph_id, preparing path)` (ids never reused),
    `add_graph_branch`, `set_graph_state(graph_id, StoreState, Option<identity>)` (an identity names the file
    `graphs/<identity>.db`; another recorded identity is `IncompatibleStore`), `set_branch_newest(&BranchNewest)`.
  - Own layers: `prepare_own_generation(&OwnLayerKey, pins) -> n` (the next number for the key, from 1, never
    reused), `set_generation_state`, `set_current_generation`.
  - Jobs and use: `queue_job(&JobTarget, needs) -> job_id`, `end_job`; `record_use(&StoreRef, at)`,
    `record_unreferenced(&StoreRef, since)`. An unknown graph, own layer, generation or job is
    `StoreError::NotInRegistry { what }`, with nothing written.
  - `publish(&Publication) -> PublishOutcome`, one transaction: a graph becomes published and each branch whose tip
    is at its commit gets its newest moved (`Published`), else `KeptWithoutPointer`; a generation whose chain
    matches its pins becomes published and current (`Published`), else it is discarded (`Discarded`). A store not
    in `publishing` is `NotInRegistry`. `discard_store(&RegistryStore)`: to `retiring`, the files removed, then the
    row.
  - Recovery (rule 80): `recovery_findings() -> Vec<RecoveryFinding>` (`Preparing`, `PublishingFinished`,
    `PublishingUnfinished`, `Retiring`, `MissingFile`, `UnnamedFile`, `Unadopted`), read-only;
    `remove_unnamed_file(path) -> bool`. After a rebuild: `adopt_graph(file, now) -> graph_id` records a graph file
    by its own record; `adopt_own_layer(&OwnLayerKey, now) -> Option<u64>` records one folder's generations and
    makes the highest finished one whose pins are adopted current.
    `remove_own_layer(&OwnLayerKey) -> Result<Vec<PathBuf>, RetireOutcome>` (inside the store's `Result`) removes an
    idle own layer's records and answers its files to delete; while a lease on any of its generations or a folder job
    protects the layer it refuses with `Leased` or `NeededByJob` and deletes nothing. An own layer has no registry
    hold.
  - Records: `GraphRecord`, `OwnLayerRecord`, `GenerationRecord`, `JobRecord`, `BranchNewest`, `BranchTip`,
    `StoreState` (`Preparing`, `Publishing`, `Published`, `Retiring`).
- BM25 counts (S-90, S-94), `StatsReads`: `search_totals(shadowed) -> SearchTotals { documents, tokens }`,
  `term_document_counts(terms, shadowed)` and `prefix_document_counts(prefixes, shadowed)` (maps keyed by each
  distinct term or prefix; a node counts once per prefix; the empty prefix counts nodes with any token). Each counts
  one layer's live nodes outside the `shadowed` files, so layers add up. Phrase document frequency is search's (S-94).
  While the counts are pending (a new index, from its writer open until
  `fill_search_counts` commits) they return `StoreError::Unreadable`. `store::node_search_tokens(&Node)` gives
  the FTS5 `unicode61` tokens (from `fts-tokens`) the counts are built from; search's writer uses it too (charter
  rule 6).
- Counts: `counts() -> GraphCounts { nodes, edges, files, pending_references }`; `node_kind_counts`,
  `edge_kind_counts`, `file_language_counts`, `parsed_file_counts() -> Vec<(Language, files, parsed)>` (a file is
  parsed when its `node_count > 1` or it has a node whose kind is not `file`; ordered by `Language::as_str`);
  `failed_parse_count() -> usize`, `no_extractor_count() -> usize` and `fallback_only_count() -> usize` (the file
  reads above). `node_kind_counts`, `edge_kind_counts` and `file_language_counts`, plain and layered, answer
  `StoreError::Row(RowError::UnknownValue { column, value })` when a row holds enum text the enum does not know, as
  `all_files` does, and never drop the row; on a clean index this costs one `COUNT(*)` beside the per-value counts.
- Types: `StoreError::{Kit, Row, Wsl, NoIndex, InvalidPath, Unreadable, SchemaVersion, ReadOnly, OverlayNeedsBase { path },
  StaleLayer { layer: LayerId, pinned: Option<u64>, base: u64 }, NotAnOverlay { path }, LayerExists { path }, PinBySetMetadata,
  ReservedMetadataKey { key }, MetadataSetAndRemoved { key }, IncompatibleStore { path, expected, found },
  NotCheckpointed { path }, NotInRegistry { what }, RegistryUnsettled { tries }, RegistryReplaced { path }}`,
  `StoreBatch`, `BatchReport`,
  `ReplaceReport`, `ResolveBatchReport`, `GraphCounts`, `CatalogNode`, `ResolutionEdge { edge_id, edge,
  source_file_path, source_language }`, `ImportInto { file_path, language, ref_name: Option<String> }`,
  `NameSubstringOptions { kinds: Vec<NodeKind>, languages: Vec<Language>, limit: i64, exclude_prefix: bool }`,
  `NameSubstringMatch { node: Node, score: f64 }`,
  `DominantFileResult { file_path: String, edge_count: usize, next_edge_count: usize }`.
- `StoreError::is_busy()`: true when another connection held SQLite's lock past the busy timeout (the Kit's
  `BackendError` carrying SQLite's `database is locked`; the Kit has no kind of its own for it, and no Kit change is
  made). The call may be retried once the other writer is done. False for every other error.
- `store::schema`: `store_schema()`, `STORE_KIT_ID` (`tessera.store`), `STORE_SCHEMA_VERSION` (15), and the overlay's
  `project_metadata` keys and values `LAYER_KIND_KEY`, `LAYER_KIND_INDEX`, `LAYER_KIND_OVERLAY` and
  `BASE_CONTENT_REVISION_KEY` (`LayeredStore::create` writes `LAYER_KIND_KEY` and `BASE_CONTENT_REVISION_KEY`;
  `write_batch_pinned` and `write_batch_with_metadata` rewrite the pin in an overlay write transaction, and
  `set_metadata` on a `LayeredStore` or its `into_store` handle refuses it with `StoreError::PinBySetMetadata`).
- `store::location`: `database_path(project_root)`, `DATABASE_FILENAME` (`ccting.db`),
  `remove_database_files(db_path)`, `sidecar_path(db_path, suffix) -> PathBuf`: the database path with `suffix` added
  to its file name (`ccting.db` and `-wal` give `ccting.db-wal`); `remove_database_files` names the `-wal` and `-shm`
  files with it, and it is public for sync, which has no call to it yet; the fork's `directory.ts` helpers
  (store-is-initialized, S-17, S-49):
  `code_graph_dir(project_root) -> PathBuf`, `is_initialized(project_root) -> bool`,
  `has_schemaless_db(project_root) -> bool`, `has_foreign_db_file(project_root) -> bool`,
  `has_key_refused_db_file(project_root) -> bool` (store-foreign-db-key-refused, S-635): whether the index file is a
  readable nonempty file the Kit refuses to open over an estate key; on the EE Kit a non-SQLite file and an encrypted
  index whose `db.key` is lost answer the same,
  `create_directory(project_root) -> io::Result<()>` (with the data folder's standard `.gitignore`: a Ting comment line and a bare `*`, no `!.gitignore`),
  `remove_directory(project_root) -> io::Result<()>`. Each of `database_path`, `code_graph_dir`, `is_initialized`,
  `has_schemaless_db`, `has_foreign_db_file`, `has_key_refused_db_file`, `create_directory` and `remove_directory` has
  an `_in(project_root, folder: Option<&str>)` form (spec rule 39: a CLI request's own index folder) that takes the
  data-folder name as `CCTING_DIR` would carry it. None or blank gives the default folder (`.ccting`, or
  `.ccting-wsl` for a fresh project on a Windows drive under WSL); an invalid name falls back to `.ccting` with the
  one warning. The plain form is its `_in` form called with `CCTING_DIR`; and (store-dir-name-public) `code_graph_dir_name() -> String`,
  the fork's `codeGraphDirName()`: `CCTING_DIR` read on every call and validated as `database_path` validates it,
  without the per-project WSL choice, and `DEFAULT_CODEGRAPH_DIR` (`.ccting`).
  And (store-subproject-roots, ordered in S-150 item 2) `find_indexed_subproject_roots(root, home, SubprojectScanOptions) -> Vec<PathBuf>`,
  the fork's `findIndexedSubprojectRoots`: the indexed sub-project roots beneath a workspace root. It returns nothing
  when `shared::sensitive_path::unsafe_index_root_reason(root, home)` refuses the root. Otherwise it walks depth-first
  in `read_dir` order, bounded by `max_depth` (the root's children are level 1; default 4) and `max` (default 64). It
  skips hidden names and the fork's `SUBPROJECT_SCAN_SKIP` names, does not follow symlinks, and stops descending at
  the first indexed directory. `find_indexed_subproject_roots_in(root, home, SubprojectScanOptions, folder:
  Option<&str>) -> Vec<PathBuf>` is the scan itself: it tests each child in the data folder `folder` names
  (`is_initialized_in`), and at every level also skips any child named as that data folder (`folder` trimmed and
  validated, else `.ccting`), so a project whose own directory has that name is not returned.
  `find_indexed_subproject_roots` is that form called with `CCTING_DIR`. `looks_like_project_root(dir) -> bool`: whether any of the fork's workspace manifests
  exists in `dir`. It is the caller's gate, as in the fork's planFrontload; the scan does not apply it.
  Graph files (rule 77): `registry_file_path(state_dir)` (`<state>/ccting-graphs.db`),
  `graph_file_path(state_dir, identity)` (`<state>/graphs/<identity>.db`), `preparing_graph_file_path(state_dir,
  graph_id)` (`<state>/graphs/preparing/<graph_id>.db`, never name-checked at open),
  `own_generation_file_path(index_dir, n)` (`<index_dir>/ccting-own-<n>.db`), `own_generation_numbers(index_dir) ->
  io::Result<Vec<u64>>` (the numbers of the canonical `ccting-own-<n>.db` files there, ascending; a missing folder
  gives none), `search_index_file_path(store_file)` (`<folder>/<stem>.search.db`; store renames, copies and removes
  it beside its store file when present, and writes none itself yet).
- `store::wsl`: `WslSharedIndexError`.
- `store::reference_tail`: `reference_name_tail(name, kind)`, `module_tail(path)`, `member_tail(name)`;
  `import_path_keys(path)` takes the last two raw slash-separated segments (folder then file), raw name then stem,
  deduplicated in insertion order. Empty segments and trailing slashes are not normalized away.
  `module_reference_keys(path)` prefixes those keys with `module:`; only an exact `__init__.py` basename also adds
  the nonempty, not-yet-present third-from-last raw segment before prefixing.
- `store::row`:
  - `SqlValue`, `ColumnSource`, `RowError`, `ABSENT_COORDINATE`;
  - the `*_to_columns` / `*_from_row` pairs for `Node`, `Edge`, `FileRecord`, `UnresolvedReference`;
  - `catalog_node_from_row`, the catalog's projected `nodes` row (with the declared `row_id`, never SQLite's `rowid`,
    which the EE Kit refuses to project, S-190) as a `CatalogNode`;
  - `storage_values` / `sql_row`, the converters to and from the Kit's `TypedValue`.
- `store::WAL_HEAL_THRESHOLD_BYTES` (`LazyLock<u64>`): 64 MiB, or `CCTING_WAL_HEAL_MB` read once per process. `store::resolve_wal_heal_bytes(Option<&str>) -> u64` follows the fork's `Number()` rules: trimmed, decimal/exponent and `0x`/`0o`/`0b` forms accepted; a finite value > 0 gives floor(n x 1 MiB) bytes, saturating at the top of `u64`; anything else gives 64 MiB.
- `Store::wal_size_bytes() -> u64`: the WAL's size as PersistenceKit reports it (`StorageIntrospection::stats`): 32 + frames x (page_size + 24), 0 with no frames or when stats fail. `GraphCounts` is unchanged.
- `Store::truncate_wal(&self) -> TruncateOutcome` (writer only): one TRUNCATE checkpoint through PersistenceKit, stopped
  before VACUUM. `store::TruncateOutcome::Checkpointed` means the TRUNCATE ran; it may have been busy, so it does not
  mean the WAL is empty. `Refused` means the result did not show that a checkpoint ran: the store is a reader (no Kit
  maintenance), a write transaction is open on the same Store, or the Kit refused. It takes the connection lock, so it
  never overlaps the connection swap inside `Store::reconnect`.
- `Store::fold_wal(&self) -> Result<(), StoreError>` (writer only, else `ReadOnly`): folds the WAL into the database
  and truncates it, through the Kit's bulk-write bracket closing on an empty block. Inside an open `with_cold_build`
  it does nothing (that bracket's close folds). A connection holding a read transaction makes it stop short after the
  writer's busy timeout, still `Ok`; `wal_size_bytes` shows the result. Call it outside any write transaction. No
  production caller yet (resolve calls it at its pool-idle boundary when its order lands).
- `store::checkpoint_wal_only(&dyn Storage) -> Result<MaintenanceReport, MaintenanceError>`: the Kit's maintenance
  cancelled after its WAL checkpoint, so VACUUM never runs (S-63; moved here from `shared` by S-86). It returns the
  Kit's raw result: `Err(Cancelled { at_phase: Vacuum })` is the only answer that proves the checkpoint ran; each caller
  keeps its own reading of it (K-39). Store's WAL heal and the search base build use it.

## WAL heal

- A writer open (`open_writer`, `open_writer_with_busy_timeout`) reads the WAL size once from the Kit's stats on its own connection after the Kit's `open` and the version checks. Over the threshold, it starts one background thread. A failed open starts nothing. A reader never heals (the fork's read-only open does no WAL maintenance, `db-index.ts:222-226`).
- The thread opens its own Kit connection (2 s busy timeout) and runs up to three passes, 300 ms apart, stopping once at or below the threshold. Each pass is `Storage::perform_maintenance` cancelled at the Vacuum boundary, so only the Kit's `wal_checkpoint(TRUNCATE)` runs, never VACUUM. A busy checkpoint, a disk-capacity refusal, NotQuiescent, or a backend failure is a no-op pass; the next writer open retries. A heal never fails an open.
- Heals are single-flight per path in one process. `close()` and dropping the writer wait for a started heal; that can take seconds when another connection pins the WAL, and only when the opening WAL was over the threshold.
- Known differences from the fork: `journal_size_limit` is the Kit's own 64 MiB on every connection (Kit issue 18), the store sets none, and the fork test for it is not ported; no PASSIVE fold (the Kit's TRUNCATE folds); the WAL size is frame-derived (header-only reads 0, a torn frame is floored, exact to 2^32-1 frames); the disk-capacity precondition has no fork counterpart.

## Internal map
- `schema/`: one file per table, `store_indices.rs`, `bulk_window_indexes.rs`, `cold_write_indexes.rs`,
  `store_schema.rs`, the kit id, the version (15) and `fresh_store_ddl.rs`, the one DDL step from nothing to 15
  (no migration ladder; `is_older_store_version` picks the older files a writer open refuses). The format 15 layer tables:
  `graph_identity`, `own_generation`, `layers_below`, `layer_node_pairs`, `layer_held_paths`,
  `edge_override_causes`, `reference_override_causes`, `hidden_totals`, `layer_search_totals`, beside
  `path_tombstones`, `edge_overrides` and `reference_overrides`. The registry's schema (`registry_schema`, kit
  `tessera.registry`, version 1) and its `registry_*_table.rs` files sit here too, crate-private.
- `identity/`: `graph_identity` and its field, record and generation types. `layer_file/`: the layer record types
  and the `LayerFileReads` / `LayerFileWrites` traits.
- `database/`: one folder per part, one file per `Store` method or helper, each folder's `mod.rs` within roughly
  150 lines of code (charter rule 3, as R-10 measures it). Each folder's `mod.rs` `pub use`s its public types and `database/mod.rs` re-exports them,
  so paths outside stay `crate::...`. Helpers are visible to the whole of `database`
  (`pub(in crate::database)`), no further; other folders reach them by module path. `kit_storage`,
  `READER_BUSY_TIMEOUT_SECS` and `StoreError::is_not_a_database` are `pub(crate)`, visible to the whole store crate,
  because `location/probe_schema.rs` opens the index through the same Kit connection.
  `STATUS_BUSY_TIMEOUT_SECS` (`status_busy_timeout.rs`, at the `database/` root) is `pub(crate)`: the one zero
  busy timeout that `base/open_status_layer`, `registry/status_storage` and `location/status_probe_schema` open
  with. Status reads never wait: `location::status_is_initialized_in` and `Store::status_needs_rebuild` answer
  `Result<bool, StoreError>` and report a busy file as `Err` (`is_busy()`) without caching it in the schema memo;
  `Store::open_status_graph_reader` and `LayeredStore::open_status_graph_reader` open pinned graphs the same way,
  keeping the graph identity checks and branch naming of `open_graph_reader`. `LayeredStore::relabel` renames the
  pinned branches of an open status view in memory, so the status path never reopens the chain to relabel it, even
  while its files are locked. The registry's status read is
  `Registry::status_state` (`read_only_state` turns busy into `Ok(None)`).
  - `base/`: `store.rs` (the type, with the busy timeout its connection was opened with), `connection.rs` (the Kit
    storage, shared as an `Arc`, and its row interface, held behind a lock so the writer can replace them), `store_error.rs`,
    `is_busy`, `open_writer`, `open_writer_with_busy_timeout`, `open_reader`, `open_layer_reader`, `close`, `path`, `schema_version`, `with_cold_build`, `with_bulk_index_window`,
    `with_bulk_index_window_retrying` (the window's body with the BUSY retry, the wait passed in);
    helpers `kit_storage`, `kit_error`, `is_not_a_database`, `READER_BUSY_TIMEOUT_SECS`, `lock_connection`, `rows`,
    `storage` (the Kit's storage on the current connection, which runs `in_transaction`'s transactions),
    `require_writer`, `in_transaction`, `write_transaction`, `reconnect`, `window_busy_pause` (the retry's waits and bound); `ChangeCountingRows` (a `RowStore`
    wrapper that notes whether the work changed index content; `change_counting_rows_row_store.rs`) and its helpers
    `is_content_table` (the overlay's `path_tombstones`, `edge_overrides` and `reference_overrides` count as content too), `is_file_stat_column`, `update_changes_content`, `upsert_changes_content`;
  - `writes/`: `write_batch` (`store_batch.rs`, `batch_report.rs`), `delete_file_rows`, `replace_file_rows`
    (`replace_report.rs`), `park_references`, `requeue_parked_references`, `requeue_parked_references_by_language`,
    `requeue_retryable_parked_references` (helpers `retryable_parked_ids`, `retryable_receiver_rows`),
    `delete_references_by_row_id`, `persist_resolve_batch` (`resolve_batch_report.rs`),
    `delete_edges_by_id`, `replace_edges_with_references`, `set_metadata`, `write_batch_with_metadata` (helper
    `upsert_metadata`); the key-named twins `delete_edges_by_key`,
    `delete_references_by_key`, `park_references_by_key` and `replace_edges_by_key_with_references` (helpers
    `delete_edge_rows_by_key`, `reference_key_rows`, `parked_values`); helpers `write_rows` and
    `delete_rows_of_file` (the bodies `write_batch`, `delete_file_rows` and `replace_file_rows` share;
    `persist_resolve_batch` runs `write_rows` too), `delete_reference_rows` and `park_reference_rows` (the bodies of
    `delete_references_by_row_id` and `park_references`, which `persist_resolve_batch` runs too;
    `park_reference_rows` updates the references sharing one tail together, one `UPDATE ... WHERE id IN (...)` per
    tail per `IN_CHUNK` ids, since each Kit update call costs a pre-read, and a repeated row id gets its own update
    in input order), `reference_ids_in` (`unresolved_refs.id IN (ids)`, the row-id predicate `delete_reference_rows`,
    `park_reference_rows`, `requeue_parked_references_by_language` and `requeue_retryable_parked_references` build
    each chunk with),
    `delete_edge_rows`, `insert_nodes` (with the search counts and segment vocabulary of each node), `insert_edges`, `node_values`, `reference_values`;
  - `reads/`: the lookups of the public surface, from `node_by_id` to `metadata`, and
    `max_edge_id`, `resolution_edges_by_source_language` and `resolution_edges_by_target_name`
    (`resolution_edge.rs`), `imports_into` (`import_into.rs`) and `resolution_edges_through`;
    helpers `kept_target_names`, `edge_source_nodes`, `json_ref_name`, `through_names`;
  - `explore/`: name-substring options/matches, the reader-only name index and native LIKE fallback;
    dominant-file result, one-pass graph ranking,
    wide low-value filter, bounded generated-flag probes and the reader-only revision memo;
  - `counts/`: `counts` (`graph_counts.rs`), `node_kind_counts`, `edge_kind_counts`, `file_language_counts`, `parsed_file_counts`; helper
    `value_counts`;
  - `search/`: `node_catalog_after`, `node_catalog_of_file` (`catalog_node.rs`), `revision`, `content_revision`;
    helpers `catalog_rows`, `read_counter`, `bump_counter`, `read_revision`, `bump_revision` (both counters bumped
    by `base/write_transaction`), `revision_key`, `content_revision_key`;
  - `search_counts/`: the BM25 count rows, written with each node (`write_node_search_counts`, from `insert_nodes`)
    and deleted with its file (`delete_rows_of_file`: `search_lengths` by file path, `search_terms` by the file's node
    ids), and for a rewritten id; while the flag `search_counts_pending` is set, `insert_nodes` writes none and deletes
    no rewritten id's counts;
    the flag's marking (`mark_search_counts_pending`, at a new file's writer open), reading (`search_counts_pending`)
    and clearing (`clear_search_counts_pending`); `Store::fill_search_counts`; `Store`'s three `StatsReads` reads
    and `SearchTotals`;
  - `segment_vocab/`: the `name_segment_vocab` rows, written with each segmentable node (`insert_name_segments`, from
    `insert_nodes`, with `name-segments`' `split_identifier_segments`; `is_segmentable_kind`); `clear_name_segment_vocab`,
    `prune_name_segment_vocab`, `is_name_segment_vocab_empty`, `name_segment_vocab_after` and `heal_segment_vocab_if_empty_before`
    (`segmentable_names_after` pages its rebuild);
  - `layered/`: the read and write APIs' traits (one file each, `index_read.rs` and `index_write.rs` for the two
    composites) and `Store`'s single-layer impl of each (`store_*_reads.rs`, `store_*_writes.rs`,
    `store_index_layer.rs`), `LayerId`, and `SegmentVocabReads` (`segment_vocab_reads.rs`,
    `store_segment_vocab_reads.rs`);
  - `overlay/`: `LayeredStore` (`layered_store.rs`) and its lifecycle (`create`, `open`, `open_reader`, `base_pin`,
    `write_batch_pinned`, `clear_overlay_removing`, `relabel`), `OverlayBase` and its sealed `LayerBranches`, `ShadowedReads` (what the
    overlay hides), the merged reads and writes
    (`layered_*_reads.rs`, among them `layered_segment_vocab_reads.rs`, `layered_*_writes.rs`, `merged_*.rs`) and the layered row ids (`encode`, `decode`);
  - `keys/`: `EdgeKey` and `ReferenceKey`, each with its `From` conversion;
  - `synthesis/`: `replace_synthesized_edges` (`synthesis_replace_report.rs`), `was_synthesis_input`,
    `has_synthesized_edges_touching_file`; helpers `is_synthesized`, `synthesized_edges`;
  - `query/`: helpers shared by reads and writes: `query_mapped`, `text_eq`, `text_in_chunks`, `kinds_in`,
    `reference_kinds_in`, `ascending`, `projected`, `text_column`;
  - `registry/`: `Registry` and its records, one file per call (re-exported as `store::registry`);
  - `publication/`: `seal_graph_file`, `seal_generation_file` and `snapshot_graph` on `Store` and `LayeredStore`;
  - `test_store.rs` and `test_references.rs`, test-only fixtures, at the top of `database/`.
- `location/`, `wsl/`: ported from the fork's `src/db/index.ts`, `src/directory.ts`, `src/db/wsl-shared-index.ts`.
- `reference_tail/`, `row/` (`read/`, `write/`: one column convention per file).

## Invariants
- **Every column is `Int` or `Text`.** A reader that skips the Kit's `open` therefore decodes every row exactly.
  `store_schema_tests` guards this.
- **A reader writes no rows, schema or version:**
  - it checks that the file exists, because the Kit would create it;
  - it opens only through the Kit (`kit_storage`) with `READER_BUSY_TIMEOUT_SECS` (5 s). The Kit sets WAL on connect,
    so every file a reader has opened is WAL. SQLite manages the descriptors, so closing a connection keeps a live
    connection's POSIX locks (`crates/store/tests/store/reader_lock.rs`). A file SQLite refuses as not a database, or a
    readable nonempty file the EE Kit refuses over an estate key (`kit_open_error`), is `SchemaVersion { found: 0 }` (S-22); SQLite's lock held past 5 s is the retryable `StoreError::Kit` (`is_busy`,
    S-27); a non-UTF-8 path is `InvalidPath` and a WSL-shared I/O failure is `Wsl`; other connection failures
    (no permission, a corrupt first page, a symlinked path) are `Unreadable`;
  - it never calls the Kit's `open`, because that runs an `UPDATE` and waits for the writer's lock;
  - it reads the version with `current_schema_version_for`: a version other than `STORE_SCHEMA_VERSION` is
    `SchemaVersion` (0: no store version could be read). Its message names the version found and the version this
    Ting reads, with no remedy; 0's adds its explanation (`crates/store/src/database/base/store_error.rs`).
- **The location probe** (`probe_schema`, behind `is_initialized`, `has_schemaless_db`, `has_foreign_db_file`) opens
  the same Kit connection with the same 5 s timeout: a path that is not a regular file is unknown; a file SQLite
  refuses as not a database, or a readable nonempty file the EE Kit refuses over an estate key, is foreign; any other Kit error is unknown and counts as initialized; store version 0 is
  schemaless (no ledger table or no row for the Kit; a read failure is unknown, not schemaless); a version above 0 is initialized. Empty files are never opened. `is_initialized` (which `has_schemaless_db`
  asks first) also skips a file under 100 bytes and memoizes its answer by path, mtime and size; the probes
  `has_schemaless_db` and `has_foreign_db_file` run themselves are not memoized. `has_key_refused_db_file` does not go
  through the probe and is not memoized: it skips a missing or empty file, opens the same Kit connection, and answers
  true only when `kit_refused_foreign_file` matches the open error; classification is unchanged.
- **Known differences (S-49):** a stray rollback-mode or non-Ting SQLite file at Ting's own index path is
  switched to WAL when a probe or reader opens it (its header bytes and mtime change; SQLite may create `-wal`/`-shm`);
  a SQLite file with a `nodes` table but no store version is schemaless, not initialized; a corrupt file whose Kit
  connection fails is `Unreadable` to a reader, not `SchemaVersion { found: 0 }`; the Kit refuses a symlinked index
  path (`sqlite.rs:935-942`), so the probe answers unknown (counted as initialized) and a reader returns `Unreadable`.

  `crates/store/tests/store/kit_contract.rs` fails if any of these Kit behaviours changes, including the switch to WAL
  on connect (`the_kits_connection_switches_a_file_to_wal_on_connect`, kit_contract.rs:161).
- **Known difference (init on a schemaless file):** the builder's `init` request deletes a SQLite file left without
  the store's schema (`has_schemaless_db`) and builds a new index (`ready_root`, `crates/builder/src/builder/init_root.rs`),
  where the fork adds its schema in place. The Kit's open creates each table with `CREATE TABLE IF NOT EXISTS` and
  checks no existing table's layout (persistence_kit `sqlite.rs:660-661`, `2090-2104`), so a file that already holds a
  table with one of Ting's names, such as another tool's `nodes`, would keep that layout and the build would then
  fail. The CLI's `init` (cli-index `run_init.rs`) prints the fork's warning line and builds over the file in place,
  so it can still meet that failure (`docs/MOOT-KIT-ISSUES.md`, item 29).
- **One writer.** Each `write_batch` / `write_batch_with_metadata` / `delete_file_rows` / `replace_file_rows` / `park_references` /
  `requeue_parked_references` / `requeue_parked_references_by_language` / `requeue_retryable_parked_references` /
  `delete_references_by_row_id` / `persist_resolve_batch` / `delete_edges_by_id` / `delete_edges_by_key` /
  `delete_references_by_key` / `park_references_by_key` / `replace_edges_by_key_with_references` /
  `replace_edges_with_references` / `replace_synthesized_edges` is one `BEGIN IMMEDIATE` transaction (`Store::write_transaction`, run through the Kit's `Storage::transaction`).
  On the overlay write handle each is one transaction on the overlay file; the base is never written.
- **The revision moves with every committed write transaction, and only then.** `write_transaction` runs
  `bump_revision` after the work succeeds, inside the same transaction: one read and one upsert of the
  `project_metadata` row `revision` (decimal text). So each of the write transactions above that commits moves it
  by one (a `replace_file_rows` once, not once for its delete and once for its write), even one that changed no row (an empty batch, a path
  with nothing stored): a needless move costs a sidecar a check, a missed one a stale search. A rolled-back
  transaction or a failed `COMMIT` takes the new value with it. `set_metadata` is not a write transaction and does not
  move it; `write_batch_with_metadata` sets its metadata inside its one write transaction, so it moves it once. The first commit on a store starts it from the clock in microseconds, not 1, so an index discarded and
  rebuilt starts above every value the old one reached. An unreadable value is an error, never a restart.
  `revision_tests.rs`, `write_transaction_tests.rs` and `crates/store/tests/store/search_reads.rs` pin this.
- **The content revision moves only when a commit changed index rows.** The work writes through
  `ChangeCountingRows`; when it changed a node, edge, reference or BM25 count row (`search_lengths`, `search_terms`), or a file row
  beyond `size` and `modified_at`,
  `write_transaction` also runs `bump_counter` on the `project_metadata` row `content_revision`, in the same
  transaction (one more read and upsert, plus a pre-read per files upsert to compare). A stat-only refresh, an
  empty delete, `set_metadata` and a rolled-back or failed commit leave it where it was. Parking and requeuing
  references move it, as they change `unresolved_refs` rows (S-92). It is what an upper layer pins (D4);
  it is also the search sidecar's stamp (spec rule 56). It starts from the clock like `revision`.
- **Dominant-file memo (S-16).** The memo is a field on `Store`, keyed on `revision`, retained only on a reader
  (`writable == false`), including a None answer. Writers compute every time and see their own uncommitted rows;
  rolled-back answers cannot be cached. Construction starts empty and `reconnect` drops it. Metadata-only writes
  and rollbacks do not change the graph, so need not invalidate. The reader checks revision again after computing
  and retries across a commit, because the Kit separates the graph and flag reads. PersistenceKit exposes neither
  the fork's connection-local `total_changes()` counter nor transaction-state inspection; S-16 explicitly selects
  this reader-only memo rather than pretending `revision` is the fork's stamp. The answer matches fresh graph
  computation. `explore/dominant_file_tests.rs` pins all five amended cache behaviours.
- **Catalog order is `row_id` order (`row_id` equals the rowid).** A node upserted under a stored id keeps its row id; a file deleted and written
  again gets new, higher ones. The fork's `INSERT OR REPLACE` instead moves a node stored again without a delete to
  the end. A sync deletes a file's rows before writing its new ones (sync's `replace_bundles`), so on that path
  the orders agree; a stored id written again without a delete is where they differ.
  The catalog reads the declared `row_id`, because the EE Kit refuses to project a column the declaration does not
  name and `rowid` is not declared (S-190); `crates/store/tests/store/row_id_migration.rs` pins that `row_id` equals
  the rowid on a fresh store and after later writes.
- **A failed `COMMIT` never leaves a transaction open** (Kit issue 4, `docs/MOOT-KIT-ISSUES.md`). The Kit at the pin
  rolls the level back itself when `COMMIT` fails, so its depth matches the connection (`nest_commit`, Kit
  `sqlite.rs:1212-1254`). The store still replaces the writer's connection after a failed commit
  (`Store::reconnect`): closing the old one rolls back any transaction left on it and
  frees the write lock; the Kit's `open` then runs on the new one. The commit's error is still returned.
  `write_transaction_tests.rs` and `crates/store/tests/store/failed_commit.rs` force the failure with a foreign key deferred to
  `COMMIT`, added from a raw connection, and show the next write commits.
- **What the fork's SQL did that the Kit cannot:**
  - Nodes: insert, then upsert on a duplicate id. The last node of a repeated id in a batch wins. Empty id, name or
    file path is skipped.
  - Edges: a duplicate of `(source, target, kind, line, col)` is skipped and the first kept. An absent line or column
    is stored as -1 (`ABSENT_COORDINATE`) so the unique constraint folds coordinate-less edges.
  - Delete by file: explicit deletes replace `ON DELETE CASCADE`, except `synthesis_inputs`, whose DDL step
    (`fresh_store_ddl`) keeps the fork's `REFERENCES files(path) ON DELETE CASCADE`.
  - Store-written columns replace expression and partial indexes: `name_lower`, `member_tail`, `module_parked`.
  - `IN` lists are chunked at 30,000, under SQLite's 32,766-parameter limit.
- **Row conventions:**
  - a flag is written 1 or 0 and read as `== 1`, so a node flag or a file's `generated` written as `None` reads back
    `Some(false)`: the store always holds a known value, as `FileRecord::generated`'s doc says
    (`crates/store/tests/store/unknown_flags.rs`);
  - an absent optional is NULL (an edge's coordinates are the exception);
  - JSON is compact, keeps its key order, and reads as `None` when empty, malformed or of the wrong shape;
  - unknown enum text is `RowError::UnknownValue`.
- **The index file is `ccting.db`,** never the fork's `codegraph.db`, so both tools can index one project side by
  side.

## Name-substring index
- `nodes_by_name_substring` accelerates reader calls with a nonempty filter wholly within the fork's 13
  definition/callable/seed kinds, no language filter, and a nonempty pattern without `%` or NUL. Writers always
  use SQL, including inside their transactions. Patterns or parameter lists near SQLite's size limits also
  keep SQL and its errors. NUL-bearing names disable the index for that revision. U+FFFE/U+FFFF in a name
  also disable it, and those two scalars in a pattern retain SQL: SQLite LIKE decodes them as U+FFFD,
  whereas Rust literal/regex search does not.
- `build_name_substring_index` loads the supported names in one projected query per reader revision. ASCII-folded
  duplicate names share one NUL-separated haystack span and retain every node id, kind, scalar length and rowid.
  Literal words use string search; `_` uses a Unicode-aware matcher excluding the separator. Hits, not the whole
  graph, are sorted and rehydrated, preserving complete node values and score 1.0.
- **Tie-order choice and proof:** PersistenceKit has no EXPLAIN port. Rather than assume that all kind filters
  use the same plan, `name_substring_scan_order` calibrates once per exact kind-list shape per revision with an
  unordered `id, updated_at` projection and the kind predicate. Unindexed `updated_at` prevents the id-only
  covering-index trap: like `nodes.*`, the probe must fetch table rows. Leading-wildcard LIKE and NOT LIKE
  provide no index bounds. The order must equal either kind/file/start-line/id or rowid order; anything else
  keeps SQL. The SQL fallback performs length ordering and LIMIT in Rust, so those do not affect its native
  scan plan. The calibration is a name-free projection, not another load of the name haystack and not a scan
  per word. `crates/store/tests/store/name_substring_index.rs` compares exact ordered results with **full-row** LIKE SQL,
  across the fork's patterns, Unicode/ASCII cases, all/single/multiple/repeated kinds, prefix exclusion, and
  signed limits, under statistics proving both table and kind-index plans. It does not use id-only SQL as an oracle.
  `name_substring_acceleration_tests.rs` additionally checks the retained order for every oracle kind shape
  under both forced plans and counts absent-word reads to rule out silent SQL fallback.
- **S-16 lifetime:** `Store::name_substring_memo` is retained only on readers, keyed by `Store::revision`, including
  an unindexable state and per-shape unsupported orders. New stores start empty and reconnect clears it. Revision
  checks bracket building, order calibration and rehydration; a concurrent committed write retries the read so a
  mixed-commit answer is neither returned nor retained. Metadata-only changes and rollbacks leave the index valid.
  Sibling tests count the single name load across words and filter shapes, prove writer nonretention and rollback
  visibility, and inject commits after each read stage to prove retry and next-call visibility.

## Bulk load
- **No new API.** `StoreBatch` takes any number of files' rows, and the builder's `write_bundles` already gathers
  several bundles into one batch; how many is sync's `IndexOptions::files_per_batch`. Its default, 0, means 200 for a cold build through
  `build_project_index` (`init`, `index` and the builder) and 1 for a sync.
- **Advised bound, not enforced: at most 200 files (about 40,000 rows) per batch,** for sync's `files_per_batch`;
  `write_batch` checks no size. At 200 files a full build does half the work of
  one file per batch (table below), and a batch holds SQLite's write lock for about 2 s. Readers are not blocked
  (WAL); the bound limits the builder's memory (the gathered rows; `write_bundles` copies them) and how long a
  failed batch loses. 200 was the largest size measured.
- **A sync stays one file per batch:** a typical edit changes 1 to 5 files, and one file's delete and write cost
  about 60 ms of CPU (table below), almost all of it the delete's `COMMIT`. `replace_file_rows` does both in one
  transaction (one `COMMIT`; see Measurements).

## Measurements (`crates/store/tests/validation/measurement.rs`)
200,000 nodes, 600,000 edges, 4,000 files, release build, 2026-10-31. The machine was shared (load average about
50), so wall time swung by up to 2x between runs; changes were judged by instructions retired, which load barely
moves, with CPU time as a check.

| Write of the whole graph | instructions | CPU | wall |
|---|---|---|---|
| 1 file per batch (a sync; init and index before 2026-11-15) | 479 G | 79.0 s | 113 s |
| 10 files per batch | 447 G | 76.1 s | 99 s |
| 50 files per batch | 323 G | 51.9 s | 61 s |
| 200 files per batch | 241 G | 37.9 s | 40 s |

| Per file, on the full store | instructions | CPU | wall |
|---|---|---|---|
| `delete_file_rows` | 236 to 241 M | 43 to 45 ms | 61 to 76 ms |
| one-file sync: delete + write | 328 to 332 M | 59 to 63 ms | 84 to 114 ms |
| of which the write | 49 to 50 M | 7.5 to 9.2 ms | 8 to 15 ms |

One-file replace (`measure_the_one_file_replace`, a 200-files-per-batch store, 2026-10-31, load average 18 to
30): two rounds of 100 random files each, a sync as `delete_file_rows` + `write_batch` against the same sync as
one `replace_file_rows`, alternating on the same store.

| One-file sync, on the full store | instructions | CPU | wall |
|---|---|---|---|
| delete + write, two transactions | 311 to 322 M | 58 to 60 ms | 85 to 87 ms |
| `replace_file_rows`, one transaction | 297 to 299 M | 53 to 55 ms | 77 to 80 ms |

The replace costs about 5 % fewer instructions (one `COMMIT` and one revision bump fewer) and is never slower: one
transaction for the file is free, not a trade. The cost is still the delete's, as above.

Before this work, with the same code paths, the same write at 1 file per batch took 165.9 s wall and
`delete_file_rows` 86.7 ms (repeats of random files included).

Where a delete goes (a probe on the 200-files-per-batch store, CPU per file): `COMMIT` 36 ms, deleting the edges into
the file's nodes 11 ms, the edges out of them 2.2 ms, the nodes 2.2 ms, everything else under 0.3 ms. A sample of the
write shows `pwrite` and `pread` far ahead of everything else: with the 2 MB page cache the Kit then used (Kit issue 1; `kit_storage` now asks for 64000 KiB, not re-measured) SQLite
spills dirty pages to the WAL and reads them back. The edges into a file sit at scattered pages of the table and of
four of its five indexes, so the delete dirties many pages whatever order its statements take.

The revision bump (`measure_the_revision_bump`, a 200-files-per-batch store, 1,000 empty batches against 1,000
empty raw Kit transactions): **0.19 M instructions and 0.028 ms CPU per write transaction**, the bump's read and
upsert plus the pages it adds to the `COMMIT`. That is 0.4 % of a one-file write (49.7 M) and 0.06 % of a one-file
sync (329 M). The same run's 200-files-per-batch write measured 243.9 G against 241 G in the table, 1.2 % more;
the bump accounts for 4 M of the 2.9 G (20 batches), so the rest is a difference between runs, not the bump.
These figures predate the content revision. The bump step uses empty batches, which change no rows and so never bump
the content revision. The write and sync figures (243.9 G, 49.7 M, 329 M) are whole operations measured before it,
so they will move by its cost (a second bump and the files pre-read), which is not yet measured. Reading the whole catalog through a reader, 200,000 rows in pages of 10,000: 0.27 s wall, 3.38 G instructions.

Tried and not kept, because the numbers did not move:
- Nodes sorted by id and edges by their unique key before insert: 239.8 G instructions against 240.3 G at 200 files
  per batch; CPU within the run-to-run noise.
- One `source IN … OR target IN …` delete for a file's edges instead of two: 238.5 M instructions per delete
  against 239.3 M.

`measure_the_search_terms_write` (`tests/validation/search_terms_measurement.rs`, 200 files per batch, 2026-11-17, load 53
to 71): base 524.37 G instructions, 294,549 pages, `search_terms` 2,200,000 rows over table 61,734 / PK 54,389 / term
index 28,924 / file index 22,054 pages; with the file index dropped 510.55 G, 272,495 pages. Tried and not kept:
writing a batch's `search_terms` rows in (term, file_path, node_id) order, 590.22 G instructions, because it scatters
the PK's inserts.

store-read-hot-paths (2026-12-07, base f00bf0800, cold index of mootx01-ce, unstripped release, back to back):
`query_mapped` is 13-15% of resolve-pool samples (Kit query 10-12%, store row conversion ~2.9%); callers
`nodes_by_file` 5.1%, `nodes_by_name` 4.0%, `node_by_id` 2.5%, `nodes_by_qualified_name` 1.6%. Reading rows as a
`KitRow` instead of a second `BTreeMap` cut the per-row rebuild ~68% and store's whole conversion ~19% per unit of
Kit query work. Resolve-phase CPU 96.3 -> 95.0 s (noise). Answers byte-equal. The four hot node reads all use an
index (EXPLAIN).

## Dependencies
- **In:** `crate::shared`, `persistence-kit`.
- **Version control (in `shared`, MISSION Done 9):** `shared` asks version control only through ccvcslib.
  `shared::git` depends on ccvcslib directly. It re-exports ccvcslib's `Vcs`, and nothing of the
  `vcs` crate, and exports `default_vcs`, the program's one choice of `Vcs` (ccvcslib's `GitVcs` under its default
  policy), and `default_vcs_under(control)`, its bounded form: the same `GitVcs` with each call under the caller's
  `ccvcslib::CallControl`. `git_common_dir` asks `default_vcs()` for `shared_store`; `git_root_by_stat` asks its `own_repository` up
  the ancestors, spawning no process, where a `.git` that is neither folder nor file marks no root.
  `working_copy_root(vcs: &dyn Vcs, dir)` asks the caller's `Vcs` (nearest existing directory, canonical, `None`
  outside a repository). The rest are
  path helpers (`canonical_path`, `canonical_with_missing_tail`, `is_same_or_below`, `nearest_existing_directory`,
  `resolve_path`).
- **Out:** nothing in the crate calls `store` yet. The builder (sync), the tools and the server are its callers.

## Validation
- `make zone-test-one DIR=crates/store` (lib tests) and `make zone-test-one DIR=crates/store GROUP=integration`
  (integration tests); `DIR=crates/store/tests` runs nothing in the default group. `GROUP=validation` runs the
  validation target (the measurements below; the target always builds release).
- The search_terms write alone: `make zone-test-one DIR=crates/store/tests/validation
  CARGO_TEST_ARGS="-- --ignored --nocapture --test-threads=1 measure_the_search_terms_write"` (about 3 minutes).
- The measurement: `make zone-test-one DIR=crates/store/tests/validation` with
  `CARGO_TEST_ARGS="-- --ignored --nocapture --test-threads=1"` (about 10 minutes with the search_terms write; one
  test at a time so the timings do not overlap); the bump and catalog alone: add `measure_the_revision_bump` (about
  1 minute); the one-file replace alone: `measure_the_one_file_replace`.
- `make check`
- `make zone-test-status`

## Open
- PersistenceKit: no Kit changes (MISSION, "What it's built from" item 2: a Kit problem is listed and worked around, not patched). The store works around issues 2 and 3 in `docs/MOOT-KIT-ISSUES.md`.
  The pinned Kit fixes issues 1, 4, 20 and 25: a settable page cache and temp store (`EstateConfiguration::with_sqlite_cache_size`,
  `with_sqlite_temp_store`), `Storage::with_bulk_writes`, a failed `COMMIT` rolled back by the Kit, `Storage::with_indices_dropped`, and the bulk-write bracket closing itself when a panic unwinds out of its block. The store has
  adopted the page cache and temp store (`kit_storage` asks for `cache_size` -64000 KiB and `temp_store` MEMORY on every
  connection, the fork's values) and wraps the bulk-write bracket as `Store::with_cold_build`, which every cold build runs
  inside (`crates/index/src/project_index/build_project_index.rs:69-70`). Inside it, the unscoped resolve step should run inside `Store::with_bulk_index_window` (sync's call). The writer's connection is still replaced after a failed commit, which the Kit now rolls back. Whether the larger
  page cache cuts the delete's `COMMIT` (Measurements) is not yet measured.
- The store keeps no migrations (rule 56; the format 15 DDL is `fresh_store_ddl`): a plain store, overlay or
  identity-named file at an older version is refused at every open (`SchemaVersion`) and left on disk; its
  replacement and delete are rule 80's own step, and no store open deletes it. The format 15 tables carry what versions 2 to 9 added
  (`synthesis_inputs`, the BM25 count tables, the overlay tables, `name_segment_vocab`, `nodes.row_id` with
  `idx_nodes_row_id`, `unresolved_refs.copy_ordinal`) plus the identity and layer tables. Not ported: the Go
  `contains` retag and `idx_edges_synthesis_site` (the Kit cannot use it), so `has_synthesized_edges_touching_file`
  scans every synthesized edge.
- Not ported: the Python `getEdgesWithTypeFrom` that `resurrectTypeDependentEdges` reads. Sync asks when it needs it.
