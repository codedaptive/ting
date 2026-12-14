# store

The individual method conditions are in [graph-api](../graph-api/CONDITIONS.md).

- Both SQLite handles satisfy NodeReads through graph-api → tests/contract.rs::node_reads
- Both SQLite handles satisfy EdgeReads through graph-api → tests/contract.rs::edge_reads
- Both SQLite handles satisfy EdgeWrites through graph-api → tests/contract.rs::edge_writes
- Both SQLite handles satisfy FileReads through graph-api → tests/contract.rs::file_reads
- Both SQLite handles satisfy FileWrites through graph-api → tests/contract.rs::file_writes
- Both SQLite handles satisfy CatalogReads through graph-api → tests/contract.rs::catalog_reads
- Both SQLite handles satisfy CountReads through graph-api → tests/contract.rs::count_reads
- Both SQLite handles satisfy ReferenceReads through graph-api → tests/contract.rs::reference_reads
- Both SQLite handles satisfy ReferenceWrites through graph-api → tests/contract.rs::reference_writes
- Both SQLite handles satisfy FailedReferencesBase through graph-api → tests/contract.rs::failed_references_base
- Both SQLite handles satisfy IndexLayer through graph-api → tests/contract.rs::index_layer
- Both SQLite handles satisfy LayerDepth through graph-api → tests/contract.rs::layer_depth
- Both SQLite handles satisfy LayerStamps through graph-api → tests/contract.rs::layer_stamps
- Both SQLite handles satisfy LayeredRowIds through graph-api → tests/contract.rs::layered_row_ids
- Both SQLite handles satisfy FailedParseCountAt through graph-api → tests/contract.rs::failed_parse_count_at
- Both SQLite handles satisfy SyncReads through graph-api → tests/contract.rs::sync_reads
- Both SQLite handles satisfy MetadataWrites through graph-api → tests/contract.rs::metadata_writes
- Both SQLite handles satisfy SynthesisWrites through graph-api → tests/contract.rs::synthesis_writes
- Both SQLite handles satisfy SegmentVocabReads through graph-api → tests/contract.rs::segment_vocab_reads
- Both SQLite handles satisfy StatsReads through graph-api → tests/contract.rs::stats_reads
- Both SQLite handles satisfy TopLevelSignatureNodes through graph-api → tests/contract.rs::top_level_signature_nodes
- Both SQLite handles satisfy TopLevelSignatureReads through graph-api → tests/contract.rs::top_level_signature_reads
- Both SQLite handles satisfy OverlayBase, IndexRead and IndexWrite through graph-api → tests/contract.rs::overlay_base
- Both SQLite handles support a shared IndexRead object → tests/contract.rs::index_read

## SQLite errors
- A single-store reader rejects file writes, replacements and deletions → tests/errors.rs::read_only_and_unbuilt_counts
- An overlay reader rejects file writes, replacements and deletions → tests/errors.rs::read_only_and_unbuilt_counts
- Both readers reject edge deletion even with empty keys → tests/errors.rs::read_only_and_unbuilt_counts
- Both readers reject reference deletion even with empty keys → tests/errors.rs::read_only_and_unbuilt_counts
- Both readers reject synthesis replacement even with empty inputs → tests/errors.rs::read_only_and_unbuilt_counts
- Both readers reject metadata writes → tests/errors.rs::read_only_and_unbuilt_counts
- Unbuilt statistics return Unreadable → tests/errors.rs::read_only_and_unbuilt_counts
- Direct writes to an overlay pin return ReservedPin → tests/errors.rs::reserved_and_stale_pin
- An unpinned layer reports StaleLayer with its identity → tests/errors.rs::reserved_and_stale_pin

- The merged handle exposes the stale overlay and raw base states → tests/contract.rs::stale_stack
