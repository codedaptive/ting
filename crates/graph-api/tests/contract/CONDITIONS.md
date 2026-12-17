# Graph contract functions

The individual method conditions are in [graph-api](../../CONDITIONS.md).

- `node_reads` exercises NodeReads on a fresh graph → ../../../store-handle/tests/contract.rs::node_reads
- `edge_reads` exercises EdgeReads on a fresh graph → ../../../store-handle/tests/contract.rs::edge_reads
- `edge_writes` exercises EdgeWrites on a fresh graph → ../../../store-handle/tests/contract.rs::edge_writes
- `file_reads` exercises FileReads on a fresh graph → ../../../store-handle/tests/contract.rs::file_reads
- `file_writes` exercises FileWrites on a fresh graph → ../../../store-handle/tests/contract.rs::file_writes
- `catalog_reads` exercises CatalogReads on a fresh graph → ../../../store-handle/tests/contract.rs::catalog_reads
- `count_reads` exercises CountReads on a fresh graph → ../../../store-handle/tests/contract.rs::count_reads
- `reference_reads` exercises ReferenceReads on a fresh graph → ../../../store-handle/tests/contract.rs::reference_reads
- `reference_writes` exercises ReferenceWrites on a fresh graph → ../../../store-handle/tests/contract.rs::reference_writes
- `failed_references_base` exercises FailedReferencesBase on a fresh graph → ../../../store-handle/tests/contract.rs::failed_references_base
- `index_layer` exercises IndexLayer on a fresh graph → ../../../store-handle/tests/contract.rs::index_layer
- `layer_depth` exercises LayerDepth on a fresh graph → ../../../store-handle/tests/contract.rs::layer_depth
- `layer_stamps` exercises LayerStamps on a fresh graph → ../../../store-handle/tests/contract.rs::layer_stamps
- `layered_row_ids` exercises LayeredRowIds on a fresh graph → ../../../store-handle/tests/contract.rs::layered_row_ids
- `failed_parse_count_at` exercises FailedParseCountAt on a fresh graph → ../../../store-handle/tests/contract.rs::failed_parse_count_at
- `sync_reads` exercises SyncReads on a fresh graph → ../../../store-handle/tests/contract.rs::sync_reads
- `metadata_writes` exercises MetadataWrites on a fresh graph → ../../../store-handle/tests/contract.rs::metadata_writes
- `synthesis_writes` exercises SynthesisWrites on a fresh graph → ../../../store-handle/tests/contract.rs::synthesis_writes
- `segment_vocab_reads` exercises SegmentVocabReads on a fresh graph → ../../../store-handle/tests/contract.rs::segment_vocab_reads
- `stats_reads` exercises StatsReads on a fresh graph → ../../../store-handle/tests/contract.rs::stats_reads
- `top_level_signature_nodes` exercises TopLevelSignatureNodes on a fresh graph → ../../../store-handle/tests/contract.rs::top_level_signature_nodes
- `top_level_signature_reads` exercises TopLevelSignatureReads on a fresh graph → ../../../store-handle/tests/contract.rs::top_level_signature_reads
- `overlay_base` exercises OverlayBase, IndexRead and IndexWrite on a fresh graph → ../../../store-handle/tests/contract.rs::overlay_base
- `index_read` exercises the shared IndexRead object → ../../../store-handle/tests/contract.rs::index_read
- The same commit contract runs against a store writer and MemoryGraph → ../../../resolve-store-parallel/tests/commit.rs::commit_resolution and ../../../graph-memory/tests/contract.rs::commit_resolution

## Wave 2 removes
- `Store`'s inherent methods that share their names with graph-api's trait methods (the 107 consumers of the concrete
  `store` still call them; they move to the traits in wave 2, and then the inherent copies go).
- `From<GraphError> for StoreError` and `StoreError::Graph`, which exist only for those inherent methods.
