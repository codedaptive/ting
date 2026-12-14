# Graph contracts
The [contract functions](tests/contract/CONDITIONS.md) run against both SQLite handles and each supported memory interface.
## NodeReads
- node_by_id returns None for an absent id → contract::node_reads
- node_by_id returns the complete stored node → contract::node_reads
- nodes_by_ids accepts an empty set → contract::node_reads
- nodes_by_ids drops unknown ids and repeats → contract::node_reads
- nodes_by_file orders by line within the exact path → contract::node_reads
- nodes_by_file misses a differently cased path → contract::node_reads
- nodes_by_name returns every exact match in location order → contract::node_reads
- nodes_by_name distinguishes case → contract::node_reads
- nodes_by_qualified_name matches a full name → contract::node_reads
- nodes_by_qualified_name rejects a partial name → contract::node_reads
- nodes_by_lower_name folds ASCII → contract::node_reads
- nodes_by_lower_name preserves non-ASCII case → contract::node_reads
- nodes_by_kind selects matching nodes → contract::node_reads
- nodes_by_kind returns no rows for an absent kind → contract::node_reads
- nodes_by_name_prefix treats underscores literally and respects case → contract::node_reads
- nodes_by_name_prefix orders an empty-prefix page by name and caps its size → contract::node_reads
- nodes_by_name_prefix returns nothing at zero limit → contract::node_reads
- nodes_by_name_substring folds ASCII, treats _ as one character and sorts by character length with unit scores → contract::node_reads
- nodes_by_name_substring excludes prefixes when requested → contract::node_reads
- nodes_by_name_substring accepts % and unions kinds within the language filter → contract::node_reads
- nodes_by_name_substring returns no hits at zero and all matches at a negative limit → contract::node_reads
## EdgeReads
- edges_out sorts by kind, target and coordinates with missing coordinates first → contract::edge_reads
- edges_in sorts by kind, source and coordinates with missing coordinates first → contract::edge_reads
- edges_out filters kinds and misses unknown sources → contract::edge_reads
- edges_in filters kinds and misses unknown targets → contract::edge_reads
- edges_out_of returns nothing for no sources → contract::edge_reads
- edges_into returns nothing for no targets → contract::edge_reads
- edges_out_of deduplicates sources, filters kinds and keeps insertion order within a source and kind → contract::edge_reads
- edges_into deduplicates targets, filters kinds and keeps insertion order within a target and kind → contract::edge_reads
- edges_of_kind scans in insertion order with no filter → contract::edge_reads
- edges_of_kind handles empty graphs and repeated kinds → contract::edge_reads
## EdgeWrites
- delete_edges_by_key ignores missing and repeated keys → contract::edge_writes
- delete_edges_by_key distinguishes zero and absent coordinates → contract::edge_writes
- max_edge_id rises on insert and falls to the previous live id on deletion → contract::edge_writes
- max_edge_id returns the empty layer watermark after the last deletion → contract::edge_writes
## FileReads
- all_files returns no rows on a fresh graph → contract::file_reads
- all_files returns records ordered by path → contract::file_reads
- file_by_path returns None for a miss → contract::file_reads
- file_by_path returns the stored record → contract::file_reads
- file_hashes returns every path and hash in path order → contract::file_reads
- cobol_files_by_stem folds ASCII and filters language → contract::file_reads
- cobol_files_by_stem requires the complete stem → contract::file_reads
- dominant_file rejects empty graphs and fewer than twenty useful internal edges → contract::file_reads
- dominant_file excludes generated files, dangling and cross-file edges and retains a subthreshold runner-up → contract::file_reads
- failed_parse_count takes priority over no extractor → contract::file_reads
- no_extractor_count includes extensionless files and excludes parse failures → contract::file_reads
- fallback_only_count excludes files without extractors → contract::file_reads
- no_extractor_counts_by_extension combines ASCII case and excludes dotfiles → contract::file_reads
- fallback_only_counts_by_extension uses lowercase keys → contract::file_reads
- size_exceeded_paths sorts paths, includes extensionless files and drops higher-priority categories → contract::file_reads
## FileWrites
- write_batch accepts empty input → contract::file_writes
- write_batch skips empty node ids, names and paths and keeps the last repeated id → contract::file_writes
- write_batch counts duplicate edges, pending references and files separately → contract::file_writes
- replace_file_rows ignores repeated and missing paths → contract::file_writes
- replace_file_rows removes both edge directions and pending references before inserting → contract::file_writes
- replace_file_rows normalizes missing generated flags and saturates file sizes → contract::file_writes
- replace_file_rows with empty paths and empty input changes nothing → contract::file_writes
- delete_file_rows misses return zero → contract::file_writes
- delete_file_rows removes the record and returns the number of removed nodes → contract::file_writes
## CatalogReads
- node_catalog_after returns no rows for an empty graph, zero limit or exhausted cursor → contract::catalog_reads
- node_catalog_after pages strictly after a positive id in insertion order → contract::catalog_reads
- node_catalog_after preserves all projected fields and keeps the id on update → contract::catalog_reads
## CountReads
- counts starts at zero and tracks each row family including pending references → contract::count_reads
- node_kind_counts lists populated kinds in enum order → contract::count_reads
- edge_kind_counts omits absent kinds → contract::count_reads
- file_language_counts groups by language → contract::count_reads
- parsed_file_counts skips empty groups and sorts by language text → contract::count_reads
- parsed_file_counts distinguishes multiple nodes, a single symbol and a file-only row → contract::count_reads
## ReferenceReads
- references_from requires kinds and orders matches by name → contract::reference_reads
- pending_references_after assigns ids and respects an exclusive cursor and zero limit → contract::reference_reads
- pending_references_after partitions prerequisites and excludes parked rows → contract::reference_reads
- failed_references_named joins a parked tail to its source and ignores empty input → contract::reference_reads
- failed_references_from_nodes requires ids and kinds and returns failed matches → contract::reference_reads
## ReferenceWrites
- park_references_by_key ignores absent keys and parks all duplicate rows → contract::reference_writes
- delete_references_by_key deletes every match only once → contract::reference_writes
- requeue_parked_references distinguishes empty filters, matching tails and already pending rows → contract::reference_writes
- requeue_parked_references_by_language requires the language and a complete segment and deduplicates file paths → contract::reference_writes
- requeue_retryable_parked_references skips empty names and over-ceiling groups and accepts the ceiling → contract::reference_writes
- replace_edges_by_key_with_references removes selected edges and adds pending references → contract::reference_writes
## FailedReferencesBase
- failed_references_by_tail_unpaired skips pending rows and returns parked rows without a source once per distinct tail → contract::failed_references_base
- failed_references_by_full_name_unpaired requires the complete stored name → contract::failed_references_base
## IndexLayer, LayerDepth and LayerStamps
- layer_id is nonempty and stable → contract::index_layer
- revision advances on an empty commit → contract::index_layer
- content_revision changes only on a content write → contract::index_layer
- last_indexed_at returns None then the greatest timestamp → contract::index_layer
- layer_depth counts the layers beneath the current layer → contract::layer_depth
- layer_stamps starts with the current layer and advances only the writing layer → contract::layer_stamps
## LayeredRowIds
- edges_out_of_with_ids handles empty input and returns the ids used by incoming reads → contract::layered_row_ids
- edges_into_with_ids deduplicates endpoints and accepts empty input → contract::layered_row_ids
- edge_by_row_id resolves a scan id and misses zero → contract::layered_row_ids
- reference_by_row_id resolves a page id and misses zero → contract::layered_row_ids
- node_row_ids drops missing and repeated ids and agrees with catalog pages → contract::layered_row_ids
## FailedParseCountAt
- failed_parse_count_at counts each requested path once and skips empty and unknown paths → contract::failed_parse_count_at
- no_extractor_count_at counts each requested path once and skips empty and unknown paths → contract::failed_parse_count_at
- fallback_only_count_at counts each requested path once and skips empty and unknown paths → contract::failed_parse_count_at
- no_extractor_counts_by_extension_at counts each requested path once and skips empty and unknown paths → contract::failed_parse_count_at
- fallback_only_counts_by_extension_at counts each requested path once and skips empty and unknown paths → contract::failed_parse_count_at
## SyncReads
- metadata returns None for missing keys → contract::sync_reads
- distinct_node_names returns unique names in byte order → contract::sync_reads
- pending_references_in_files_after deduplicates paths and respects cursor, prerequisites and limit → contract::sync_reads
- has_synthesized_edges_touching_file returns false without derived edges → contract::sync_reads
- was_synthesis_input returns false before synthesis → contract::sync_reads
## MetadataWrites
- set_metadata inserts and overwrites even with an empty value without advancing the revision → contract::metadata_writes
## SynthesisWrites
- replace_synthesized_edges preserves ordinary edges and counts duplicates → contract::synthesis_writes
- replace_synthesized_edges records distinct existing inputs and removes previous derived edges and inputs on empty replacement → contract::synthesis_writes
- has_synthesized_edges_touching_file recognizes a derived endpoint even with false attribution → contract::synthesis_writes
- was_synthesis_input distinguishes stored and unknown paths → contract::synthesis_writes
## SegmentVocabReads
- name_segment_vocab_after returns distinct sorted pairs and respects zero, page size and an exclusive pair cursor → contract::segment_vocab_reads
## StatsReads
- search_totals starts empty and excludes distinct shadowed paths → contract::stats_reads
- term_document_counts deduplicates terms and excludes shadowed documents → contract::stats_reads
- prefix_document_counts counts each matching document once and supports the empty prefix → contract::stats_reads
- term_document_counts and prefix_document_counts include zero for misses and return empty maps for no terms → contract::stats_reads
## TopLevelSignatureNodes
- top_level_signature_nodes returns matching whole nodes and rejects wrong languages, kinds and empty names → contract::top_level_signature_nodes
## TopLevelSignatureReads, composite bounds
- ProjectGraph combines indexed rows and metadata reads → contract::index_read and contract::sync_reads
- NodeEdges admits both directions of lookup for indexed definitions → contract::node_reads and contract::edge_reads
- top_level_signatures_mentioning requires a top-level signature and case-sensitive substring and avoids duplicate hits → contract::top_level_signature_reads
- top_level_signatures_mentioning returns nothing when any input list is empty → contract::top_level_signature_reads
- A write through IndexWrite is visible through IndexRead and OverlayBase trait objects → contract::overlay_base
- IndexRead exposes distinct layer identities for independent graphs → contract::index_read
- A reader shared across threads sees committed rows and leaves other instances empty → contract::index_read
## CommitResolution
- Duplicate edges count separately from successful inserts → contract::commit_resolution
- Deleting one repeated row id leaves equal-key siblings intact → contract::commit_resolution
- Parking one sibling makes it discoverable by tail and leaves the other pending → contract::commit_resolution
- A missing deletion and a failure without a row id change nothing → contract::commit_resolution
## Wave 2 removes
The matching inherent Store methods and their error bridge (`From<GraphError> for StoreError` and `StoreError::Graph`) go when their remaining consumers move to the traits.
