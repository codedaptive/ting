# Ting rule 73 follow-ups

737 findings on t7c, sorted by weight. Each is a review lead from the index.

17 around · 416 deep · 183 duplicate · 37 hub · 84 misplaced

- unresolved — 5 unresolved from import sites including crates/extract/tests/extract/fixtures/torture.py:6 (mypkg.handlers)
- unresolved — 3 unresolved import sites including crates/tessera-parity/tests/parity/scorecard/examples/generated-python/order_client.py:1 (grpc)
- unresolved — 1 unresolved relative import sites including crates/extract/tests/extract/fixtures/torture.py:5 (.relative)
- unresolved — 102151 unresolved references to indexed function names
- dynamic — dynamic dispatch can reach 2713 methods
- stale — 1 files differ from the index including crates/cli-registry/tests/cases/project_failures.rs
- not-indexed — 103 files not in the index
- name-only — 30358 edges bound by name only

## 1. misplaced · crates/store-query · weight 5088

Public item crates/store-query/src/reference_kinds_in.rs::text_eq called by `crates/store-bm25/src/build.rs::clear_search_counts_pending` at `crates/store-bm25/src/build.rs:16:37`, `crates/store-bm25/src/build.rs::delete_node_search_counts` at `crates/store-bm25/src/build.rs:44:28`, `crates/store-bm25/src/prefixes.rs::search_counts_pending` at `crates/store-bm25/src/prefixes.rs:88:20`, `crates/store-bm25/src/statistics.rs::term_document_counts` at `crates/store-bm25/src/statistics.rs:62:24`, `crates/store-connection/src/kind.rs::layer_kind` at `crates/store-connection/src/kind.rs:31:20`, `crates/store-counts/src/counts.rs::counts` at `crates/store-counts/src/counts.rs:21:18`, `crates/store-counts/src/parsed_file_counts.rs::parsed_file_counts` at `crates/store-counts/src/parsed_file_counts.rs:24:26`, `crates/store-counts/src/parsed_file_counts.rs::value_counts` at `crates/store-counts/src/parsed_file_counts.rs:96:24`, `crates/store-explore/src/generated_paths_among.rs::generated_paths_among` at `crates/store-explore/src/generated_paths_among.rs:24:8`, `crates/store-explore/src/generated_paths_among.rs::generated_paths_among` at `crates/store-explore/src/generated_paths_among.rs:25:8`, `crates/store-merge/src/pending_in_place.rs::pending_in_place` at `crates/store-merge/src/pending_in_place.rs:29:12`, `crates/store-parking/src/requeue_parked_references.rs::requeue_parked_references_by_language` at `crates/store-parking/src/requeue_parked_references.rs:59:12`, `crates/store-parking/src/requeue_parked_references.rs::requeue_parked_references_by_language` at `crates/store-parking/src/requeue_parked_references.rs:60:12`, `crates/store-parking/src/retryable_parked_ids.rs::retryable_parked_ids` at `crates/store-parking/src/retryable_parked_ids.rs:27:17`, `crates/store-parking/src/retryable_receiver_rows.rs::retryable_receiver_rows` at `crates/store-parking/src/retryable_receiver_rows.rs:28:12`, `crates/store-reads/src/catalog.rs::nodes_by_qualified_name` at `crates/store-reads/src/catalog.rs:34:20`, `crates/store-reads/src/catalog.rs::node_catalog_of_file` at `crates/store-reads/src/catalog.rs:68:20`, `crates/store-reads/src/edges.rs::edges_out` at `crates/store-reads/src/edges.rs:33:19`, `crates/store-reads/src/edges.rs::file_by_path` at `crates/store-reads/src/edges.rs:66:20`, `crates/store-reads/src/files.rs::cobol_files_by_stem` at `crates/store-reads/src/files.rs:38:8`, `crates/store-reads/src/files.rs::cobol_files_by_stem` at `crates/store-reads/src/files.rs:39:8`, `crates/store-reads/src/files.rs::edges_in` at `crates/store-reads/src/files.rs:70:19`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:39:35`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:39:74`, `crates/store-reads/src/lookups.rs::metadata` at `crates/store-reads/src/lookups.rs:14:20`, `crates/store-reads/src/lookups.rs::node_by_id` at `crates/store-reads/src/lookups.rs:27:20`, `crates/store-reads/src/lookups.rs::nodes_by_file` at `crates/store-reads/src/lookups.rs:34:20`, `crates/store-reads/src/lookups.rs::nodes_by_kind` at `crates/store-reads/src/lookups.rs:50:20`, `crates/store-reads/src/lookups.rs::nodes_by_lower_name` at `crates/store-reads/src/lookups.rs:57:20`, `crates/store-reads/src/lookups.rs::nodes_by_name` at `crates/store-reads/src/lookups.rs:64:20`, `crates/store-resolve/src/edge_source_nodes.rs::failed_references_by_full_name` at `crates/store-resolve/src/edge_source_nodes.rs:48:17`, `crates/store-resolve/src/edge_source_nodes.rs::failed_references_by_tail` at `crates/store-resolve/src/edge_source_nodes.rs:67:17`, `crates/store-resolve/src/edge_source_nodes.rs::failed_references_from_nodes` at `crates/store-resolve/src/edge_source_nodes.rs:93:17`, `crates/store-resolve/src/failed_references_named.rs::pending_references_after` at `crates/store-resolve/src/failed_references_named.rs:86:8`, `crates/store-resolve/src/pending_references_in_files_after.rs::pending_references_in_files_after` at `crates/store-resolve/src/pending_references_in_files_after.rs:44:12`, `crates/store-resolve/src/references_from.rs::references_from` at `crates/store-resolve/src/references_from.rs:22:47`, `crates/store-resolve/src/resolution_edges_by_source_language.rs::resolution_edges_by_source_language` at `crates/store-resolve/src/resolution_edges_by_source_language.rs:29:20`, `crates/store-resolve/src/resolution_edges_through.rs::resolution_edges_through` at `crates/store-resolve/src/resolution_edges_through.rs:35:20`, `crates/store-revisions/src/counters.rs::read_counter` at `crates/store-revisions/src/counters.rs:69:20`, `crates/store-shadow/src/stack.rs::is_stat` at `crates/store-shadow/src/stack.rs:43:20`, `crates/store-synthesis/src/has_synthesized_edges_touching_file.rs::has_synthesized_edges_touching_file` at `crates/store-synthesis/src/has_synthesized_edges_touching_file.rs:22:49`, `crates/store-synthesis/src/synthesized_edges.rs::was_synthesis_input` at `crates/store-synthesis/src/synthesized_edges.rs:29:20`, `crates/store-writes/src/deletion.rs::key_matches` at `crates/store-writes/src/deletion.rs:75:8`, `crates/store-writes/src/deletion.rs::key_matches` at `crates/store-writes/src/deletion.rs:76:8`, `crates/store-writes/src/deletion.rs::key_matches` at `crates/store-writes/src/deletion.rs:77:8`, `crates/store-writes/src/deletion.rs::delete_metadata` at `crates/store-writes/src/deletion.rs:106:37`, `crates/store-writes/src/references.rs::delete_rows_of_file` at `crates/store-writes/src/references.rs:62:35`, `crates/store-writes/src/references.rs::delete_rows_of_file` at `crates/store-writes/src/references.rs:63:40`, `crates/store-writes/src/references.rs::delete_rows_of_file` at `crates/store-writes/src/references.rs:64:26`, `crates/store-writes/src/references.rs::node_ids_of_file` at `crates/store-writes/src/references.rs:70:20`, `crates/store-writes/src/replace.rs::reference_key_rows` at `crates/store-writes/src/replace.rs:45:8`, `crates/store-writes/src/replace.rs::reference_key_rows` at `crates/store-writes/src/replace.rs:46:8`, `crates/store-writes/src/replace.rs::reference_key_rows` at `crates/store-writes/src/replace.rs:47:8`.

Move crates/store-query/src/reference_kinds_in.rs::text_eq to crates/store-kit.

## 2. misplaced · crates/store-query · weight 2668

Public item crates/store-query/src/reference_kinds_in.rs::text_column called by `crates/store-bm25/src/prefixes.rs::visible_nodes_with_prefix` at `crates/store-bm25/src/prefixes.rs:45:28`, `crates/store-bm25/src/prefixes.rs::visible_nodes_with_prefix` at `crates/store-bm25/src/prefixes.rs:46:25`, `crates/store-counts/src/parsed_file_counts.rs::parsed_file_counts` at `crates/store-counts/src/parsed_file_counts.rs:38:23`, `crates/store-counts/src/parsed_file_counts.rs::files_with_symbols` at `crates/store-counts/src/parsed_file_counts.rs:56:25`, `crates/store-explore/src/dominant_file.rs::dominant_file_candidates` at `crates/store-explore/src/dominant_file.rs:49:21`, `crates/store-explore/src/dominant_file.rs::dominant_file_candidates` at `crates/store-explore/src/dominant_file.rs:49:47`, `crates/store-explore/src/dominant_file.rs::dominant_file_candidates` at `crates/store-explore/src/dominant_file.rs:53:31`, `crates/store-explore/src/dominant_file.rs::dominant_file_candidates` at `crates/store-explore/src/dominant_file.rs:54:31`, `crates/store-explore/src/generated_paths_among.rs::generated_paths_among` at `crates/store-explore/src/generated_paths_among.rs:44:25`, `crates/store-explore/src/nodes_by_name_substring.rs::nodes_by_name_substring` at `crates/store-explore/src/nodes_by_name_substring.rs:51:21`, `crates/store-parking/src/requeue_parked_references.rs::requeue_parked_references_by_language` at `crates/store-parking/src/requeue_parked_references.rs:64:23`, `crates/store-parking/src/requeue_parked_references.rs::requeue_parked_references_by_language` at `crates/store-parking/src/requeue_parked_references.rs:79:25`, `crates/store-parking/src/retryable_parked_ids.rs::retryable_parked_ids` at `crates/store-parking/src/retryable_parked_ids.rs:39:35`, `crates/store-parking/src/retryable_parked_ids.rs::retryable_parked_ids` at `crates/store-parking/src/retryable_parked_ids.rs:42:26`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:41:37`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:50:27`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:52:27`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:58:27`, `crates/store-reads/src/imports.rs::imports_into` at `crates/store-reads/src/imports.rs:63:43`, `crates/store-resolve/src/resolution_edges_by_source_language.rs::resolution_edges_by_source_language` at `crates/store-resolve/src/resolution_edges_by_source_language.rs:33:23`, `crates/store-resolve/src/resolution_edges_by_source_language.rs::resolution_edges_by_source_language` at `crates/store-resolve/src/resolution_edges_by_source_language.rs:33:60`, `crates/store-resolve/src/resolution_edges_through.rs::resolution_edges_through` at `crates/store-resolve/src/resolution_edges_through.rs:37:39`, `crates/store-resolve/src/resolution_edges_through.rs::resolution_edges_through` at `crates/store-resolve/src/resolution_edges_through.rs:68:27`, `crates/store-resolve/src/resolution_edges_through.rs::resolution_edges_through` at `crates/store-resolve/src/resolution_edges_through.rs:68:64`, `crates/store-vocab/src/any_name_has_segment.rs::delete_uncarried_vocab_names` at `crates/store-vocab/src/any_name_has_segment.rs:36:39`, `crates/store-vocab/src/is_segmentable_kind.rs::name_segment_vocab_after` at `crates/store-vocab/src/is_segmentable_kind.rs:48:16`, `crates/store-vocab/src/is_segmentable_kind.rs::name_segment_vocab_after` at `crates/store-vocab/src/is_segmentable_kind.rs:48:59`, `crates/store-vocab/src/is_segmentable_kind.rs::prune_name_segment_vocab` at `crates/store-vocab/src/is_segmentable_kind.rs:70:45`, `crates/store-vocab/src/is_segmentable_kind.rs::segmentable_names_after` at `crates/store-vocab/src/is_segmentable_kind.rs:109:19`.

Move crates/store-query/src/reference_kinds_in.rs::text_column to crates/store-kit.

## 3. misplaced · crates/store-query · weight 2340

Public item crates/store-query/src/insert_or_ignore.rs::ascending called by `crates/store-reads/src/catalog.rs::nodes_by_name_prefix` at `crates/store-reads/src/catalog.rs:28:16`, `crates/store-reads/src/catalog.rs::nodes_by_qualified_name` at `crates/store-reads/src/catalog.rs:35:16`, `crates/store-reads/src/edges.rs::edges_of_kind` at `crates/store-reads/src/edges.rs:25:9`, `crates/store-reads/src/edges.rs::edges_out` at `crates/store-reads/src/edges.rs:38:16`, `crates/store-reads/src/edges.rs::edges_out_of` at `crates/store-reads/src/edges.rs:56:13`, `crates/store-reads/src/edges.rs::file_hashes` at `crates/store-reads/src/edges.rs:75:16`, `crates/store-reads/src/files.rs::all_files` at `crates/store-reads/src/files.rs:27:16`, `crates/store-reads/src/files.rs::cobol_files_by_stem` at `crates/store-reads/src/files.rs:41:16`, `crates/store-reads/src/files.rs::distinct_node_names` at `crates/store-reads/src/files.rs:49:52`, `crates/store-reads/src/files.rs::edges_in` at `crates/store-reads/src/files.rs:75:16`, `crates/store-reads/src/files.rs::edges_into` at `crates/store-reads/src/files.rs:93:13`, `crates/store-reads/src/lookups.rs::nodes_by_file` at `crates/store-reads/src/lookups.rs:35:16`, `crates/store-reads/src/lookups.rs::nodes_by_kind` at `crates/store-reads/src/lookups.rs:51:16`, `crates/store-reads/src/lookups.rs::nodes_by_lower_name` at `crates/store-reads/src/lookups.rs:58:16`, `crates/store-reads/src/lookups.rs::nodes_by_name` at `crates/store-reads/src/lookups.rs:65:16`, `crates/store-reads/src/signatures.rs::top_level_signature_nodes` at `crates/store-reads/src/signatures.rs:23:16`, `crates/store-resolve/src/edge_source_nodes.rs::failed_references_by_full_name` at `crates/store-resolve/src/edge_source_nodes.rs:47:16`, `crates/store-resolve/src/edge_source_nodes.rs::failed_references_by_tail` at `crates/store-resolve/src/edge_source_nodes.rs:66:16`, `crates/store-resolve/src/edge_source_nodes.rs::failed_references_from_nodes` at `crates/store-resolve/src/edge_source_nodes.rs:92:16`, `crates/store-resolve/src/failed_references_named.rs::pending_references_after` at `crates/store-resolve/src/failed_references_named.rs:91:16`, `crates/store-resolve/src/pending_references_in_files_after.rs::pending_references_in_files_after` at `crates/store-resolve/src/pending_references_in_files_after.rs:37:16`, `crates/store-resolve/src/references_from.rs::references_from` at `crates/store-resolve/src/references_from.rs:23:16`, `crates/store-resolve/src/references_from.rs::references_from_nodes` at `crates/store-resolve/src/references_from.rs:36:16`, `crates/store-shadow/src/reference_ids.rs::in_place_pairs` at `crates/store-shadow/src/reference_ids.rs:67:16`, `crates/store-vocab/src/is_segmentable_kind.rs::name_segment_vocab_after` at `crates/store-vocab/src/is_segmentable_kind.rs:36:9`, `crates/store-vocab/src/is_segmentable_kind.rs::segmentable_names_after` at `crates/store-vocab/src/is_segmentable_kind.rs:104:64`.

Move crates/store-query/src/insert_or_ignore.rs::ascending to crates/store-kit.

## 4. deep · crates/store · weight 1064

14 library links. crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store depend on an interface implemented by crates/store-overlay.

## 5. deep · crates/store-overlay · weight 1001

13 library links. crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-overlay depend on an interface implemented by crates/store-overrides.

## 6. misplaced · crates/tool-support-state · weight 988

Public item crates/tool-support-state/src/state_completeness.rs::state_completeness called by `crates/cli-host-patterns/src/write_grep_answer.rs::state_lines` at `crates/cli-host-patterns/src/write_grep_answer.rs:120:15`, `crates/cli-index-report/src/render_status_json.rs::render_status_json` at `crates/cli-index-report/src/render_status_json.rs:62:32`, `crates/cli-index-report/src/render_status_text.rs::render_status_text` at `crates/cli-index-report/src/render_status_text.rs:31:23`, `crates/cli-nav-context/src/context_answer.rs::context_answer` at `crates/cli-nav-context/src/context_answer.rs:22:23`, `crates/cli-nav-cycles/src/answer_cycles.rs::answer_cycles` at `crates/cli-nav-cycles/src/answer_cycles.rs:47:23`, `crates/cli-nav-graph/src/callees_answer.rs::callees_answer` at `crates/cli-nav-graph/src/callees_answer.rs:56:32`, `crates/cli-nav-hierarchy/src/answer_implementations.rs::answer_implementations` at `crates/cli-nav-hierarchy/src/answer_implementations.rs:83:32`, `crates/cli-nav-listing/src/files_command.rs::write_answer` at `crates/cli-nav-listing/src/files_command.rs:108:32`, `crates/cli-nav-query/src/query_command.rs::query_command` at `crates/cli-nav-query/src/query_command.rs:64:32`, `crates/cli-nav-snapshot/src/format_checkpoint_json.rs::format_checkpoint_json` at `crates/cli-nav-snapshot/src/format_checkpoint_json.rs:46:22`, `crates/cli-nav-snapshot/src/print_checkpoint.rs::print_checkpoint` at `crates/cli-nav-snapshot/src/print_checkpoint.rs:43:12`, `crates/tool-support-answers/src/one_state_json_with_folder.rs::one_state_json_with_folder` at `crates/tool-support-answers/src/one_state_json_with_folder.rs:44:24`, `crates/tool-support-answers/src/one_state_text_with_folder.rs::one_state_text_with_folder` at `crates/tool-support-answers/src/one_state_text_with_folder.rs:51:24`.

Move crates/tool-support-state/src/state_completeness.rs::state_completeness to crates/tool-support-completeness.

## 7. deep · crates/store-merge · weight 936

12 library links. crates/store-merge → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-merge depend on an interface implemented by crates/store-shadow.

## 8. deep · crates/store-overrides · weight 936

12 library links. crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-overrides depend on an interface implemented by crates/store-shadow.

## 9. misplaced · crates/resolve-rank · weight 936

Public item crates/resolve-rank/src/prefer_call_site_file.rs::prefer_call_site_file called by `crates/resolve-class-calls/src/reachable_classes.rs::reachable_classes` at `crates/resolve-class-calls/src/reachable_classes.rs:25:4`, `crates/resolve-go-calls/src/go_type_position_target.rs::go_type_position_target` at `crates/resolve-go-calls/src/go_type_position_target.rs:54:10`, `crates/resolve-go-qualifiers/src/go_dot_imported_supertype.rs::go_dot_imported_supertype` at `crates/resolve-go-qualifiers/src/go_dot_imported_supertype.rs:38:28`, `crates/resolve-go-types/src/go_method_on_type.rs::Lookup::in_package` at `crates/resolve-go-types/src/go_method_on_type.rs:70:25`, `crates/resolve-go-values/src/go_field_chain_call.rs::go_field_chain_call` at `crates/resolve-go-values/src/go_field_chain_call.rs:81:13`, `crates/resolve-method-guesses/src/class_receiver_strategy.rs::class_receiver_strategy` at `crates/resolve-method-guesses/src/class_receiver_strategy.rs:72:41`, `crates/resolve-method-guesses/src/receiver_word_guess.rs::receiver_word_guess` at `crates/resolve-method-guesses/src/receiver_word_guess.rs:57:18`, `crates/resolve-method-on-type/src/resolve_method_on_type.rs::on_type` at `crates/resolve-method-on-type/src/resolve_method_on_type.rs:66:18`, `crates/resolve-qualified/src/match_by_qualified_name.rs::csharp_using_pool` at `crates/resolve-qualified/src/match_by_qualified_name.rs:45:4`, `crates/resolve-qualified/src/match_by_qualified_name.rs::match_by_qualified_name` at `crates/resolve-qualified/src/match_by_qualified_name.rs:83:22`, `crates/resolve-qualified/src/match_by_qualified_name.rs::match_by_qualified_name` at `crates/resolve-qualified/src/match_by_qualified_name.rs:113:17`, `crates/resolve-qualified/src/match_class_method.rs::match_class_method` at `crates/resolve-qualified/src/match_class_method.rs:52:17`, `crates/resolve-rust-receivers/src/rust_shared_receiver_call.rs::unread_pin` at `crates/resolve-rust-receivers/src/rust_shared_receiver_call.rs:47:17`.

Move crates/resolve-rank/src/prefer_call_site_file.rs::prefer_call_site_file to crates/resolve-base-model.

## 10. deep · crates/store-shadow · weight 880

11 library links. crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-shadow depend on an interface implemented by crates/store-handle.

## 11. deep · crates/store-handle · weight 810

10 library links. crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-handle depend on an interface implemented by crates/store-synthesis.

## 12. deep · crates/host-lock · weight 792

18 library links. crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/host-lock depend on an interface implemented by crates/host-lock-rebuild.

## 13. deep · crates/host-lock-rebuild · weight 765

17 library links. crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/host-lock-rebuild depend on an interface implemented by crates/host-lock-writer.

## 14. deep · crates/store-jobs · weight 738

9 library links. crates/store-jobs → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-jobs depend on an interface implemented by crates/store-writes.

## 15. deep · crates/store-synthesis · weight 738

9 library links. crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-synthesis depend on an interface implemented by crates/store-writes.

## 16. deep · crates/host-lock-writer · weight 736

16 library links. crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/host-lock-writer depend on an interface implemented by crates/host-lock-index.

## 17. deep · crates/store-wal · weight 724

4 library links. crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-wal depend on an interface implemented by crates/store-kit.

## 18. deep · crates/host-lock-index · weight 705

15 library links. crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/host-lock-index depend on an interface implemented by crates/store.

## 19. deep · crates/builder-folder · weight 703

19 library links. crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-folder depend on an interface implemented by crates/host-lock.

## 20. deep · crates/search · weight 684

6 library links. crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/search depend on an interface implemented by crates/search-writer.

## 21. deep · crates/store-writes · weight 680

8 library links. crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-writes depend on an interface implemented by crates/store-vocab.

## 22. deep · crates/search-writer · weight 670

5 library links. crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/search-writer depend on an interface implemented by crates/store-wal.

## 23. deep · crates/store-location · weight 668

4 library links. crates/store-location → crates/store-schema → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-location depend on an interface implemented by crates/store-schema.

## 24. misplaced · crates/store-reads · weight 664

Public item crates/store-reads/src/lookups.rs::metadata called by `crates/store-handle/src/sync.rs::Store::metadata` at `crates/store-handle/src/sync.rs:19:8`, `crates/store-jobs/src/state.rs::completion` at `crates/store-jobs/src/state.rs:29:7`, `crates/store-jobs/src/state.rs::copied_in` at `crates/store-jobs/src/state.rs:40:7`, `crates/store-jobs/tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks` at `crates/store-jobs/tests/finish.rs:21:15` (test), `crates/store-jobs/tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks` at `crates/store-jobs/tests/finish.rs:23:15` (test), `crates/store-jobs/tests/finish.rs::only_a_valid_finish_replaces_metadata_and_clears_copy_and_incomplete_marks` at `crates/store-jobs/tests/finish.rs:24:15` (test), `crates/store-jobs/tests/finish.rs::catch_up_preserves_the_job_count` at `crates/store-jobs/tests/finish.rs:38:15` (test), `crates/store-overlay/tests/stack/migration.rs::zit_a_version_eight_overlay_with_an_override_is_cleared_unpinned_and_stale` at `crates/store-overlay/tests/stack/migration.rs:46:15` (test).

Move crates/store-reads/src/lookups.rs::metadata to crates/store-connection.

## 25. deep · crates/tool-support-text · weight 658

7 library links. crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-text depend on an interface implemented by crates/search.

## 26. deep · crates/store-explore · weight 656

8 library links. crates/store-explore → crates/store-reads → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-explore depend on an interface implemented by crates/store-reads.

## 27. deep · crates/store-resolve · weight 656

8 library links. crates/store-resolve → crates/store-reads → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-resolve depend on an interface implemented by crates/store-reads.

## 28. deep · crates/builder-registry · weight 630

21 library links. crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-registry depend on an interface implemented by crates/builder-seed.

## 29. deep · crates/builder-seed · weight 620

20 library links. crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-seed depend on an interface implemented by crates/builder-folder.

## 30. deep · crates/resolve-base-resolver · weight 602

7 library links. crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-resolver depend on an interface implemented by crates/resolve-base-paths-import.

## 31. deep · crates/store-bm25 · weight 602

7 library links. crates/store-bm25 → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-bm25 depend on an interface implemented by crates/store-connection.

## 32. deep · crates/store-parking · weight 602

7 library links. crates/store-parking → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-parking depend on an interface implemented by crates/store-connection.

## 33. deep · crates/store-vocab · weight 602

7 library links. crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-vocab depend on an interface implemented by crates/store-connection.

## 34. deep · crates/search-reader · weight 595

5 library links. crates/search-reader → crates/store-location → crates/store-schema → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/search-reader depend on an interface implemented by crates/store-location.

## 35. deep · crates/store-reads · weight 595

7 library links. crates/store-reads → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-reads depend on an interface implemented by crates/store-connection.

## 36. misplaced · crates/store-writes · weight 581

Public item crates/store-writes/src/deletion.rs::delete_metadata called by `crates/store-jobs/src/completion.rs::record_caught_up` at `crates/store-jobs/src/completion.rs:17:8`, `crates/store-jobs/src/completion.rs::record_finished_job` at `crates/store-jobs/src/completion.rs:29:4`, `crates/store-jobs/src/completion.rs::record_finished_job` at `crates/store-jobs/src/completion.rs:30:4`, `crates/store-jobs/src/state.rs::finish_index_job_removing` at `crates/store-jobs/src/state.rs:58:12`, `crates/store-overlay/src/files.rs::LayeredStore::clear_overlay_removing` at `crates/store-overlay/src/files.rs:75:12`, `crates/store-overlay/src/files.rs::LayeredStore::clear_overlay_removing` at `crates/store-overlay/src/files.rs:77:16`, `crates/store-overlay/src/jobs.rs::LayeredStore::finish_index_job_removing` at `crates/store-overlay/src/jobs.rs:59:16`.

Move crates/store-writes/src/deletion.rs::delete_metadata to crates/store-connection.

## 37. deep · crates/resolve-base-paths-import · weight 576

6 library links. crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-paths-import depend on an interface implemented by crates/resolve-base-config.

## 38. deep · crates/tool-support-answers · weight 576

8 library links. crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-answers depend on an interface implemented by crates/tool-support-text.

## 39. deep · crates/store-counts · weight 574

7 library links. crates/store-counts → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-counts depend on an interface implemented by crates/store-connection.

## 40. deep · crates/store-connection · weight 564

6 library links. crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-connection depend on an interface implemented by crates/store-revisions.

## 41. deep · crates/tool-support-state · weight 560

7 library links. crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-state depend on an interface implemented by crates/tool-support-completeness.

## 42. deep · crates/tool-support-registry · weight 530

10 library links. crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-registry depend on an interface implemented by crates/tool-support-savings.

## 43. deep · crates/resolve-literal-holder · weight 528

8 library links. crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-literal-holder depend on an interface implemented by crates/resolve-base-resolver.

## 44. deep · crates/resolve-store-driver · weight 527

17 library links. crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-store-driver depend on an interface implemented by crates/resolve-driver.

## 45. deep · crates/index-resolution · weight 522

18 library links. crates/index-resolution → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/index-resolution depend on an interface implemented by crates/resolve-store-driver.

## 46. deep · crates/resolve-store-parallel · weight 522

18 library links. crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-store-parallel depend on an interface implemented by crates/resolve-store-driver.

## 47. deep · crates/index-engine · weight 513

19 library links. crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/index-engine depend on an interface implemented by crates/resolve-store-parallel.

## 48. deep · crates/resolve-driver · weight 512

16 library links. crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-driver depend on an interface implemented by crates/resolve-rust-receivers.

## 49. deep · crates/resolve-import-scope · weight 504

8 library links. crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-import-scope depend on an interface implemented by crates/resolve-base-resolver.

## 50. deep · crates/resolve-visibility · weight 504

9 library links. crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-visibility depend on an interface implemented by crates/resolve-literal-holder.

## 51. deep · crates/tool-support-savings · weight 504

9 library links. crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-savings depend on an interface implemented by crates/tool-support-answers.

## 52. deep · crates/resolve-rust-receivers · weight 495

15 library links. crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-receivers depend on an interface implemented by crates/resolve-rust-values.

## 53. deep · crates/index-build · weight 494

19 library links. crates/index-build → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/index-build depend on an interface implemented by crates/resolve-store-parallel.

## 54. deep · crates/tool-support-completeness · weight 492

6 library links. crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-completeness depend on an interface implemented by crates/tool-support-lookup.

## 55. deep · crates/resolve-base-config · weight 485

5 library links. crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-config depend on an interface implemented by crates/resolve-base-packages.

## 56. deep · crates/index-project · weight 480

20 library links. crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/index-project depend on an interface implemented by crates/index-engine.

## 57. deep · crates/resolve-rust-values · weight 476

14 library links. crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-values depend on an interface implemented by crates/resolve-rust-dispatch.

## 58. deep · crates/search-rank · weight 476

4 library links. crates/search-rank → crates/search-catalog → crates/graph-api → crates/graph-data → crates/shared-model.

Have crates/search-rank depend on an interface implemented by crates/search-catalog.

## 59. deep · crates/store-revisions · weight 475

5 library links. crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-revisions depend on an interface implemented by crates/store-query.

## 60. deep · crates/tool-support-lookup · weight 475

5 library links. crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-lookup depend on an interface implemented by crates/tool-support-folder.

## 61. misplaced · crates/resolve-framework-syntax · weight 470

Public item crates/resolve-framework-syntax/src/source_site.rs::source_site called by `crates/resolve-framework-express/src/handler_refs.rs::handler_refs` at `crates/resolve-framework-express/src/handler_refs.rs:36:29`, `crates/resolve-framework-express/src/handler_refs.rs::handler_refs` at `crates/resolve-framework-express/src/handler_refs.rs:44:20`, `crates/resolve-framework-go/src/go_routes.rs::go_routes` at `crates/resolve-framework-go/src/go_routes.rs:51:35`, `crates/resolve-framework-rust/src/push_rust_route.rs::push_rust_route` at `crates/resolve-framework-rust/src/push_rust_route.rs:28:24`, `crates/resolve-framework-rust/src/rust_attribute_routes.rs::rust_attribute_routes` at `crates/resolve-framework-rust/src/rust_attribute_routes.rs:38:35`, `crates/resolve-framework-spring/src/spring_route_nodes.rs::Routes::push` at `crates/resolve-framework-spring/src/spring_route_nodes.rs:68:48`, `crates/resolve-framework-spring/src/spring_value_bindings.rs::spring_value_bindings` at `crates/resolve-framework-spring/src/spring_value_bindings.rs:66:22`, `crates/resolve-framework-swift/src/vapor_closure_routes.rs::vapor_closure_routes` at `crates/resolve-framework-swift/src/vapor_closure_routes.rs:92:26`, `crates/resolve-framework-swift/src/vapor_on_routes.rs::vapor_on_routes` at `crates/resolve-framework-swift/src/vapor_on_routes.rs:45:22`, `crates/resolve-framework-swift/src/vapor_use_routes.rs::vapor_use_routes` at `crates/resolve-framework-swift/src/vapor_use_routes.rs:53:22`.

Move crates/resolve-framework-syntax/src/source_site.rs::source_site to crates/resolve-base-model.

## 62. deep · crates/resolve-python-attributes · weight 462

14 library links. crates/resolve-python-attributes → crates/resolve-python-methods → crates/resolve-python-globals → crates/resolve-python-builtins → crates/resolve-python-classes → crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-attributes depend on an interface implemented by crates/resolve-python-methods.

## 63. misplaced · crates/resolve-rust-members · weight 462

Public item crates/resolve-rust-members/src/rust_scoped_key.rs::rust_scoped_key called by `crates/resolve-rust-call-shape/src/rust_chained_call_by_name.rs::rust_chained_call_by_name` at `crates/resolve-rust-call-shape/src/rust_chained_call_by_name.rs:27:20`, `crates/resolve-rust-call-shape/tests/rust_call_shape.rs::chains_keep_their_receiver_under_the_normalized_key` at `crates/resolve-rust-call-shape/tests/rust_call_shape.rs:98:14` (test), `crates/resolve-rust-lookup/src/match_rust_use_bound_name.rs::match_rust_use_bound_name` at `crates/resolve-rust-lookup/src/match_rust_use_bound_name.rs:129:22`, `crates/resolve-rust-receivers/src/match_rust_call.rs::match_rust_call` at `crates/resolve-rust-receivers/src/match_rust_call.rs:29:26`, `crates/resolve-rust-receivers/src/rust_receiver_text.rs::rust_receiver_text` at `crates/resolve-rust-receivers/src/rust_receiver_text.rs:54:45`, `crates/resolve-rust-scope/src/is_rust_name_in_scope.rs::is_rust_name_in_scope` at `crates/resolve-rust-scope/src/is_rust_name_in_scope.rs:59:35`, `crates/resolve-visibility/src/is_visible_target_with_rust.rs::rust_visible` at `crates/resolve-visibility/src/is_visible_target_with_rust.rs:32:43`.

Move crates/resolve-rust-members/src/rust_scoped_key.rs::rust_scoped_key to crates/resolve-base-model.

## 64. deep · crates/index-status · weight 455

13 library links. crates/index-status → crates/index-frameworks → crates/resolve-frameworks → crates/resolve-framework-swift → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/index-status depend on an interface implemented by crates/index-frameworks.

## 65. deep · crates/resolve-rust-dispatch · weight 455

13 library links. crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-dispatch depend on an interface implemented by crates/resolve-rust-calls.

## 66. deep · crates/resolve-frameworks · weight 451

11 library links. crates/resolve-frameworks → crates/resolve-framework-swift → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-frameworks depend on an interface implemented by crates/resolve-framework-swift.

## 67. deep · crates/tool-support-folder · weight 448

4 library links. crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-folder depend on an interface implemented by crates/tool-protocol.

## 68. deep · crates/resolve-base-python · weight 445

5 library links. crates/resolve-base-python → crates/resolve-base-python-scope → crates/resolve-base-python-text → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-python depend on an interface implemented by crates/resolve-base-python-scope.

## 69. deep · crates/resolve-python-methods · weight 442

13 library links. crates/resolve-python-methods → crates/resolve-python-globals → crates/resolve-python-builtins → crates/resolve-python-classes → crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-methods depend on an interface implemented by crates/resolve-python-globals.

## 70. deep · crates/index-overlay · weight 441

21 library links. crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/index-overlay depend on an interface implemented by crates/index-project.

## 71. deep · crates/tool-support · weight 440

11 library links. crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support depend on an interface implemented by crates/tool-support-symbols.

## 72. deep · crates/index-frameworks · weight 432

12 library links. crates/index-frameworks → crates/resolve-frameworks → crates/resolve-framework-swift → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/index-frameworks depend on an interface implemented by crates/resolve-frameworks.

## 73. deep · crates/resolve-rust-calls · weight 432

12 library links. crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-calls depend on an interface implemented by crates/resolve-rust-type-lookup.

## 74. deep · crates/resolve-synthesis · weight 432

12 library links. crates/resolve-synthesis → crates/resolve-jsx-tags → crates/resolve-jsx-files → crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-synthesis depend on an interface implemented by crates/resolve-jsx-tags.

## 75. deep · crates/tool-support-grep · weight 432

9 library links. crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-grep depend on an interface implemented by crates/tool-support-hits.

## 76. misplaced · crates/store-query · weight 430

Public item crates/store-query/src/insert_or_ignore.rs::kinds_in called by `crates/store-reads/src/edges.rs::edges_of_kind` at `crates/store-reads/src/edges.rs:24:8`, `crates/store-reads/src/edges.rs::edges_out` at `crates/store-reads/src/edges.rs:34:26`, `crates/store-reads/src/edges.rs::edges_out_of` at `crates/store-reads/src/edges.rs:46:30`, `crates/store-reads/src/files.rs::edges_in` at `crates/store-reads/src/files.rs:71:26`, `crates/store-reads/src/files.rs::edges_into` at `crates/store-reads/src/files.rs:83:30`.

Move crates/store-query/src/insert_or_ignore.rs::kinds_in to crates/store-reads.

## 77. deep · crates/index-sync · weight 429

13 library links. crates/index-sync → crates/resolve-synthesis → crates/resolve-jsx-tags → crates/resolve-jsx-files → crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/index-sync depend on an interface implemented by crates/resolve-synthesis.

## 78. deep · crates/repo-state-freshness · weight 420

15 library links. crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/repo-state-freshness depend on an interface implemented by crates/store.

## 79. deep · crates/resolve-framework-aspnet · weight 420

10 library links. crates/resolve-framework-aspnet → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-aspnet depend on an interface implemented by crates/resolve-visibility.

## 80. deep · crates/resolve-framework-navigation · weight 420

10 library links. crates/resolve-framework-navigation → crates/resolve-framework-vue-router → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-navigation depend on an interface implemented by crates/resolve-framework-vue-router.

## 81. deep · crates/resolve-framework-rust · weight 420

10 library links. crates/resolve-framework-rust → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-rust depend on an interface implemented by crates/resolve-visibility.

## 82. deep · crates/resolve-framework-spring · weight 420

10 library links. crates/resolve-framework-spring → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-spring depend on an interface implemented by crates/resolve-visibility.

## 83. deep · crates/resolve-framework-swift · weight 420

10 library links. crates/resolve-framework-swift → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-swift depend on an interface implemented by crates/resolve-visibility.

## 84. deep · crates/resolve-python-globals · weight 420

12 library links. crates/resolve-python-globals → crates/resolve-python-builtins → crates/resolve-python-classes → crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-globals depend on an interface implemented by crates/resolve-python-builtins.

## 85. deep · crates/builder-layers · weight 418

22 library links. crates/builder-layers → crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/builder-layers depend on an interface implemented by crates/index-overlay.

## 86. deep · crates/graph-lookup · weight 416

4 library links. crates/graph-lookup → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/graph-lookup depend on an interface implemented by crates/tool-protocol.

## 87. deep · crates/tool-support-symbols · weight 410

10 library links. crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-symbols depend on an interface implemented by crates/tool-support-savings.

## 88. deep · crates/resolve-jsx-tags · weight 407

11 library links. crates/resolve-jsx-tags → crates/resolve-jsx-files → crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-jsx-tags depend on an interface implemented by crates/resolve-jsx-files.

## 89. deep · crates/resolve-python-builtins · weight 407

11 library links. crates/resolve-python-builtins → crates/resolve-python-classes → crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-builtins depend on an interface implemented by crates/resolve-python-classes.

## 90. deep · crates/resolve-rust-type-lookup · weight 407

11 library links. crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-type-lookup depend on an interface implemented by crates/resolve-rust-lookup.

## 91. deep · crates/index-stamps · weight 406

14 library links. crates/index-stamps → crates/index-status → crates/index-frameworks → crates/resolve-frameworks → crates/resolve-framework-swift → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/index-stamps depend on an interface implemented by crates/index-status.

## 92. deep · crates/resolve-lua · weight 406

7 library links. crates/resolve-lua → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-lua depend on an interface implemented by crates/resolve-base-paths-import.

## 93. deep · crates/tool-support-revision · weight 405

5 library links. crates/tool-support-revision → crates/tool-support-checkpoint → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-revision depend on an interface implemented by crates/tool-support-checkpoint.

## 94. duplicate · crates/extract-base · weight 405

Identical library bodies after normalization (30 tokens). `crates/extract-base/src/text.rs::is_js_word` at `crates/extract-base/src/text.rs:11:0`, `crates/resolve-framework-vue-router/src/component_of.rs::is_extension` at `crates/resolve-framework-vue-router/src/component_of.rs:32:0`, `crates/resolve-jvm-receiver/src/java_field_type.rs::word` at `crates/resolve-jvm-receiver/src/java_field_type.rs:11:0`, `crates/resolve-receiver-words/src/is_word.rs::is_word` at `crates/resolve-receiver-words/src/is_word.rs:4:0`.

Keep one copy in the lowest unit that covers every caller.

## 95. deep · crates/resolve-rust-scope · weight 400

8 library links. crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-scope depend on an interface implemented by crates/resolve-rust-items.

## 96. misplaced · crates/resolve-framework-syntax · weight 400

Public item crates/resolve-framework-syntax/src/now_millis.rs::now_millis called by `crates/resolve-framework-astro/src/astro_framework.rs::AstroFramework::extract` at `crates/resolve-framework-astro/src/astro_framework.rs:34:44`, `crates/resolve-framework-express/src/express_framework.rs::ExpressFramework::extract` at `crates/resolve-framework-express/src/express_framework.rs:47:38`, `crates/resolve-framework-go/src/go_framework.rs::GoFramework::extract` at `crates/resolve-framework-go/src/go_framework.rs:37:33`, `crates/resolve-framework-navigation/src/vue_router_framework.rs::VueRouterFramework::extract` at `crates/resolve-framework-navigation/src/vue_router_framework.rs:50:42`, `crates/resolve-framework-rust/src/rust_framework.rs::RustFramework::extract` at `crates/resolve-framework-rust/src/rust_framework.rs:36:36`, `crates/resolve-framework-spring/src/spring_framework.rs::SpringFramework::extract` at `crates/resolve-framework-spring/src/spring_framework.rs:34:38`, `crates/resolve-framework-svelte/src/svelte_framework.rs::SvelteFramework::extract` at `crates/resolve-framework-svelte/src/svelte_framework.rs:45:43`, `crates/resolve-framework-swift/src/vapor_framework.rs::VaporFramework::extract` at `crates/resolve-framework-swift/src/vapor_framework.rs:49:37`.

Move crates/resolve-framework-syntax/src/now_millis.rs::now_millis to crates/resolve-base-model.

## 97. deep · crates/resolve-callbacks · weight 396

12 library links. crates/resolve-callbacks → crates/resolve-python-builtins → crates/resolve-python-classes → crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-callbacks depend on an interface implemented by crates/resolve-python-builtins.

## 98. deep · crates/resolve-cpp-receiver · weight 396

12 library links. crates/resolve-cpp-receiver → crates/resolve-cpp-using → crates/resolve-cpp-lookup → crates/resolve-cpp-headers → crates/resolve-cpp-macros → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-receiver depend on an interface implemented by crates/resolve-cpp-using.

## 99. deep · crates/resolve-dart-chain-type · weight 396

12 library links. crates/resolve-dart-chain-type → crates/resolve-dart-members → crates/resolve-dart-scope → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-chain-type depend on an interface implemented by crates/resolve-dart-members.

## 100. deep · crates/index-rebind · weight 392

14 library links. crates/index-rebind → crates/index-sync → crates/resolve-synthesis → crates/resolve-jsx-tags → crates/resolve-jsx-files → crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/index-rebind depend on an interface implemented by crates/index-sync.

## 101. deep · crates/index-replacement · weight 392

14 library links. crates/index-replacement → crates/index-sync → crates/resolve-synthesis → crates/resolve-jsx-tags → crates/resolve-jsx-files → crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/index-replacement depend on an interface implemented by crates/index-sync.

## 102. deep · crates/resolve-base-aliases · weight 392

4 library links. crates/resolve-base-aliases → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-aliases depend on an interface implemented by crates/resolve-base-jsonc.

## 103. deep · crates/resolve-base-packages · weight 392

4 library links. crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-packages depend on an interface implemented by crates/resolve-base-jsonc.

## 104. deep · crates/tool-support-hits · weight 392

8 library links. crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-hits depend on an interface implemented by crates/tool-support-text.

## 105. deep · crates/graph-store · weight 390

15 library links. crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/graph-store depend on an interface implemented by crates/store.

## 106. deep · crates/resolve-framework-vue-router · weight 387

9 library links. crates/resolve-framework-vue-router → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-vue-router depend on an interface implemented by crates/resolve-import-scope.

## 107. deep · crates/store-query · weight 384

4 library links. crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/store-query depend on an interface implemented by crates/store-kit.

## 108. deep · crates/resolve-jsx-files · weight 380

10 library links. crates/resolve-jsx-files → crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-jsx-files depend on an interface implemented by crates/resolve-react-components.

## 109. deep · crates/resolve-python-classes · weight 380

10 library links. crates/resolve-python-classes → crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-classes depend on an interface implemented by crates/resolve-python-module-scope.

## 110. deep · crates/resolve-rust-lookup · weight 380

10 library links. crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-lookup depend on an interface implemented by crates/resolve-rust-types.

## 111. deep · crates/tool-support-xiu · weight 376

8 library links. crates/tool-support-xiu → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-xiu depend on an interface implemented by crates/tool-support-state.

## 112. deep · crates/resolve-cpp-using · weight 374

11 library links. crates/resolve-cpp-using → crates/resolve-cpp-lookup → crates/resolve-cpp-headers → crates/resolve-cpp-macros → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-using depend on an interface implemented by crates/resolve-cpp-lookup.

## 113. deep · crates/resolve-dart-members · weight 374

11 library links. crates/resolve-dart-members → crates/resolve-dart-scope → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-members depend on an interface implemented by crates/resolve-dart-scope.

## 114. deep · crates/tool-support-arguments · weight 364

4 library links. crates/tool-support-arguments → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-arguments depend on an interface implemented by crates/tool-protocol.

## 115. deep · crates/resolve-exact · weight 363

11 library links. crates/resolve-exact → crates/resolve-filters → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-exact depend on an interface implemented by crates/resolve-filters.

## 116. deep · crates/resolve-gates · weight 363

11 library links. crates/resolve-gates → crates/resolve-filters → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-gates depend on an interface implemented by crates/resolve-filters.

## 117. deep · crates/resolve-base-python-scope · weight 360

4 library links. crates/resolve-base-python-scope → crates/resolve-base-python-text → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-python-scope depend on an interface implemented by crates/resolve-base-python-text.

## 118. deep · crates/resolve-rust-items · weight 357

7 library links. crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-items depend on an interface implemented by crates/resolve-rust-modules.

## 119. duplicate · crates/graph-memory · weight 354

Identical test/library bodies after normalization (25 tokens). `crates/graph-memory/src/in_memory_graph_reader.rs::InMemoryGraph::node_by_id` at `crates/graph-memory/src/in_memory_graph_reader.rs:20:4`, `crates/resolve-jsx-tags/tests/parents.rs::Fixture::node_by_id` at `crates/resolve-jsx-tags/tests/parents.rs:54:4` (test), `crates/resolve-jsx-tags/tests/render.rs::Fixture::node_by_id` at `crates/resolve-jsx-tags/tests/render.rs:54:4` (test), `crates/resolve-pascal-form/tests/support/mod.rs::Graph::node_by_id` at `crates/resolve-pascal-form/tests/support/mod.rs:15:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 120. deep · crates/project-fake · weight 352

4 library links. crates/project-fake → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/project-fake depend on an interface implemented by crates/tool-protocol.

## 121. deep · crates/resolve-python-module-scope · weight 351

9 library links. crates/resolve-python-module-scope → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-module-scope depend on an interface implemented by crates/resolve-import-scope.

## 122. deep · crates/resolve-react-components · weight 351

9 library links. crates/resolve-react-components → crates/resolve-import-scope → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-react-components depend on an interface implemented by crates/resolve-import-scope.

## 123. deep · crates/resolve-rust-types · weight 351

9 library links. crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-types depend on an interface implemented by crates/resolve-rust-scope.

## 124. deep · crates/resolve-cpp-lookup · weight 350

10 library links. crates/resolve-cpp-lookup → crates/resolve-cpp-headers → crates/resolve-cpp-macros → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-lookup depend on an interface implemented by crates/resolve-cpp-headers.

## 125. deep · crates/resolve-dart-scope · weight 350

10 library links. crates/resolve-dart-scope → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-scope depend on an interface implemented by crates/resolve-visibility.

## 126. deep · crates/resolve-filters · weight 350

10 library links. crates/resolve-filters → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-filters depend on an interface implemented by crates/resolve-visibility.

## 127. deep · crates/tool-support-checkpoint · weight 348

4 library links. crates/tool-support-checkpoint → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-checkpoint depend on an interface implemented by crates/tool-protocol.

## 128. deep · crates/resolve-js-code-binds-name · weight 345

5 library links. crates/resolve-js-code-binds-name → crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-js-code-binds-name depend on an interface implemented by crates/resolve-framework-object-literal.

## 129. deep · crates/resolve-rust-modules · weight 342

6 library links. crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-modules depend on an interface implemented by crates/resolve-rust-roots.

## 130. deep · crates/server-host-session · weight 340

20 library links. crates/server-host-session → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-session depend on an interface implemented by crates/builder-folder.

## 131. deep · crates/source-files · weight 340

5 library links. crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/source-files depend on an interface implemented by crates/source-files-git.

## 132. deep · crates/resolve-name-memo · weight 336

4 library links. crates/resolve-name-memo → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-name-memo depend on an interface implemented by crates/resolve-syntax.

## 133. deep · crates/tool-support-diff · weight 336

7 library links. crates/tool-support-diff → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-diff depend on an interface implemented by crates/search.

## 134. misplaced · crates/store-reads · weight 336

Public item crates/store-reads/src/lookups.rs::nodes_by_ids called by `crates/store-explore/src/indexed_name_substring.rs::search_index` at `crates/store-explore/src/indexed_name_substring.rs:104:8`, `crates/store-handle/src/nodes.rs::Store::nodes_by_ids` at `crates/store-handle/src/nodes.rs:30:8`, `crates/store-resolve/src/failed_references_named.rs::failed_references_named` at `crates/store-resolve/src/failed_references_named.rs:22:8`, `crates/store-resolve/src/failed_references_named.rs::failed_references_with_full_name` at `crates/store-resolve/src/failed_references_named.rs:40:8`.

Move crates/store-reads/src/lookups.rs::nodes_by_ids to crates/store-connection.

## 135. deep · crates/resolve-const-alias · weight 333

9 library links. crates/resolve-const-alias → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-const-alias depend on an interface implemented by crates/resolve-literal-holder.

## 136. deep · crates/resolve-cfml · weight 330

10 library links. crates/resolve-cfml → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cfml depend on an interface implemented by crates/resolve-visibility.

## 137. deep · crates/resolve-objc · weight 330

10 library links. crates/resolve-objc → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-objc depend on an interface implemented by crates/resolve-visibility.

## 138. deep · crates/resolve-swift-labels · weight 330

10 library links. crates/resolve-swift-labels → crates/resolve-visibility → crates/resolve-literal-holder → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-swift-labels depend on an interface implemented by crates/resolve-visibility.

## 139. deep · crates/resolve-local-types · weight 329

7 library links. crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-local-types depend on an interface implemented by crates/resolve-method-owners.

## 140. deep · crates/resolve-cpp-headers · weight 324

9 library links. crates/resolve-cpp-headers → crates/resolve-cpp-macros → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-headers depend on an interface implemented by crates/resolve-cpp-macros.

## 141. deep · crates/builder-process-client · weight 322

23 library links. crates/builder-process-client → crates/builder-layers → crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/builder-process-client depend on an interface implemented by crates/builder-layers.

## 142. deep · crates/builder-holds · weight 320

20 library links. crates/builder-holds → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-holds depend on an interface implemented by crates/builder-folder.

## 143. deep · crates/resolve-method-owners · weight 318

6 library links. crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-method-owners depend on an interface implemented by crates/resolve-swift-call-shape.

## 144. deep · crates/resolve-rust-context · weight 316

4 library links. crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-context depend on an interface implemented by crates/resolve-rust-uses.

## 145. deep · crates/resolve-rust-roots · weight 315

5 library links. crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-roots depend on an interface implemented by crates/resolve-rust-context.

## 146. deep · crates/resolve-framework-object-literal · weight 312

4 library links. crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-object-literal depend on an interface implemented by crates/resolve-syntax.

## 147. deep · crates/extract-base · weight 308

4 library links. crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-base depend on an interface implemented by crates/source-files-limits.

## 148. deep · crates/resolve-go-memo · weight 304

4 library links. crates/resolve-go-memo → crates/resolve-go-scope → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-memo depend on an interface implemented by crates/resolve-go-scope.

## 149. deep · crates/resolve-csharp-receiver · weight 297

9 library links. crates/resolve-csharp-receiver → crates/resolve-csharp-visibility → crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-csharp-receiver depend on an interface implemented by crates/resolve-csharp-visibility.

## 150. deep · crates/resolve-go-calls · weight 297

9 library links. crates/resolve-go-calls → crates/resolve-go-values → crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-calls depend on an interface implemented by crates/resolve-go-values.

## 151. deep · crates/resolve-pascal-parenless · weight 297

9 library links. crates/resolve-pascal-parenless → crates/resolve-pascal-calls → crates/resolve-pascal-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-pascal-parenless depend on an interface implemented by crates/resolve-pascal-calls.

## 152. deep · crates/resolve-php-receiver · weight 297

9 library links. crates/resolve-php-receiver → crates/resolve-php → crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-php-receiver depend on an interface implemented by crates/resolve-php.

## 153. deep · crates/resolve-ts-fields · weight 297

9 library links. crates/resolve-ts-fields → crates/resolve-ts-declarations → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-ts-fields depend on an interface implemented by crates/resolve-ts-declarations.

## 154. deep · crates/resolve-cpp-macros · weight 296

8 library links. crates/resolve-cpp-macros → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-macros depend on an interface implemented by crates/resolve-base-resolver.

## 155. deep · crates/tool-support-focus · weight 296

4 library links. crates/tool-support-focus → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-support-focus depend on an interface implemented by crates/tool-protocol.

## 156. deep · crates/extract-language · weight 288

8 library links. crates/extract-language → crates/extract-markup → crates/extract-walkers → crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-language depend on an interface implemented by crates/extract-markup.

## 157. deep · crates/resolve-go-values · weight 288

8 library links. crates/resolve-go-values → crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-values depend on an interface implemented by crates/resolve-local-types.

## 158. deep · crates/builder-ensure · weight 286

22 library links. crates/builder-ensure → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-ensure depend on an interface implemented by crates/builder-registry.

## 159. deep · crates/builder-maintenance · weight 286

22 library links. crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-maintenance depend on an interface implemented by crates/builder-registry.

## 160. deep · crates/resolve-javascript · weight 280

8 library links. crates/resolve-javascript → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-javascript depend on an interface implemented by crates/resolve-base-resolver.

## 161. deep · crates/resolve-react-loaders · weight 280

7 library links. crates/resolve-react-loaders → crates/resolve-react-scopes → crates/resolve-react-bindings → crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-react-loaders depend on an interface implemented by crates/resolve-react-scopes.

## 162. deep · crates/resolve-written-receiver · weight 280

4 library links. crates/resolve-written-receiver → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-written-receiver depend on an interface implemented by crates/resolve-syntax.

## 163. deep · crates/builder-commands · weight 276

23 library links. crates/builder-commands → crates/builder-ensure → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-commands depend on an interface implemented by crates/builder-ensure.

## 164. deep · crates/builder-jobs · weight 276

23 library links. crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-jobs depend on an interface implemented by crates/builder-maintenance.

## 165. deep · crates/source-files-git · weight 276

4 library links. crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/source-files-git depend on an interface implemented by crates/source-files-ignore.

## 166. deep · crates/resolve-swift-call-shape · weight 275

5 library links. crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-swift-call-shape depend on an interface implemented by crates/resolve-member-types.

## 167. deep · crates/graph · weight 272

16 library links. crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/graph depend on an interface implemented by crates/graph-store.

## 168. deep · crates/resolve-csharp-visibility · weight 272

8 library links. crates/resolve-csharp-visibility → crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-csharp-visibility depend on an interface implemented by crates/resolve-local-types.

## 169. deep · crates/resolve-pascal-calls · weight 272

8 library links. crates/resolve-pascal-calls → crates/resolve-pascal-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-pascal-calls depend on an interface implemented by crates/resolve-pascal-types.

## 170. deep · crates/resolve-php · weight 272

8 library links. crates/resolve-php → crates/resolve-local-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-php depend on an interface implemented by crates/resolve-local-types.

## 171. deep · crates/resolve-ts-declarations · weight 272

8 library links. crates/resolve-ts-declarations → crates/resolve-base-resolver → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-ts-declarations depend on an interface implemented by crates/resolve-base-resolver.

## 172. deep · crates/builder-service · weight 264

24 library links. crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-service depend on an interface implemented by crates/builder-jobs.

## 173. deep · crates/resolve-lua-receiver · weight 264

8 library links. crates/resolve-lua-receiver → crates/resolve-lua → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-lua-receiver depend on an interface implemented by crates/resolve-lua.

## 174. duplicate · crates/extract-base · weight 264

Identical library bodies after normalization (51 tokens). `crates/extract-base/src/receivers/is_word_name.rs::is_word_name` at `crates/extract-base/src/receivers/is_word_name.rs:6:0`, `crates/extract-preparse-csharp/src/csharp_metadata.rs::is_identifier` at `crates/extract-preparse-csharp/src/csharp_metadata.rs:86:0`, `crates/resolve-cpp-syntax/src/is_cpp_identifier.rs::is_cpp_identifier` at `crates/resolve-cpp-syntax/src/is_cpp_identifier.rs:5:0`, `crates/resolve-swift-types/src/declared_supertypes.rs::is_identifier` at `crates/resolve-swift-types/src/declared_supertypes.rs:23:0`.

Keep one copy in the lowest unit that covers every caller.

## 175. deep · crates/resolve-go-qualifiers · weight 260

5 library links. crates/resolve-go-qualifiers → crates/resolve-go-memo → crates/resolve-go-scope → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-qualifiers depend on an interface implemented by crates/resolve-go-memo.

## 176. deep · crates/extract-markup · weight 259

7 library links. crates/extract-markup → crates/extract-walkers → crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-markup depend on an interface implemented by crates/extract-walkers.

## 177. deep · crates/resolve-interface · weight 259

7 library links. crates/resolve-interface → crates/resolve-go-implements → crates/resolve-go-qualifiers → crates/resolve-go-memo → crates/resolve-go-scope → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-interface depend on an interface implemented by crates/resolve-go-implements.

## 178. deep · crates/resolve-rust-impls · weight 255

5 library links. crates/resolve-rust-impls → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-impls depend on an interface implemented by crates/resolve-rust-context.

## 179. deep · crates/resolve-framework-sveltekit-router · weight 250

5 library links. crates/resolve-framework-sveltekit-router → crates/resolve-framework-route-table → crates/resolve-framework-href → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-sveltekit-router depend on an interface implemented by crates/resolve-framework-route-table.

## 180. misplaced · crates/store-query · weight 249

Public item crates/store-query/src/insert_or_ignore.rs::prerequisite_kinds_term called by `crates/store-merge/src/pending_in_place.rs::pending_in_place` at `crates/store-merge/src/pending_in_place.rs:32:21`, `crates/store-resolve/src/failed_references_named.rs::pending_references_after` at `crates/store-resolve/src/failed_references_named.rs:89:17`, `crates/store-resolve/src/pending_references_in_files_after.rs::pending_references_in_files_after` at `crates/store-resolve/src/pending_references_in_files_after.rs:48:21`.

Move crates/store-query/src/insert_or_ignore.rs::prerequisite_kinds_term to crates/store-kit.

## 181. misplaced · crates/store-query · weight 249

Public item crates/store-query/src/reference_kinds_in.rs::reference_kinds_in called by `crates/store-resolve/src/edge_source_nodes.rs::failed_references_from_nodes` at `crates/store-resolve/src/edge_source_nodes.rs:89:22`, `crates/store-resolve/src/references_from.rs::references_from` at `crates/store-resolve/src/references_from.rs:19:22`, `crates/store-resolve/src/references_from.rs::references_from_nodes` at `crates/store-resolve/src/references_from.rs:33:22`.

Move crates/store-query/src/reference_kinds_in.rs::reference_kinds_in to crates/store-resolve.

## 182. deep · crates/extract-walkers · weight 246

6 library links. crates/extract-walkers → crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-walkers depend on an interface implemented by crates/extract-vbnet.

## 183. deep · crates/resolve-react-scopes · weight 246

6 library links. crates/resolve-react-scopes → crates/resolve-react-bindings → crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-react-scopes depend on an interface implemented by crates/resolve-react-bindings.

## 184. misplaced · crates/store-revisions · weight 246

Public item crates/store-revisions/src/counters.rs::now_millis called by `crates/store-handle/src/bulk.rs::Store::with_cold_build` at `crates/store-handle/src/bulk.rs:74:29`, `crates/store-overlay/src/files.rs::LayeredStore::write_batch_pinned` at `crates/store-overlay/src/files.rs:89:101`, `crates/store-overlay/src/open.rs::LayeredStore::create` at `crates/store-overlay/src/open.rs:30:18`.

Move crates/store-revisions/src/counters.rs::now_millis to crates/store-query.

## 185. deep · crates/resolve-dart-locals · weight 245

7 library links. crates/resolve-dart-locals → crates/resolve-dart-bindings → crates/resolve-dart-blocks → crates/resolve-dart-lexer → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-locals depend on an interface implemented by crates/resolve-dart-bindings.

## 186. deep · crates/resolve-pascal-types · weight 245

7 library links. crates/resolve-pascal-types → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-pascal-types depend on an interface implemented by crates/resolve-method-owners.

## 187. deep · crates/server-host-control · weight 242

22 library links. crates/server-host-control → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-control depend on an interface implemented by crates/builder-registry.

## 188. deep · crates/server-host-pinned · weight 242

22 library links. crates/server-host-pinned → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-pinned depend on an interface implemented by crates/builder-registry.

## 189. deep · crates/resolve-python-filter · weight 238

7 library links. crates/resolve-python-filter → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-filter depend on an interface implemented by crates/resolve-base-paths-import.

## 190. deep · crates/tool-node-file · weight 238

17 library links. crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-node-file depend on an interface implemented by crates/graph.

## 191. deep · crates/resolve-python-text · weight 234

6 library links. crates/resolve-python-text → crates/resolve-base-python → crates/resolve-base-python-scope → crates/resolve-base-python-text → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-python-text depend on an interface implemented by crates/resolve-base-python.

## 192. deep · crates/resolve-qualified · weight 234

6 library links. crates/resolve-qualified → crates/resolve-go-qualifiers → crates/resolve-go-memo → crates/resolve-go-scope → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-qualified depend on an interface implemented by crates/resolve-go-qualifiers.

## 193. misplaced · crates/store-merge · weight 234

Public item crates/store-merge/src/merged_prefix_matches.rs::merged_value_counts called by `crates/store-overlay/src/counts.rs::LayeredStore::node_kind_counts` at `crates/store-overlay/src/counts.rs:35:11`, `crates/store-overlay/src/counts.rs::LayeredStore::edge_kind_counts` at `crates/store-overlay/src/counts.rs:46:11`, `crates/store-overlay/src/counts.rs::LayeredStore::file_language_counts` at `crates/store-overlay/src/counts.rs:57:11`.

Move crates/store-merge/src/merged_prefix_matches.rs::merged_value_counts to crates/store-overlay.

## 194. deep · crates/resolve-jvm-receiver · weight 231

7 library links. crates/resolve-jvm-receiver → crates/resolve-method-owners → crates/resolve-swift-call-shape → crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-jvm-receiver depend on an interface implemented by crates/resolve-method-owners.

## 195. deep · crates/resolve-vbnet · weight 231

7 library links. crates/resolve-vbnet → crates/resolve-vbnet-receiver → crates/resolve-vbnet-lookup → crates/resolve-vbnet-source → crates/resolve-vbnet-kinds → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-vbnet depend on an interface implemented by crates/resolve-vbnet-receiver.

## 196. deep · crates/resolve-go-implements · weight 228

6 library links. crates/resolve-go-implements → crates/resolve-go-qualifiers → crates/resolve-go-memo → crates/resolve-go-scope → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-implements depend on an interface implemented by crates/resolve-go-qualifiers.

## 197. deep · crates/server-host-launch · weight 228

19 library links. crates/server-host-launch → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-launch depend on an interface implemented by crates/host-lock.

## 198. misplaced · crates/resolve-go-syntax · weight 228

Public item crates/resolve-go-syntax/src/is_go_type_literal.rs::is_go_type_literal called by `crates/resolve-go-specs/src/go_element_of.rs::go_element_of` at `crates/resolve-go-specs/src/go_element_of.rs:40:7`, `crates/resolve-go-values/src/go_expr_type.rs::go_expr_type` at `crates/resolve-go-values/src/go_expr_type.rs:73:37`, `crates/resolve-go-values/src/go_field_type_of.rs::go_field_type_of` at `crates/resolve-go-values/src/go_field_type_of.rs:34:32`, `crates/resolve-go-values/src/go_method_on_element.rs::go_method_on_element` at `crates/resolve-go-values/src/go_method_on_element.rs:31:32`, `crates/resolve-go-values/src/go_method_result_type.rs::go_method_result_type` at `crates/resolve-go-values/src/go_method_result_type.rs:43:45`, `crates/resolve-go-values/src/go_valued_has_no_project_methods.rs::go_valued_has_no_project_methods` at `crates/resolve-go-values/src/go_valued_has_no_project_methods.rs:14:32`.

Move crates/resolve-go-syntax/src/is_go_type_literal.rs::is_go_type_literal to crates/resolve-go-scope.

## 199. misplaced · crates/resolve-pascal-outline · weight 228

Public item crates/resolve-pascal-outline/src/longest_declaration.rs::longest_declaration called by `crates/resolve-pascal-routines/src/class_of_routine.rs::class_of_routine` at `crates/resolve-pascal-routines/src/class_of_routine.rs:30:14`, `crates/resolve-pascal-routines/src/class_of_routine.rs::class_of_routine` at `crates/resolve-pascal-routines/src/class_of_routine.rs:31:20`, `crates/resolve-pascal-units/src/class_by_qualified_name.rs::class_by_qualified_name` at `crates/resolve-pascal-units/src/class_by_qualified_name.rs:34:8`, `crates/resolve-pascal-units/src/class_by_qualified_name.rs::class_by_qualified_name` at `crates/resolve-pascal-units/src/class_by_qualified_name.rs:36:12`, `crates/resolve-pascal-units/src/class_by_qualified_name.rs::class_by_qualified_name` at `crates/resolve-pascal-units/src/class_by_qualified_name.rs:42:33`, `crates/resolve-pascal-units/src/class_named.rs::class_named` at `crates/resolve-pascal-units/src/class_named.rs:46:18`.

Move crates/resolve-pascal-outline/src/longest_declaration.rs::longest_declaration to crates/resolve-base-model.

## 200. deep · crates/builder-process-host · weight 225

25 library links. crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-process-host depend on an interface implemented by crates/builder-service.

## 201. deep · crates/resolve-csharp-scope · weight 225

5 library links. crates/resolve-csharp-scope → crates/resolve-name-memo → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-csharp-scope depend on an interface implemented by crates/resolve-name-memo.

## 202. deep · crates/resolve-member-types · weight 224

4 library links. crates/resolve-member-types → crates/resolve-receiver-patterns → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-member-types depend on an interface implemented by crates/resolve-receiver-patterns.

## 203. deep · crates/extract-recovery · weight 222

6 library links. crates/extract-recovery → crates/extract-preparse-kotlin → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-recovery depend on an interface implemented by crates/extract-preparse-kotlin.

## 204. deep · crates/resolve-go-specs · weight 222

6 library links. crates/resolve-go-specs → crates/resolve-go-types → crates/resolve-method-on-type → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-specs depend on an interface implemented by crates/resolve-go-types.

## 205. deep · crates/resolve-sveltekit · weight 222

6 library links. crates/resolve-sveltekit → crates/resolve-framework-sveltekit-router → crates/resolve-framework-route-table → crates/resolve-framework-href → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-sveltekit depend on an interface implemented by crates/resolve-framework-sveltekit-router.

## 206. misplaced · crates/resolve-go-memo · weight 222

Public item crates/resolve-go-memo/src/is_go_test_file.rs::is_go_test_file called by `crates/resolve-go-values/src/go_called_type.rs::package_functions` at `crates/resolve-go-values/src/go_called_type.rs:83:21`, `crates/resolve-go-values/src/go_called_type.rs::package_functions` at `crates/resolve-go-values/src/go_called_type.rs:85:63`, `crates/resolve-go-values/src/go_called_type.rs::package_functions` at `crates/resolve-go-values/src/go_called_type.rs:85:94`, `crates/resolve-go-values/src/go_package_var_type_text.rs::go_package_var_type_text` at `crates/resolve-go-values/src/go_package_var_type_text.rs:40:13`, `crates/resolve-go-values/src/go_package_var_type_text.rs::go_package_var_type_text` at `crates/resolve-go-values/src/go_package_var_type_text.rs:42:55`, `crates/resolve-go-values/src/go_package_var_type_text.rs::go_package_var_type_text` at `crates/resolve-go-values/src/go_package_var_type_text.rs:42:86`.

Move crates/resolve-go-memo/src/is_go_test_file.rs::is_go_test_file to crates/resolve-go-values.

## 207. deep · crates/resolve-base-snapshot · weight 217

7 library links. crates/resolve-base-snapshot → crates/resolve-base-paths-import → crates/resolve-base-config → crates/resolve-base-packages → crates/resolve-base-jsonc → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-base-snapshot depend on an interface implemented by crates/resolve-base-paths-import.

## 208. deep · crates/resolve-dart-bindings · weight 216

6 library links. crates/resolve-dart-bindings → crates/resolve-dart-blocks → crates/resolve-dart-lexer → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-bindings depend on an interface implemented by crates/resolve-dart-blocks.

## 209. deep · crates/resolve-dart-library · weight 216

6 library links. crates/resolve-dart-library → crates/resolve-dart-packages → crates/resolve-name-memo → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-library depend on an interface implemented by crates/resolve-dart-packages.

## 210. deep · crates/tool-nav-json · weight 216

12 library links. crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-nav-json depend on an interface implemented by crates/tool-support.

## 211. deep · crates/resolve-react-bindings · weight 215

5 library links. crates/resolve-react-bindings → crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-react-bindings depend on an interface implemented by crates/resolve-framework-object-literal.

## 212. deep · crates/resolve-framework-route-table · weight 212

4 library links. crates/resolve-framework-route-table → crates/resolve-framework-href → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-route-table depend on an interface implemented by crates/resolve-framework-href.

## 213. deep · crates/resolve-method-on-type · weight 212

4 library links. crates/resolve-method-on-type → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-method-on-type depend on an interface implemented by crates/resolve-rank.

## 214. deep · crates/extract-arkts · weight 210

5 library links. crates/extract-arkts → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-arkts depend on an interface implemented by crates/extract-base.

## 215. deep · crates/extract-cfml · weight 210

5 library links. crates/extract-cfml → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-cfml depend on an interface implemented by crates/extract-base.

## 216. deep · crates/extract-cobol · weight 210

5 library links. crates/extract-cobol → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-cobol depend on an interface implemented by crates/extract-base.

## 217. deep · crates/extract-erlang · weight 210

5 library links. crates/extract-erlang → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-erlang depend on an interface implemented by crates/extract-base.

## 218. deep · crates/extract-nix · weight 210

5 library links. crates/extract-nix → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-nix depend on an interface implemented by crates/extract-base.

## 219. deep · crates/extract-objc · weight 210

5 library links. crates/extract-objc → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-objc depend on an interface implemented by crates/extract-base.

## 220. deep · crates/extract-pascal · weight 210

5 library links. crates/extract-pascal → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-pascal depend on an interface implemented by crates/extract-base.

## 221. deep · crates/extract-solidity · weight 210

5 library links. crates/extract-solidity → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-solidity depend on an interface implemented by crates/extract-base.

## 222. deep · crates/extract-terraform · weight 210

5 library links. crates/extract-terraform → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-terraform depend on an interface implemented by crates/extract-base.

## 223. deep · crates/extract-vbnet · weight 210

5 library links. crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-vbnet depend on an interface implemented by crates/extract-base.

## 224. deep · crates/server-host-transport · weight 210

21 library links. crates/server-host-transport → crates/server-host-session → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-transport depend on an interface implemented by crates/server-host-session.

## 225. misplaced · crates/resolve-pascal-outline · weight 210

Public item crates/resolve-pascal-outline/src/is_data_kind.rs::is_data_kind called by `crates/resolve-pascal-calls/src/gate_pascal_call.rs::gate_pascal_call` at `crates/resolve-pascal-calls/src/gate_pascal_call.rs:32:7`, `crates/resolve-pascal-calls/src/gate_pascal_call.rs::to_declaration` at `crates/resolve-pascal-calls/src/gate_pascal_call.rs:95:42`, `crates/resolve-pascal-calls/src/match_pascal_nested_call.rs::from_nested_routine` at `crates/resolve-pascal-calls/src/match_pascal_nested_call.rs:35:44`, `crates/resolve-pascal-calls/src/match_pascal_system_call.rs::match_pascal_system_call` at `crates/resolve-pascal-calls/src/match_pascal_system_call.rs:24:7`, `crates/resolve-pascal-parenless/src/assigned_routine_type.rs::assigned_routine_type` at `crates/resolve-pascal-parenless/src/assigned_routine_type.rs:33:8`, `crates/resolve-pascal-parenless/src/member_through_path.rs::member_through_path` at `crates/resolve-pascal-parenless/src/member_through_path.rs:27:33`.

Move crates/resolve-pascal-outline/src/is_data_kind.rs::is_data_kind to crates/resolve-base-model.

## 226. deep · crates/builder-process · weight 208

26 library links. crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder-process depend on an interface implemented by crates/builder-process-host.

## 227. deep · crates/resolve-cpp-overloads · weight 204

6 library links. crates/resolve-cpp-overloads → crates/resolve-cpp-templates → crates/resolve-cpp-syntax → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-overloads depend on an interface implemented by crates/resolve-cpp-templates.

## 228. deep · crates/resolve-js-bindings · weight 204

6 library links. crates/resolve-js-bindings → crates/resolve-js-code-binds-name → crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-js-bindings depend on an interface implemented by crates/resolve-js-code-binds-name.

## 229. deep · crates/resolve-rust-bindings · weight 204

4 library links. crates/resolve-rust-bindings → crates/resolve-rust-blocks → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-rust-bindings depend on an interface implemented by crates/resolve-rust-blocks.

## 230. deep · crates/resolve-swift-calls · weight 204

6 library links. crates/resolve-swift-calls → crates/resolve-swift-types → crates/resolve-swift-paths → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-swift-calls depend on an interface implemented by crates/resolve-swift-types.

## 231. deep · crates/resolve-vbnet-receiver · weight 204

6 library links. crates/resolve-vbnet-receiver → crates/resolve-vbnet-lookup → crates/resolve-vbnet-source → crates/resolve-vbnet-kinds → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-vbnet-receiver depend on an interface implemented by crates/resolve-vbnet-lookup.

## 232. deep · crates/watcher-scope · weight 204

6 library links. crates/watcher-scope → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/watcher-scope depend on an interface implemented by crates/source-files.

## 233. misplaced · crates/resolve-rust-bindings · weight 200

Public item crates/resolve-rust-bindings/src/rust_bounds_of.rs::rust_bounds_of called by `crates/resolve-rust-calls/src/rust_specialized.rs::rust_specialized` at `crates/resolve-rust-calls/src/rust_specialized.rs:48:40`, `crates/resolve-rust-calls/src/rust_trait_implemented.rs::rust_trait_implemented` at `crates/resolve-rust-calls/src/rust_trait_implemented.rs:40:31`, `crates/resolve-rust-types/src/rust_generic_bounds.rs::rust_generic_bounds` at `crates/resolve-rust-types/src/rust_generic_bounds.rs:16:15`, `crates/resolve-rust-types/src/rust_generic_bounds.rs::rust_generic_bounds` at `crates/resolve-rust-types/src/rust_generic_bounds.rs:26:4`, `crates/resolve-rust-values/src/rust_self_param_bounds.rs::rust_self_param_bounds` at `crates/resolve-rust-values/src/rust_self_param_bounds.rs:35:30`.

Move crates/resolve-rust-bindings/src/rust_bounds_of.rs::rust_bounds_of to crates/resolve-rust-blocks.

## 234. deep · crates/cli-nav-support · weight 198

9 library links. crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-support depend on an interface implemented by crates/tool-support-answers.

## 235. deep · crates/tool-node-details · weight 198

18 library links. crates/tool-node-details → crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-node-details depend on an interface implemented by crates/tool-node-file.

## 236. deep · crates/resolve-jsx-scopes · weight 195

5 library links. crates/resolve-jsx-scopes → crates/resolve-jsx-syntax → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-jsx-scopes depend on an interface implemented by crates/resolve-jsx-syntax.

## 237. deep · crates/server-host-builder · weight 192

24 library links. crates/server-host-builder → crates/builder-process-client → crates/builder-layers → crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/server-host-builder depend on an interface implemented by crates/builder-process-client.

## 238. deep · crates/tool-support-project · weight 192

16 library links. crates/tool-support-project → crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-support-project depend on an interface implemented by crates/repo-state-freshness.

## 239. hub · crates/store-kit · weight 192

Direct dependents include crates/builder-jobs, crates/builder-layers, crates/builder-seed, crates/cli-registry, crates/index-build, crates/index-engine, crates/index-overlay, crates/index-project, crates/index-types, crates/store, crates/store-bm25, crates/store-connection, crates/store-counts, crates/store-explore, crates/store-handle, crates/store-jobs, crates/store-location, crates/store-merge, crates/store-overlay, crates/store-overrides, crates/store-parking, crates/store-query, crates/store-reads, crates/store-resolve, crates/store-revisions, crates/store-shadow, crates/store-synthesis, crates/store-vocab, crates/store-wal, crates/store-writes. Side effects at `crates/store-kit/src/wsl/detect_wsl.rs:16` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/store-kit as its implementation in the program.

## 240. deep · crates/extract-astro · weight 190

5 library links. crates/extract-astro → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-astro depend on an interface implemented by crates/extract-base.

## 241. deep · crates/extract-liquid · weight 190

5 library links. crates/extract-liquid → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-liquid depend on an interface implemented by crates/extract-base.

## 242. deep · crates/extract-mybatis · weight 190

5 library links. crates/extract-mybatis → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-mybatis depend on an interface implemented by crates/extract-base.

## 243. deep · crates/extract-preparse-ccpp · weight 190

5 library links. crates/extract-preparse-ccpp → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-preparse-ccpp depend on an interface implemented by crates/extract-base.

## 244. deep · crates/extract-preparse-csharp · weight 190

5 library links. crates/extract-preparse-csharp → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-preparse-csharp depend on an interface implemented by crates/extract-base.

## 245. deep · crates/extract-preparse-kotlin · weight 190

5 library links. crates/extract-preparse-kotlin → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-preparse-kotlin depend on an interface implemented by crates/extract-base.

## 246. deep · crates/extract-razor · weight 190

5 library links. crates/extract-razor → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-razor depend on an interface implemented by crates/extract-base.

## 247. deep · crates/extract-svelte · weight 190

5 library links. crates/extract-svelte → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-svelte depend on an interface implemented by crates/extract-base.

## 248. deep · crates/extract-vue · weight 190

5 library links. crates/extract-vue → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-vue depend on an interface implemented by crates/extract-base.

## 249. deep · crates/resolve-cpp-templates · weight 190

5 library links. crates/resolve-cpp-templates → crates/resolve-cpp-syntax → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-templates depend on an interface implemented by crates/resolve-cpp-syntax.

## 250. deep · crates/resolve-go-types · weight 190

5 library links. crates/resolve-go-types → crates/resolve-method-on-type → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-types depend on an interface implemented by crates/resolve-method-on-type.

## 251. deep · crates/watcher-runtime · weight 189

9 library links. crates/watcher-runtime → crates/watcher-worker → crates/watcher-events → crates/watcher-scope → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/watcher-runtime depend on an interface implemented by crates/watcher-worker.

## 252. deep · crates/cli-support-requests · weight 185

5 library links. crates/cli-support-requests → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-support-requests depend on an interface implemented by crates/tool-support-folder.

## 253. deep · crates/extract-rust-refs · weight 185

5 library links. crates/extract-rust-refs → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-rust-refs depend on an interface implemented by crates/extract-base.

## 254. deep · crates/resolve-dart-blocks · weight 185

5 library links. crates/resolve-dart-blocks → crates/resolve-dart-lexer → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-blocks depend on an interface implemented by crates/resolve-dart-lexer.

## 255. deep · crates/resolve-dart-packages · weight 185

5 library links. crates/resolve-dart-packages → crates/resolve-name-memo → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-packages depend on an interface implemented by crates/resolve-name-memo.

## 256. deep · crates/resolve-test-request · weight 185

5 library links. crates/resolve-test-request → crates/resolve-framework-object-literal → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-test-request depend on an interface implemented by crates/resolve-framework-object-literal.

## 257. deep · crates/cli-nav-answers · weight 182

13 library links. crates/cli-nav-answers → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-answers depend on an interface implemented by crates/tool-nav-json.

## 258. deep · crates/resolve-dart-chain-text · weight 180

5 library links. crates/resolve-dart-chain-text → crates/resolve-dart-lexer → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-chain-text depend on an interface implemented by crates/resolve-dart-lexer.

## 259. deep · crates/resolve-pascal-units · weight 180

5 library links. crates/resolve-pascal-units → crates/resolve-pascal-routines → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-pascal-units depend on an interface implemented by crates/resolve-pascal-routines.

## 260. deep · crates/watch-sync-driver · weight 180

10 library links. crates/watch-sync-driver → crates/watcher-runtime → crates/watcher-worker → crates/watcher-events → crates/watcher-scope → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/watch-sync-driver depend on an interface implemented by crates/watcher-runtime.

## 261. duplicate · crates/resolve-base-exports · weight 180

Identical library bodies after normalization (59 tokens). `crates/resolve-base-exports/src/local_export_aliases.rs::is_ident` at `crates/resolve-base-exports/src/local_export_aliases.rs:32:0`, `crates/resolve-framework-href/src/read_href_via_local.rs::is_identifier` at `crates/resolve-framework-href/src/read_href_via_local.rs:59:0`, `crates/resolve-gates/src/is_unresolved_js_member_call.rs::is_ident` at `crates/resolve-gates/src/is_unresolved_js_member_call.rs:8:0`.

Keep one copy in the lowest unit that covers every caller.

## 262. deep · crates/watcher-worker · weight 176

8 library links. crates/watcher-worker → crates/watcher-events → crates/watcher-scope → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/watcher-worker depend on an interface implemented by crates/watcher-events.

## 263. deep · crates/cli-host-engine · weight 175

25 library links. crates/cli-host-engine → crates/server-host-builder → crates/builder-process-client → crates/builder-layers → crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/cli-host-engine depend on an interface implemented by crates/server-host-builder.

## 264. deep · crates/resolve-swift-types · weight 175

5 library links. crates/resolve-swift-types → crates/resolve-swift-paths → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-swift-types depend on an interface implemented by crates/resolve-swift-paths.

## 265. deep · crates/resolve-vbnet-binding · weight 175

5 library links. crates/resolve-vbnet-binding → crates/resolve-vbnet-source → crates/resolve-vbnet-kinds → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-vbnet-binding depend on an interface implemented by crates/resolve-vbnet-source.

## 266. deep · crates/resolve-vbnet-lookup · weight 175

5 library links. crates/resolve-vbnet-lookup → crates/resolve-vbnet-source → crates/resolve-vbnet-kinds → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-vbnet-lookup depend on an interface implemented by crates/resolve-vbnet-source.

## 267. deep · crates/index-search · weight 174

6 library links. crates/index-search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/index-search depend on an interface implemented by crates/search-writer.

## 268. deep · crates/resolve-enclosing-scope · weight 170

5 library links. crates/resolve-enclosing-scope → crates/resolve-written-receiver → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-enclosing-scope depend on an interface implemented by crates/resolve-written-receiver.

## 269. deep · crates/resolve-java-scope · weight 170

5 library links. crates/resolve-java-scope → crates/resolve-name-memo → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-java-scope depend on an interface implemented by crates/resolve-name-memo.

## 270. deep · crates/resolve-scala-scope · weight 170

5 library links. crates/resolve-scala-scope → crates/resolve-name-memo → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-scala-scope depend on an interface implemented by crates/resolve-name-memo.

## 271. deep · crates/resolve-framework-astro · weight 168

4 library links. crates/resolve-framework-astro → crates/resolve-framework-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-astro depend on an interface implemented by crates/resolve-framework-syntax.

## 272. deep · crates/resolve-framework-cics · weight 168

4 library links. crates/resolve-framework-cics → crates/resolve-framework-api → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-cics depend on an interface implemented by crates/resolve-framework-api.

## 273. deep · crates/resolve-framework-express · weight 168

4 library links. crates/resolve-framework-express → crates/resolve-framework-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-express depend on an interface implemented by crates/resolve-framework-syntax.

## 274. deep · crates/resolve-framework-go · weight 168

4 library links. crates/resolve-framework-go → crates/resolve-framework-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-go depend on an interface implemented by crates/resolve-framework-syntax.

## 275. deep · crates/resolve-framework-svelte · weight 168

4 library links. crates/resolve-framework-svelte → crates/resolve-framework-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-svelte depend on an interface implemented by crates/resolve-framework-syntax.

## 276. deep · crates/resolve-framework-swift-objc · weight 168

4 library links. crates/resolve-framework-swift-objc → crates/resolve-framework-api → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-swift-objc depend on an interface implemented by crates/resolve-framework-api.

## 277. deep · crates/resolve-framework-terraform · weight 168

4 library links. crates/resolve-framework-terraform → crates/resolve-framework-api → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-framework-terraform depend on an interface implemented by crates/resolve-framework-api.

## 278. hub · crates/store-location · weight 167

Direct dependents include crates/builder-commands, crates/builder-ensure, crates/builder-folder, crates/builder-jobs, crates/builder-layers, crates/builder-maintenance, crates/builder-registry, crates/builder-seed, crates/cli-host-engine, crates/cli-index-actions, crates/cli-index-locks, crates/cli-index-small, crates/cli-index-status, crates/cli-registry, crates/index-project, crates/index-search, crates/search-reader, crates/search-writer, crates/server-core-projects, crates/server-host-housekeeping, crates/server-host-pinned, crates/store. Side effects at `crates/store-location/src/ensure_gitignore.rs:17` (std::fs::read), `crates/store-location/src/ensure_gitignore.rs:27` (std::fs::write), `crates/store-location/src/find_indexed_subproject_roots_in.rs:77` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/store-location as its implementation in the program.

## 279. deep · crates/resolve-method-guesses · weight 165

5 library links. crates/resolve-method-guesses → crates/resolve-class-calls → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-method-guesses depend on an interface implemented by crates/resolve-class-calls.

## 280. deep · crates/resolve-ruby-scope · weight 165

5 library links. crates/resolve-ruby-scope → crates/resolve-receiver → crates/resolve-language-api → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-ruby-scope depend on an interface implemented by crates/resolve-receiver.

## 281. deep · crates/resolve-receiver · weight 164

4 library links. crates/resolve-receiver → crates/resolve-language-api → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-receiver depend on an interface implemented by crates/resolve-language-api.

## 282. deep · crates/watcher-events · weight 161

7 library links. crates/watcher-events → crates/watcher-scope → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/watcher-events depend on an interface implemented by crates/watcher-scope.

## 283. deep · crates/resolve-cpp-syntax · weight 160

4 library links. crates/resolve-cpp-syntax → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-cpp-syntax depend on an interface implemented by crates/resolve-syntax.

## 284. deep · crates/resolve-jsx-syntax · weight 160

4 library links. crates/resolve-jsx-syntax → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-jsx-syntax depend on an interface implemented by crates/resolve-syntax.

## 285. deep · crates/resolve-resolver-pool · weight 160

5 library links. crates/resolve-resolver-pool → crates/resolve-merge-chunks → crates/resolve-store-results → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-resolver-pool depend on an interface implemented by crates/resolve-merge-chunks.

## 286. deep · crates/tool-explore-budget · weight 160

10 library links. crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-budget depend on an interface implemented by crates/tool-explore-rank.

## 287. deep · crates/tool-explore-source · weight 160

8 library links. crates/tool-explore-source → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-source depend on an interface implemented by crates/tool-support-text.

## 288. misplaced · crates/resolve-jsx-candidates · weight 160

Public item crates/resolve-jsx-candidates/src/has_markup.rs::has_markup called by `crates/resolve-jsx-scopes/src/span_tags_new.rs::SpanTags::new` at `crates/resolve-jsx-scopes/src/span_tags_new.rs:17:11`, `crates/resolve-jsx-tags/src/jsx_child_edges.rs::jsx_child_edges` at `crates/resolve-jsx-tags/src/jsx_child_edges.rs:37:23`, `crates/resolve-synthesis/src/has_synthesis_pattern.rs::has_synthesis_pattern` at `crates/resolve-synthesis/src/has_synthesis_pattern.rs:41:11`, `crates/resolve-synthesis/src/synthesis_inputs.rs::synthesis_inputs` at `crates/resolve-synthesis/src/synthesis_inputs.rs:47:39`.

Move crates/resolve-jsx-candidates/src/has_markup.rs::has_markup to crates/shared.

## 289. misplaced · crates/store-shadow · weight 160

Public item crates/store-shadow/src/reference_ids.rs::every_reference_kind called by `crates/store-merge/src/layered_distinct_node_names.rs::hidden_references` at `crates/store-merge/src/layered_distinct_node_names.rs:92:21`, `crates/store-overrides/src/parked_base_references.rs::parked_base_references` at `crates/store-overrides/src/parked_base_references.rs:36:16`.

Move crates/store-shadow/src/reference_ids.rs::every_reference_kind to crates/store-handle.

## 290. deep · crates/resolve-dart-lexer · weight 156

4 library links. crates/resolve-dart-lexer → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-dart-lexer depend on an interface implemented by crates/resolve-syntax.

## 291. deep · crates/tool-suspects-rank · weight 156

12 library links. crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-suspects-rank depend on an interface implemented by crates/tool-support.

## 292. misplaced · crates/store-merge · weight 156

Public item crates/store-merge/src/pending_in_place.rs::pending_in_place called by `crates/store-overlay/src/pending.rs::LayeredStore::layered_pending_references_in_files_after` at `crates/store-overlay/src/pending.rs:101:49`, `crates/store-overlay/src/references.rs::LayeredStore::pending_references_after` at `crates/store-overlay/src/references.rs:47:23`.

Move crates/store-merge/src/pending_in_place.rs::pending_in_place to crates/store-overlay.

## 293. misplaced · crates/store-overrides · weight 156

Public item crates/store-overrides/src/hide_base_edge.rs::overlay_references called by `crates/store-overlay/src/resolve_writes.rs::LayeredStore::layered_park_references` at `crates/store-overlay/src/resolve_writes.rs:40:39`, `crates/store-overlay/src/resolve_writes.rs::LayeredStore::layered_persist_resolve_batch` at `crates/store-overlay/src/resolve_writes.rs:69:52`.

Move crates/store-overrides/src/hide_base_edge.rs::overlay_references to crates/store-overlay.

## 294. duplicate · crates/extract-base · weight 154

Identical library bodies after normalization (25 tokens). `crates/extract-base/src/javascript/javascript_metadata.rs::JavaScriptExtractor::signature` at `crates/extract-base/src/javascript/javascript_metadata.rs:11:4`, `crates/extract-base/src/lua/lua_metadata.rs::LuaExtractor::signature` at `crates/extract-base/src/lua/lua_metadata.rs:10:4`, `crates/extract-cfml/src/cfscript/cfscript_metadata.rs::CfscriptExtractor::signature` at `crates/extract-cfml/src/cfscript/cfscript_metadata.rs:11:4`.

Keep one copy in the lowest unit that covers every caller.

## 295. deep · crates/tool-explore-notes · weight 153

9 library links. crates/tool-explore-notes → crates/tool-explore-source → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-notes depend on an interface implemented by crates/tool-explore-source.

## 296. deep · crates/tool-explore-rank · weight 153

9 library links. crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-rank depend on an interface implemented by crates/tool-explore-flow.

## 297. deep · crates/resolve-go-syntax · weight 152

4 library links. crates/resolve-go-syntax → crates/resolve-go-scope → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-syntax depend on an interface implemented by crates/resolve-go-scope.

## 298. deep · crates/tool-explore-flow · weight 152

8 library links. crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-flow depend on an interface implemented by crates/tool-explore-guards.

## 299. duplicate · crates/extract-base · weight 152

Identical library bodies after normalization (48 tokens). `crates/extract-base/src/preprocess/c/statement_macro.rs::quote_end` at `crates/extract-base/src/preprocess/c/statement_macro.rs:64:0`, `crates/resolve-call-syntax/src/split_top_level.rs::literal_end` at `crates/resolve-call-syntax/src/split_top_level.rs:5:0`.

Keep one copy in the lowest unit that covers every caller.

## 300. misplaced · crates/resolve-jsx-scopes · weight 152

Public item crates/resolve-jsx-scopes/src/declared_inside.rs::declared_inside called by `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs::FileTags::scoped_child` at `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs:33:30`, `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs::FileTags::scoped_child` at `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs:36:19`, `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs::FileTags::scoped_child` at `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs:44:19`, `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs::FileTags::scoped_child` at `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs:47:19`.

Move crates/resolve-jsx-scopes/src/declared_inside.rs::declared_inside to crates/resolve-jsx-tags.

## 301. deep · crates/index-extract · weight 150

5 library links. crates/index-extract → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/index-extract depend on an interface implemented by crates/extract-base.

## 302. deep · crates/resolve-go-method-contains · weight 148

4 library links. crates/resolve-go-method-contains → crates/resolve-synthesis-graph → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-go-method-contains depend on an interface implemented by crates/resolve-synthesis-graph.

## 303. deep · crates/resolve-mybatis · weight 148

4 library links. crates/resolve-mybatis → crates/resolve-synthesis-graph → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-mybatis depend on an interface implemented by crates/resolve-synthesis-graph.

## 304. deep · crates/resolve-pascal-form · weight 148

4 library links. crates/resolve-pascal-form → crates/resolve-synthesis-graph → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-pascal-form depend on an interface implemented by crates/resolve-synthesis-graph.

## 305. deep · crates/resolve-pascal-routines · weight 148

4 library links. crates/resolve-pascal-routines → crates/resolve-syntax → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-pascal-routines depend on an interface implemented by crates/resolve-syntax.

## 306. deep · crates/resolve-rust-call-shape · weight 148

4 library links. crates/resolve-rust-call-shape → crates/resolve-rust-members → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-rust-call-shape depend on an interface implemented by crates/resolve-rust-members.

## 307. deep · crates/resolve-vbnet-source · weight 148

4 library links. crates/resolve-vbnet-source → crates/resolve-vbnet-kinds → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-vbnet-source depend on an interface implemented by crates/resolve-vbnet-kinds.

## 308. hub · crates/search-sidecar · weight 145

Direct dependents include crates/builder-seed, crates/index-project, crates/search, crates/search-reader, crates/search-writer. Side effects at `crates/search-sidecar/src/base_path.rs:36` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/search-sidecar as its implementation in the program.

## 309. deep · crates/index-types · weight 144

4 library links. crates/index-types → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/index-types depend on an interface implemented by crates/store-kit.

## 310. deep · crates/resolve-swift-paths · weight 144

4 library links. crates/resolve-swift-paths → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-swift-paths depend on an interface implemented by crates/resolve-rank.

## 311. deep · crates/tool-suspects-report · weight 143

13 library links. crates/tool-suspects-report → crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-suspects-report depend on an interface implemented by crates/tool-suspects-rank.

## 312. deep · crates/tool-suspects-store · weight 143

13 library links. crates/tool-suspects-store → crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-suspects-store depend on an interface implemented by crates/tool-suspects-rank.

## 313. misplaced · crates/tool-explore-parts · weight 143

Public item crates/tool-explore-parts/src/bare_section_text.rs::bare_section_text called by `crates/tool-explore-clusters/src/assemble_cluster_parts.rs::assemble_cluster_parts` at `crates/tool-explore-clusters/src/assemble_cluster_parts.rs:37:15`, `crates/tool-explore-clusters/src/build_cluster_section.rs::build_cluster_section` at `crates/tool-explore-clusters/src/build_cluster_section.rs:28:48`, `crates/tool-explore-clusters/src/build_cluster_section.rs::build_cluster_section` at `crates/tool-explore-clusters/src/build_cluster_section.rs:53:33`, `crates/tool-explore-clusters/src/build_cluster_section.rs::build_cluster_section` at `crates/tool-explore-clusters/src/build_cluster_section.rs:59:34`, `crates/tool-explore-clusters/src/build_cluster_section.rs::build_cluster_section` at `crates/tool-explore-clusters/src/build_cluster_section.rs:75:49`, `crates/tool-explore-clusters/src/build_cluster_section.rs::build_cluster_section` at `crates/tool-explore-clusters/src/build_cluster_section.rs:126:19`, `crates/tool-explore-clusters/src/render_cluster.rs::render_cluster` at `crates/tool-explore-clusters/src/render_cluster.rs:26:35`, `crates/tool-explore-clusters/src/render_cluster.rs::render_cluster` at `crates/tool-explore-clusters/src/render_cluster.rs:33:18`, `crates/tool-explore-clusters/src/select_source_clusters.rs::select_source_clusters` at `crates/tool-explore-clusters/src/select_source_clusters.rs:31:23`, `crates/tool-explore-clusters/src/select_source_clusters.rs::select_source_clusters` at `crates/tool-explore-clusters/src/select_source_clusters.rs:86:30`, `crates/tool-explore-clusters/src/shrink_cluster.rs::shrink_cluster` at `crates/tool-explore-clusters/src/shrink_cluster.rs:63:46`, `crates/tool-explore-clusters/src/shrink_cluster.rs::shrink_cluster` at `crates/tool-explore-clusters/src/shrink_cluster.rs:82:41`, `crates/tool-explore-render/src/build_whole_source.rs::build_whole_source` at `crates/tool-explore-render/src/build_whole_source.rs:33:15`.

Move crates/tool-explore-parts/src/bare_section_text.rs::bare_section_text to crates/tool-explore-budget.

## 314. deep · crates/server-core-projects · weight 140

5 library links. crates/server-core-projects → crates/store-location → crates/store-schema → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-core-projects depend on an interface implemented by crates/store-location.

## 315. deep · crates/tool-explore-guards · weight 140

7 library links. crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-guards depend on an interface implemented by crates/search.

## 316. deep · crates/tool-suspects-handler · weight 140

14 library links. crates/tool-suspects-handler → crates/tool-suspects-store → crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-suspects-handler depend on an interface implemented by crates/tool-suspects-store.

## 317. deep · crates/server-host-housekeeping · weight 138

23 library links. crates/server-host-housekeeping → crates/server-host-pinned → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-housekeeping depend on an interface implemented by crates/server-host-pinned.

## 318. deep · crates/resolve-class-calls · weight 136

4 library links. crates/resolve-class-calls → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-class-calls depend on an interface implemented by crates/resolve-rank.

## 319. deep · crates/cli-host-registry · weight 135

27 library links. crates/cli-host-registry → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-registry depend on an interface implemented by crates/builder-process.

## 320. deep · crates/cli-index-holder · weight 133

19 library links. crates/cli-index-holder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-holder depend on an interface implemented by crates/host-lock.

## 321. deep · crates/cli-nav-context · weight 133

19 library links. crates/cli-nav-context → crates/tool-node-details → crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-context depend on an interface implemented by crates/tool-node-details.

## 322. deep · crates/tool-node-handler · weight 133

19 library links. crates/tool-node-handler → crates/tool-node-details → crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-node-handler depend on an interface implemented by crates/tool-node-details.

## 323. deep · crates/resolve-matching · weight 132

4 library links. crates/resolve-matching → crates/resolve-rank → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-matching depend on an interface implemented by crates/resolve-rank.

## 324. deep · crates/resolve-merge-chunks · weight 132

4 library links. crates/resolve-merge-chunks → crates/resolve-store-results → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-merge-chunks depend on an interface implemented by crates/resolve-store-results.

## 325. deep · crates/tool-explore-parts · weight 132

11 library links. crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-parts depend on an interface implemented by crates/tool-explore-budget.

## 326. deep · crates/tool-grep-render · weight 132

11 library links. crates/tool-grep-render → crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-grep-render depend on an interface implemented by crates/tool-grep-index.

## 327. misplaced · crates/resolve-framework-syntax · weight 132

Public item crates/resolve-framework-syntax/src/extract_tail_ident.rs::extract_tail_ident called by `crates/resolve-framework-express/src/handler_refs.rs::handler_refs` at `crates/resolve-framework-express/src/handler_refs.rs:34:15`, `crates/resolve-framework-express/src/handler_refs.rs::handler_refs` at `crates/resolve-framework-express/src/handler_refs.rs:35:24`, `crates/resolve-framework-go/src/go_routes.rs::go_routes` at `crates/resolve-framework-go/src/go_routes.rs:50:28`.

Move crates/resolve-framework-syntax/src/extract_tail_ident.rs::extract_tail_ident to crates/resolve-base-model.

## 328. misplaced · crates/resolve-gates · weight 132

Public item crates/resolve-gates/src/higher_confidence.rs::higher_confidence called by `crates/resolve-driver/src/frameworks_for.rs::ReferenceResolver::framework_candidates` at `crates/resolve-driver/src/frameworks_for.rs:43:19`, `crates/resolve-driver/src/resolve_framework_or_ordinary.rs::ReferenceResolver::resolve_framework_or_ordinary` at `crates/resolve-driver/src/resolve_framework_or_ordinary.rs:60:19`, `crates/resolve-driver/src/resolve_framework_or_ordinary.rs::ReferenceResolver::resolve_framework_or_ordinary` at `crates/resolve-driver/src/resolve_framework_or_ordinary.rs:62:8`, `crates/resolve-driver/src/resolve_framework_or_ordinary.rs::ReferenceResolver::resolve_framework_or_ordinary` at `crates/resolve-driver/src/resolve_framework_or_ordinary.rs:63:12`.

Move crates/resolve-gates/src/higher_confidence.rs::higher_confidence to crates/resolve-driver.

## 329. deep · crates/tool-grep-index · weight 130

10 library links. crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-grep-index depend on an interface implemented by crates/tool-support-grep.

## 330. deep · crates/cli-index-report · weight 128

16 library links. crates/cli-index-report → crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-report depend on an interface implemented by crates/repo-state-freshness.

## 331. deep · crates/cli-nav-listing · weight 126

18 library links. crates/cli-nav-listing → crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-listing depend on an interface implemented by crates/tool-node-file.

## 332. deep · crates/server-host-daemon · weight 120

24 library links. crates/server-host-daemon → crates/server-host-housekeeping → crates/server-host-pinned → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-host-daemon depend on an interface implemented by crates/server-host-housekeeping.

## 333. deep · crates/tool-explore-adaptive · weight 120

12 library links. crates/tool-explore-adaptive → crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-adaptive depend on an interface implemented by crates/tool-explore-parts.

## 334. deep · crates/tool-explore-clusters · weight 120

12 library links. crates/tool-explore-clusters → crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-clusters depend on an interface implemented by crates/tool-explore-parts.

## 335. deep · crates/tool-explore-gather · weight 120

6 library links. crates/tool-explore-gather → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-explore-gather depend on an interface implemented by crates/tool-support-lookup.

## 336. misplaced · crates/resolve-react-bindings · weight 120

Public item crates/resolve-react-bindings/src/script_language.rs::script_language called by `crates/resolve-react-components/src/exported_component_in.rs::exported_component_in` at `crates/resolve-react-components/src/exported_component_in.rs:36:19`, `crates/resolve-react-components/src/exported_local.rs::exported_local` at `crates/resolve-react-components/src/exported_local.rs:65:44`, `crates/resolve-react-components/src/lazy_module_file.rs::lazy_module_file` at `crates/resolve-react-components/src/lazy_module_file.rs:18:19`.

Move crates/resolve-react-bindings/src/script_language.rs::script_language to crates/resolve-react-components.

## 337. deep · crates/cli-index-status · weight 119

17 library links. crates/cli-index-status → crates/cli-index-report → crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-status depend on an interface implemented by crates/cli-index-report.

## 338. deep · crates/tool-explore-render · weight 117

13 library links. crates/tool-explore-render → crates/tool-explore-clusters → crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-render depend on an interface implemented by crates/tool-explore-clusters.

## 339. deep · crates/tool-nav-impact · weight 117

13 library links. crates/tool-nav-impact → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-nav-impact depend on an interface implemented by crates/tool-nav-json.

## 340. misplaced · crates/resolve-jsx-tokens · weight 117

Public item crates/resolve-jsx-tokens/src/find_from.rs::find_from called by `crates/resolve-jsx-code/src/jsx_lexer_code_slash.rs::JsxLexer::code_slash` at `crates/resolve-jsx-code/src/jsx_lexer_code_slash.rs:20:28`, `crates/resolve-jsx-code/src/jsx_lexer_tag.rs::JsxLexer::tag_slash` at `crates/resolve-jsx-code/src/jsx_lexer_tag.rs:53:31`, `crates/resolve-jsx-code/src/jsx_lexer_tag.rs::JsxLexer::attribute` at `crates/resolve-jsx-code/src/jsx_lexer_tag.rs:75:30`.

Move crates/resolve-jsx-tokens/src/find_from.rs::find_from to crates/resolve-jsx-code.

## 341. duplicate · crates/resolve-base-jvm · weight 114

Identical library bodies after normalization (30 tokens). `crates/resolve-base-jvm/src/pick_closest_jvm_candidate.rs::dirs` at `crates/resolve-base-jvm/src/pick_closest_jvm_candidate.rs:36:0`, `crates/resolve-rank/src/dir_segments.rs::dir_segments` at `crates/resolve-rank/src/dir_segments.rs:4:0`.

Keep one copy in the lowest unit that covers every caller.

## 342. misplaced · crates/resolve-jsx-candidates · weight 114

Public item crates/resolve-jsx-candidates/src/is_jsx_family.rs::is_jsx_family called by `crates/resolve-jsx-tags/src/file_tags_new.rs::FileTags::new` at `crates/resolve-jsx-tags/src/file_tags_new.rs:25:24`, `crates/resolve-jsx-tags/src/line_owners_new.rs::LineOwners::new` at `crates/resolve-jsx-tags/src/line_owners_new.rs:25:50`, `crates/resolve-jsx-tags/src/line_owners_new.rs::LineOwners::new` at `crates/resolve-jsx-tags/src/line_owners_new.rs:45:85`.

Move crates/resolve-jsx-candidates/src/is_jsx_family.rs::is_jsx_family to crates/resolve-jsx-tags.

## 343. deep · crates/cli-host-project · weight 112

28 library links. crates/cli-host-project → crates/cli-host-registry → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-project depend on an interface implemented by crates/cli-host-registry.

## 344. deep · crates/cli-nav-cycles · weight 112

14 library links. crates/cli-nav-cycles → crates/cli-nav-answers → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-cycles depend on an interface implemented by crates/cli-nav-answers.

## 345. deep · crates/cli-nav-hierarchy · weight 112

14 library links. crates/cli-nav-hierarchy → crates/cli-nav-answers → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-hierarchy depend on an interface implemented by crates/cli-nav-answers.

## 346. deep · crates/index-changes · weight 112

4 library links. crates/index-changes → crates/repo-state-candidates → crates/source-api → crates/source-data → crates/shared-model.

Have crates/index-changes depend on an interface implemented by crates/repo-state-candidates.

## 347. deep · crates/server-core-allowlist · weight 112

4 library links. crates/server-core-allowlist → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/server-core-allowlist depend on an interface implemented by crates/tool-protocol.

## 348. deep · crates/tool-explore-controller · weight 112

14 library links. crates/tool-explore-controller → crates/tool-explore-render → crates/tool-explore-clusters → crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-controller depend on an interface implemented by crates/tool-explore-render.

## 349. deep · crates/tool-orphans-rules · weight 112

7 library links. crates/tool-orphans-rules → crates/tool-orphans-graph → crates/tool-orphans-parse → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/tool-orphans-rules depend on an interface implemented by crates/tool-orphans-graph.

## 350. deep · crates/tool-status-facts · weight 112

16 library links. crates/tool-status-facts → crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-status-facts depend on an interface implemented by crates/repo-state-freshness.

## 351. deep · crates/cli-host-wiring · weight 110

22 library links. crates/cli-host-wiring → crates/server-host-transport → crates/server-host-session → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-wiring depend on an interface implemented by crates/server-host-transport.

## 352. deep · crates/cli-nav-options · weight 110

10 library links. crates/cli-nav-options → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-options depend on an interface implemented by crates/cli-nav-support.

## 353. deep · crates/tool-explore-summary · weight 110

11 library links. crates/tool-explore-summary → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-summary depend on an interface implemented by crates/tool-explore-budget.

## 354. hub · crates/source-files-limits · weight 109

Direct dependents include crates/extract-base, crates/extract-cfml, crates/index-frameworks, crates/source-files, crates/tool-orphans-parse. Side effects at `crates/source-files-limits/src/open_source.rs:14` (std::fs::OpenOptions::new), `crates/source-files-limits/src/open_source.rs:20` (std::fs::File::open).

Move the traits to an interface unit. Wire crates/source-files-limits as its implementation in the program.

## 355. deep · crates/extract · weight 108

9 library links. crates/extract → crates/extract-language → crates/extract-markup → crates/extract-walkers → crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract depend on an interface implemented by crates/extract-language.

## 356. deep · crates/tool-explore-delivery · weight 108

12 library links. crates/tool-explore-delivery → crates/tool-explore-summary → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-delivery depend on an interface implemented by crates/tool-explore-summary.

## 357. deep · crates/tool-nav-files · weight 108

12 library links. crates/tool-nav-files → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-nav-files depend on an interface implemented by crates/tool-support.

## 358. misplaced · crates/resolve-vbnet-source · weight 108

Public item crates/resolve-vbnet-source/src/vb_project_types_named.rs::vb_project_types_named called by `crates/resolve-vbnet-lookup/src/vb_base_type_names_around.rs::vb_base_type_names_around` at `crates/resolve-vbnet-lookup/src/vb_base_type_names_around.rs:31:28`, `crates/resolve-vbnet-lookup/src/vb_types_in_namespace.rs::vb_types_in_namespace` at `crates/resolve-vbnet-lookup/src/vb_types_in_namespace.rs:23:31`, `crates/resolve-vbnet-lookup/src/vb_types_named_at.rs::vb_types_named_at` at `crates/resolve-vbnet-lookup/src/vb_types_named_at.rs:30:25`.

Move crates/resolve-vbnet-source/src/vb_project_types_named.rs::vb_project_types_named to crates/resolve-vbnet-lookup.

## 359. duplicate · crates/extract-base · weight 107

Identical library bodies after normalization (63 tokens). `crates/extract-base/src/members/extract_ts_tuple_contract_names.rs::valid_name` at `crates/extract-base/src/members/extract_ts_tuple_contract_names.rs:68:0`, `crates/resolve-import-scope/src/is_js_out_of_repo_ref.rs::is_plain_js_name` at `crates/resolve-import-scope/src/is_js_out_of_repo_ref.rs:40:0`.

Keep one copy in the lowest unit that covers every caller.

## 360. duplicate · crates/resolve-base-cargo · weight 107

Identical test/library bodies after normalization (32 tokens). `crates/resolve-base-cargo/tests/cases/read_cargo_crate_map.rs::manifests` at `crates/resolve-base-cargo/tests/cases/read_cargo_crate_map.rs:4:0` (test), `crates/resolve-context-memory/src/lib.rs::disk_context` at `crates/resolve-context-memory/src/lib.rs:18:0`.

Keep one copy in the lowest unit that covers every caller.

## 361. deep · crates/extract-check · weight 105

7 library links. crates/extract-check → crates/extract-walkers → crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/extract-check depend on an interface implemented by crates/extract-walkers.

## 362. deep · crates/tool-explore-registry · weight 105

15 library links. crates/tool-explore-registry → crates/tool-explore-controller → crates/tool-explore-render → crates/tool-explore-clusters → crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-registry depend on an interface implemented by crates/tool-explore-controller.

## 363. deep · crates/cli-registry · weight 104

26 library links. crates/cli-registry → crates/cli-host-engine → crates/server-host-builder → crates/builder-process-client → crates/builder-layers → crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/cli-registry depend on an interface implemented by crates/cli-host-engine.

## 364. deep · crates/tool-orphans-graph · weight 102

6 library links. crates/tool-orphans-graph → crates/tool-orphans-parse → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/tool-orphans-graph depend on an interface implemented by crates/tool-orphans-parse.

## 365. deep · crates/tool-orphans-inline-check · weight 102

17 library links. crates/tool-orphans-inline-check → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-inline-check depend on an interface implemented by crates/graph.

## 366. deep · crates/tool-status-report · weight 102

17 library links. crates/tool-status-report → crates/tool-status-facts → crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-status-report depend on an interface implemented by crates/tool-status-facts.

## 367. misplaced · crates/resolve-rust-members · weight 102

Public item crates/resolve-rust-members/src/is_rust_associated_item.rs::is_rust_associated_item called by `crates/resolve-rust-scope/src/is_rust_name_in_scope.rs::is_rust_name_in_scope` at `crates/resolve-rust-scope/src/is_rust_name_in_scope.rs:97:7`, `crates/resolve-rust-scope/src/rust_pathed_in_scope.rs::rust_pathed_in_scope` at `crates/resolve-rust-scope/src/rust_pathed_in_scope.rs:81:7`.

Move crates/resolve-rust-members/src/is_rust_associated_item.rs::is_rust_associated_item to crates/resolve-rust-scope.

## 368. deep · crates/cli-index-locks · weight 100

20 library links. crates/cli-index-locks → crates/cli-index-holder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-locks depend on an interface implemented by crates/cli-index-holder.

## 369. deep · crates/cli-index-unlock · weight 100

20 library links. crates/cli-index-unlock → crates/cli-index-holder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-unlock depend on an interface implemented by crates/cli-index-holder.

## 370. duplicate · crates/resolve-base-packages · weight 99

Identical test/library bodies after normalization (42 tokens). `crates/resolve-base-packages/src/read_package_entries.rs::unique` at `crates/resolve-base-packages/src/read_package_entries.rs:14:0`, `crates/tessera-parity/tests/parity/done/vcs/judge_git_calls.rs::distinct` at `crates/tessera-parity/tests/parity/done/vcs/judge_git_calls.rs:100:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 371. deep · crates/cli-nav-render · weight 98

14 library links. crates/cli-nav-render → crates/cli-nav-answers → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-render depend on an interface implemented by crates/cli-nav-answers.

## 372. duplicate · crates/extract-objc · weight 98

Identical library bodies after normalization (49 tokens). `crates/extract-objc/src/names/objc_return_type.rs::is_identifier` at `crates/extract-objc/src/names/objc_return_type.rs:59:0`, `crates/resolve-driver/src/gate_rust_scope.rs::is_bare` at `crates/resolve-driver/src/gate_rust_scope.rs:13:0`, `crates/resolve-rust-lookup/src/rust_path_target.rs::is_ident` at `crates/resolve-rust-lookup/src/rust_path_target.rs:20:0`.

Keep one copy in the lowest unit that covers every caller.

## 373. hub · crates/graph-go · weight 97

Direct dependents include crates/cli-nav-hierarchy, crates/cli-nav-traversal, crates/graph, crates/tool-support-lookup. Side effects at `crates/graph-go/src/go_package_reader_package_of.rs:23` (std::fs::File::open).

Move the traits to an interface unit. Wire crates/graph-go as its implementation in the program.

## 374. deep · crates/cli-host-patterns · weight 96

12 library links. crates/cli-host-patterns → crates/tool-grep-render → crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-patterns depend on an interface implemented by crates/tool-grep-render.

## 375. deep · crates/cli-support-server · weight 96

6 library links. crates/cli-support-server → crates/server-core-projects → crates/store-location → crates/store-schema → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-support-server depend on an interface implemented by crates/server-core-projects.

## 376. deep · crates/tool-explore-retrieval · weight 96

4 library links. crates/tool-explore-retrieval → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-explore-retrieval depend on an interface implemented by crates/tool-protocol.

## 377. deep · crates/tool-orphans-find · weight 96

8 library links. crates/tool-orphans-find → crates/tool-support-diff → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-find depend on an interface implemented by crates/tool-support-diff.

## 378. deep · crates/cli-nav-server · weight 95

19 library links. crates/cli-nav-server → crates/cli-nav-listing → crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-server depend on an interface implemented by crates/cli-nav-listing.

## 379. deep · crates/cli-host-install · weight 92

23 library links. crates/cli-host-install → crates/cli-host-wiring → crates/server-host-transport → crates/server-host-session → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-install depend on an interface implemented by crates/cli-host-wiring.

## 380. deep · crates/cli-host-grep · weight 91

13 library links. crates/cli-host-grep → crates/cli-host-patterns → crates/tool-grep-render → crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-grep depend on an interface implemented by crates/cli-host-patterns.

## 381. deep · crates/tool-nav-calls · weight 91

13 library links. crates/tool-nav-calls → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-nav-calls depend on an interface implemented by crates/tool-nav-json.

## 382. deep · crates/cli-nav-graph · weight 90

15 library links. crates/cli-nav-graph → crates/cli-nav-render → crates/cli-nav-answers → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-graph depend on an interface implemented by crates/cli-nav-render.

## 383. deep · crates/tool-explore-boundaries · weight 90

9 library links. crates/tool-explore-boundaries → crates/tool-explore-source → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-boundaries depend on an interface implemented by crates/tool-explore-source.

## 384. deep · crates/tool-explore-narrative · weight 90

10 library links. crates/tool-explore-narrative → crates/tool-explore-boundaries → crates/tool-explore-source → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-narrative depend on an interface implemented by crates/tool-explore-boundaries.

## 385. deep · crates/tool-orphans-parse · weight 90

5 library links. crates/tool-orphans-parse → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/tool-orphans-parse depend on an interface implemented by crates/extract-base.

## 386. deep · crates/tool-orphans-run · weight 90

9 library links. crates/tool-orphans-run → crates/tool-orphans-freshness → crates/tool-support-diff → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-run depend on an interface implemented by crates/tool-orphans-freshness.

## 387. deep · crates/tool-status · weight 90

18 library links. crates/tool-status → crates/tool-status-report → crates/tool-status-facts → crates/repo-state-freshness → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-status depend on an interface implemented by crates/tool-status-report.

## 388. duplicate · crates/resolve-dart-members-lineage · weight 90

Identical library bodies after normalization (35 tokens). `crates/resolve-dart-members-lineage/src/dart_lineage_get.rs::DartLineage::get` at `crates/resolve-dart-members-lineage/src/dart_lineage_get.rs:8:4`, `crates/resolve-framework-route-table/src/insertion_map_get.rs::InsertionMap::get` at `crates/resolve-framework-route-table/src/insertion_map_get.rs:7:4`.

Keep one copy in the lowest unit that covers every caller.

## 389. deep · crates/tool-orphans-freshness · weight 88

8 library links. crates/tool-orphans-freshness → crates/tool-support-diff → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-freshness depend on an interface implemented by crates/tool-support-diff.

## 390. deep · crates/cli-routes · weight 87

29 library links. crates/cli-routes → crates/cli-host-project → crates/cli-host-registry → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-routes depend on an interface implemented by crates/cli-host-project.

## 391. misplaced · crates/store-bm25 · weight 86

Public item crates/store-bm25/src/build.rs::delete_node_search_counts called by `crates/store-writes/src/node_rows.rs::insert_nodes` at `crates/store-writes/src/node_rows.rs:55:20`.

Move crates/store-bm25/src/build.rs::delete_node_search_counts to crates/store-writes.

## 392. duplicate · crates/store-reads · weight 85

Identical library bodies after normalization (79 tokens). `crates/store-reads/src/edges.rs::text` at `crates/store-reads/src/edges.rs:89:0`, `crates/store-reads/src/files.rs::text` at `crates/store-reads/src/files.rs:60:0`.

Keep one copy in the lowest unit that covers every caller.

## 393. deep · crates/cli-host-forms · weight 84

6 library links. crates/cli-host-forms → crates/cli-support-requests → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-host-forms depend on an interface implemented by crates/cli-support-requests.

## 394. deep · crates/cli-index-small · weight 84

21 library links. crates/cli-index-small → crates/cli-index-unlock → crates/cli-index-holder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-small depend on an interface implemented by crates/cli-index-unlock.

## 395. deep · crates/cli-nav-query · weight 84

14 library links. crates/cli-nav-query → crates/cli-nav-answers → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-query depend on an interface implemented by crates/cli-nav-answers.

## 396. deep · crates/resolve-language-fake · weight 84

4 library links. crates/resolve-language-fake → crates/resolve-language-api → crates/resolve-base-model → crates/graph-data → crates/shared-model.

Have crates/resolve-language-fake depend on an interface implemented by crates/resolve-language-api.

## 397. deep · crates/tool-blast-render · weight 84

12 library links. crates/tool-blast-render → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-blast-render depend on an interface implemented by crates/tool-support.

## 398. deep · crates/tool-explore-snapshot · weight 84

4 library links. crates/tool-explore-snapshot → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-explore-snapshot depend on an interface implemented by crates/tool-protocol.

## 399. deep · crates/tool-grep-query · weight 84

12 library links. crates/tool-grep-query → crates/tool-grep-render → crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-grep-query depend on an interface implemented by crates/tool-grep-render.

## 400. deep · crates/tool-nav-search · weight 84

12 library links. crates/tool-nav-search → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-nav-search depend on an interface implemented by crates/tool-support.

## 401. misplaced · crates/store-reads · weight 83

Public item crates/store-reads/src/imports.rs::id_and_edge called by `crates/store-resolve/src/resolution_edges_through.rs::resolution_edges_through` at `crates/store-resolve/src/resolution_edges_through.rs:60:23`.

Move crates/store-reads/src/imports.rs::id_and_edge to crates/store-resolve.

## 402. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/catalog.rs::nodes_by_name_prefix called by `crates/store-handle/src/nodes.rs::Store::nodes_by_name_prefix` at `crates/store-handle/src/nodes.rs:97:8`.

Move crates/store-reads/src/catalog.rs::nodes_by_name_prefix to crates/store-handle.

## 403. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/catalog.rs::nodes_by_qualified_name called by `crates/store-handle/src/nodes.rs::Store::nodes_by_qualified_name` at `crates/store-handle/src/nodes.rs:64:8`.

Move crates/store-reads/src/catalog.rs::nodes_by_qualified_name to crates/store-handle.

## 404. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/edges.rs::edges_of_kind called by `crates/store-handle/src/edges.rs::Store::edges_of_kind` at `crates/store-handle/src/edges.rs:70:8`.

Move crates/store-reads/src/edges.rs::edges_of_kind to crates/store-handle.

## 405. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/edges.rs::edges_out called by `crates/store-handle/src/edges.rs::Store::edges_out` at `crates/store-handle/src/edges.rs:44:8`.

Move crates/store-reads/src/edges.rs::edges_out to crates/store-handle.

## 406. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/edges.rs::edges_out_of called by `crates/store-handle/src/edges.rs::Store::edges_out_of` at `crates/store-handle/src/edges.rs:59:8`.

Move crates/store-reads/src/edges.rs::edges_out_of to crates/store-handle.

## 407. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/edges.rs::file_by_path called by `crates/store-handle/src/files.rs::Store::file_by_path` at `crates/store-handle/src/files.rs:20:8`.

Move crates/store-reads/src/edges.rs::file_by_path to crates/store-handle.

## 408. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/files.rs::all_files called by `crates/store-handle/src/files.rs::Store::all_files` at `crates/store-handle/src/files.rs:41:8`.

Move crates/store-reads/src/files.rs::all_files to crates/store-handle.

## 409. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/files.rs::cobol_files_by_stem called by `crates/store-handle/src/files.rs::Store::cobol_files_by_stem` at `crates/store-handle/src/files.rs:54:8`.

Move crates/store-reads/src/files.rs::cobol_files_by_stem to crates/store-handle.

## 410. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/files.rs::edges_in called by `crates/store-handle/src/edges.rs::Store::edges_in` at `crates/store-handle/src/edges.rs:19:8`.

Move crates/store-reads/src/files.rs::edges_in to crates/store-handle.

## 411. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/files.rs::edges_into called by `crates/store-handle/src/edges.rs::Store::edges_into` at `crates/store-handle/src/edges.rs:33:8`.

Move crates/store-reads/src/files.rs::edges_into to crates/store-handle.

## 412. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/lookups.rs::node_by_id called by `crates/store-handle/src/nodes.rs::Store::node_by_id` at `crates/store-handle/src/nodes.rs:19:8`.

Move crates/store-reads/src/lookups.rs::node_by_id to crates/store-handle.

## 413. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/lookups.rs::nodes_by_file called by `crates/store-handle/src/nodes.rs::Store::nodes_by_file` at `crates/store-handle/src/nodes.rs:85:8`.

Move crates/store-reads/src/lookups.rs::nodes_by_file to crates/store-handle.

## 414. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/lookups.rs::nodes_by_kind called by `crates/store-handle/src/nodes.rs::Store::nodes_by_kind` at `crates/store-handle/src/nodes.rs:75:8`.

Move crates/store-reads/src/lookups.rs::nodes_by_kind to crates/store-handle.

## 415. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/lookups.rs::nodes_by_lower_name called by `crates/store-handle/src/nodes.rs::Store::nodes_by_lower_name` at `crates/store-handle/src/nodes.rs:53:8`.

Move crates/store-reads/src/lookups.rs::nodes_by_lower_name to crates/store-handle.

## 416. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/lookups.rs::nodes_by_name called by `crates/store-handle/src/nodes.rs::Store::nodes_by_name` at `crates/store-handle/src/nodes.rs:41:8`.

Move crates/store-reads/src/lookups.rs::nodes_by_name to crates/store-handle.

## 417. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/metadata_helpers.rs::last_indexed_at called by `crates/store-handle/src/files.rs::Store::last_indexed_at` at `crates/store-handle/src/files.rs:64:8`.

Move crates/store-reads/src/metadata_helpers.rs::last_indexed_at to crates/store-handle.

## 418. misplaced · crates/store-reads · weight 82

Public item crates/store-reads/src/metadata_helpers.rs::max_edge_id called by `crates/store-handle/src/edges.rs::Store::max_edge_id` at `crates/store-handle/src/edges.rs:87:8`.

Move crates/store-reads/src/metadata_helpers.rs::max_edge_id to crates/store-handle.

## 419. misplaced · crates/store-resolve · weight 82

Public item crates/store-resolve/src/edge_source_nodes.rs::failed_references_from_nodes called by `crates/store-handle/src/references.rs::Store::failed_references_from_nodes` at `crates/store-handle/src/references.rs:124:8`.

Move crates/store-resolve/src/edge_source_nodes.rs::failed_references_from_nodes to crates/store-handle.

## 420. misplaced · crates/store-resolve · weight 82

Public item crates/store-resolve/src/failed_references_named.rs::pending_references_after called by `crates/store-handle/src/references.rs::Store::pending_references_after` at `crates/store-handle/src/references.rs:54:8`.

Move crates/store-resolve/src/failed_references_named.rs::pending_references_after to crates/store-handle.

## 421. misplaced · crates/store-resolve · weight 82

Public item crates/store-resolve/src/references_from.rs::references_from called by `crates/store-handle/src/references.rs::Store::references_from` at `crates/store-handle/src/references.rs:24:8`.

Move crates/store-resolve/src/references_from.rs::references_from to crates/store-handle.

## 422. misplaced · crates/store-resolve · weight 82

Public item crates/store-resolve/src/references_from.rs::references_from_nodes called by `crates/store-handle/src/references.rs::Store::references_from_nodes` at `crates/store-handle/src/references.rs:36:8`.

Move crates/store-resolve/src/references_from.rs::references_from_nodes to crates/store-handle.

## 423. misplaced · crates/store-resolve · weight 82

Public item crates/store-resolve/src/resolution_edges_by_source_language.rs::resolution_edges_by_source_language called by `crates/store-handle/src/resolve.rs::Store::resolution_edges_by_source_language` at `crates/store-handle/src/resolve.rs:22:8`.

Move crates/store-resolve/src/resolution_edges_by_source_language.rs::resolution_edges_by_source_language to crates/store-handle.

## 424. misplaced · crates/store-vocab · weight 82

Public item crates/store-vocab/src/any_name_has_segment.rs::clear_name_segment_vocab called by `crates/store-handle/src/vocabulary.rs::Store::clear_name_segment_vocab` at `crates/store-handle/src/vocabulary.rs:50:8`.

Move crates/store-vocab/src/any_name_has_segment.rs::clear_name_segment_vocab to crates/store-handle.

## 425. misplaced · crates/store-writes · weight 82

Public item crates/store-writes/src/node_rows.rs::park_references called by `crates/store-handle/src/parking.rs::Store::park_references` at `crates/store-handle/src/parking.rs:22:8`.

Move crates/store-writes/src/node_rows.rs::park_references to crates/store-handle.

## 426. deep · crates/cli-host-prompts · weight 81

9 library links. crates/cli-host-prompts → crates/cli-host-text → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-prompts depend on an interface implemented by crates/cli-host-text.

## 427. deep · crates/cli-host-server · weight 81

27 library links. crates/cli-host-server → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-server depend on an interface implemented by crates/builder-process.

## 428. duplicate · crates/store-handle · weight 81

Identical library bodies after normalization (39 tokens). `crates/store-handle/src/nodes.rs::Store::top_level_signatures_mentioning` at `crates/store-handle/src/nodes.rs:132:4`, `crates/store-overlay/src/synthesis.rs::LayeredStore::top_level_signatures_mentioning` at `crates/store-overlay/src/synthesis.rs:119:4`.

Keep one copy in the lowest unit that covers every caller.

## 429. deep · crates/cli-host-injection · weight 80

10 library links. crates/cli-host-injection → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-injection depend on an interface implemented by crates/cli-nav-support.

## 430. deep · crates/cli-host-text · weight 80

8 library links. crates/cli-host-text → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-text depend on an interface implemented by crates/tool-support-text.

## 431. deep · crates/cli-nav-reach · weight 80

10 library links. crates/cli-nav-reach → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-reach depend on an interface implemented by crates/cli-nav-support.

## 432. deep · crates/cli-nav-traversal · weight 80

10 library links. crates/cli-nav-traversal → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-traversal depend on an interface implemented by crates/cli-nav-support.

## 433. misplaced · crates/resolve-rank · weight 80

Public item crates/resolve-rank/src/ends_at_scope_boundary.rs::ends_at_scope_boundary called by `crates/resolve-qualified/src/match_by_qualified_name.rs::match_by_qualified_name` at `crates/resolve-qualified/src/match_by_qualified_name.rs:104:20`, `crates/resolve-qualified/src/match_class_method.rs::match_class_method` at `crates/resolve-qualified/src/match_class_method.rs:50:20`.

Move crates/resolve-rank/src/ends_at_scope_boundary.rs::ends_at_scope_boundary to crates/resolve-qualified.

## 434. deep · crates/tool-blast-handler · weight 78

13 library links. crates/tool-blast-handler → crates/tool-blast-render → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-blast-handler depend on an interface implemented by crates/tool-blast-render.

## 435. deep · crates/tool-grep-handler · weight 78

13 library links. crates/tool-grep-handler → crates/tool-grep-query → crates/tool-grep-render → crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-grep-handler depend on an interface implemented by crates/tool-grep-query.

## 436. misplaced · crates/store-merge · weight 78

Public item crates/store-merge/src/merged_dominant_file.rs::merged_node_row_ids called by `crates/store-overlay/src/edges.rs::LayeredStore::node_row_ids` at `crates/store-overlay/src/edges.rs:137:11`.

Move crates/store-merge/src/merged_dominant_file.rs::merged_node_row_ids to crates/store-overlay.

## 437. misplaced · crates/store-merge · weight 78

Public item crates/store-merge/src/merged_prefix_matches.rs::merged_prefix_matches called by `crates/store-overlay/src/nodes.rs::LayeredStore::nodes_by_name_prefix` at `crates/store-overlay/src/nodes.rs:75:11`.

Move crates/store-merge/src/merged_prefix_matches.rs::merged_prefix_matches to crates/store-overlay.

## 438. deep · crates/cli-host-hook · weight 77

11 library links. crates/cli-host-hook → crates/cli-host-injection → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-hook depend on an interface implemented by crates/cli-host-injection.

## 439. deep · crates/cli-nav-affected · weight 77

11 library links. crates/cli-nav-affected → crates/cli-nav-reach → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-affected depend on an interface implemented by crates/cli-nav-reach.

## 440. deep · crates/tool-explore-dynamic · weight 77

7 library links. crates/tool-explore-dynamic → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore-dynamic depend on an interface implemented by crates/search.

## 441. duplicate · crates/extract-base · weight 77

Identical library bodies after normalization (51 tokens). `crates/extract-base/src/references/binding_names.rs::c_identifier` at `crates/extract-base/src/references/binding_names.rs:62:0`, `crates/extract-base/src/variables/extract_c_variables.rs::declarator_name` at `crates/extract-base/src/variables/extract_c_variables.rs:64:0`.

Keep one copy in the lowest unit that covers every caller.

## 442. duplicate · crates/extract-base · weight 77

Identical library bodies after normalization (56 tokens). `crates/extract-base/src/symbols/extract_inheritance.rs::link_from` at `crates/extract-base/src/symbols/extract_inheritance.rs:77:0`, `crates/extract-terraform/src/push_ref.rs::push_ref` at `crates/extract-terraform/src/push_ref.rs:9:0`.

Keep one copy in the lowest unit that covers every caller.

## 443. duplicate · crates/extract-base · weight 77

Identical library bodies after normalization (28 tokens). `crates/extract-base/src/syntax/named_children.rs::named_child_of_kind` at `crates/extract-base/src/syntax/named_children.rs:11:0`, `crates/extract-preparse-kotlin/src/extract_kotlin_return_type.rs::first_named` at `crates/extract-preparse-kotlin/src/extract_kotlin_return_type.rs:41:0`.

Keep one copy in the lowest unit that covers every caller.

## 444. around · crates/extract-preparse-ccpp · weight 76

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-preparse-ccpp/src/c_language.rs:45:28`, `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-preparse-ccpp/src/cpp_language.rs:56:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 445. deep · crates/watch-sync-hooks · weight 76

4 library links. crates/watch-sync-hooks → crates/watch-sync-schedule → crates/watch-sync-errors → crates/graph-data → crates/shared-model.

Have crates/watch-sync-hooks depend on an interface implemented by crates/watch-sync-schedule.

## 446. deep · crates/cli-host-validation · weight 75

15 library links. crates/cli-host-validation → crates/tool-suspects-handler → crates/tool-suspects-store → crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-validation depend on an interface implemented by crates/tool-suspects-handler.

## 447. deep · crates/server-core-tools · weight 72

4 library links. crates/server-core-tools → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/server-core-tools depend on an interface implemented by crates/tool-protocol.

## 448. deep · crates/tool-blast-radius · weight 72

9 library links. crates/tool-blast-radius → crates/tool-blast-seeds → crates/tool-support-diff → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-blast-radius depend on an interface implemented by crates/tool-blast-seeds.

## 449. deep · crates/tool-blast-seeds · weight 72

8 library links. crates/tool-blast-seeds → crates/tool-support-diff → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-blast-seeds depend on an interface implemented by crates/tool-support-diff.

## 450. deep · crates/cli-nav-checkpoint · weight 70

10 library links. crates/cli-nav-checkpoint → crates/cli-nav-support → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-nav-checkpoint depend on an interface implemented by crates/cli-nav-support.

## 451. deep · crates/resolve-paths · weight 70

7 library links. crates/resolve-paths → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/resolve-paths depend on an interface implemented by crates/resolve-rust-modules.

## 452. deep · crates/tool-blast · weight 70

14 library links. crates/tool-blast → crates/tool-blast-handler → crates/tool-blast-render → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-blast depend on an interface implemented by crates/tool-blast-handler.

## 453. deep · crates/tool-orphans-verdict · weight 70

10 library links. crates/tool-orphans-verdict → crates/extract → crates/extract-language → crates/extract-markup → crates/extract-walkers → crates/extract-vbnet → crates/extract-base → crates/source-files-limits → crates/source-model → crates/source-data → crates/shared-model.

Have crates/tool-orphans-verdict depend on an interface implemented by crates/extract.

## 454. hub · crates/source-files-ignore · weight 70

Direct dependents include crates/source-files, crates/source-files-git. Side effects at `crates/source-files-ignore/src/read_gitignore_patterns.rs:11` (std::fs::read).

Move the traits to an interface unit. Wire crates/source-files-ignore as its implementation in the program.

## 455. deep · crates/cli-index-actions · weight 69

23 library links. crates/cli-index-actions → crates/server-host-control → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-actions depend on an interface implemented by crates/server-host-control.

## 456. hub · crates/source-files-git · weight 69

Direct dependents include crates/cli-index-actions, crates/source-files. Side effects at `crates/source-files-git/src/find_nested_git_repos.rs:49` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/source-files-git as its implementation in the program.

## 457. deep · crates/builder-queue · weight 68

4 library links. crates/builder-queue → crates/watch-sync-schedule → crates/watch-sync-errors → crates/graph-data → crates/shared-model.

Have crates/builder-queue depend on an interface implemented by crates/watch-sync-schedule.

## 458. hub · crates/source-files · weight 68

Direct dependents include crates/cli-index-actions, crates/cli-index-offers, crates/cli-registry, crates/extract-check, crates/index-build, crates/index-engine, crates/index-overlay, crates/index-project, crates/repo-state-freshness, crates/tool-support-project, crates/watch-sync-driver, crates/watcher-scope. Side effects at `crates/source-files/src/add_include_ignored_patterns.rs:13` (std::fs::read), `crates/source-files/src/add_include_ignored_patterns.rs:14` (std::fs::write), `crates/source-files/src/collect_included_files.rs:61` (std::fs::read_dir), `crates/source-files/src/count_unheld_ignored.rs:63` (std::fs::read_dir), `crates/source-files/src/disk.rs:35` (std::fs::read), `crates/source-files/src/parse_config.rs:10` (std::fs::read), `crates/source-files/src/scan_directory_walk.rs:94` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/source-files as its implementation in the program.

## 459. deep · crates/explore-render-fixtures · weight 66

11 library links. crates/explore-render-fixtures → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/explore-render-fixtures depend on an interface implemented by crates/tool-explore-budget.

## 460. deep · crates/tool-orphans-handler · weight 66

11 library links. crates/tool-orphans-handler → crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-handler depend on an interface implemented by crates/tool-support-registry.

## 461. deep · crates/tool-parse-check-paths · weight 66

11 library links. crates/tool-parse-check-paths → crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-parse-check-paths depend on an interface implemented by crates/tool-support-registry.

## 462. deep · crates/tool-parse-check-syntax · weight 66

11 library links. crates/tool-parse-check-syntax → crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-parse-check-syntax depend on an interface implemented by crates/tool-support-registry.

## 463. deep · crates/cli-host-checks · weight 64

16 library links. crates/cli-host-checks → crates/cli-host-validation → crates/tool-suspects-handler → crates/tool-suspects-store → crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-checks depend on an interface implemented by crates/cli-host-validation.

## 464. deep · crates/cli-nav-snapshot · weight 64

8 library links. crates/cli-nav-snapshot → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-nav-snapshot depend on an interface implemented by crates/tool-support-state.

## 465. around · crates/index-overlay · weight 63

Direct uses `crates/store-handle/src/jobs.rs::Store::begin_index_job` at `crates/index-overlay/src/fold_in.rs:76:8`, `crates/store-handle/src/jobs.rs::Store::begin_index_job` at `crates/index-overlay/src/fold_start.rs:92:66`, `crates/store-handle/src/jobs.rs::Store::begin_index_job` at `crates/index-overlay/tests/layers.rs:15:4` (test). Public wrappers `crates/store-overlay/src/jobs.rs::LayeredStore::begin_index_job` at `crates/store-overlay/src/jobs.rs:18:8`.

Use crates/store-overlay's item crates/store-overlay/src/jobs.rs::LayeredStore::begin_index_job.

## 466. deep · crates/tool-orphans-references · weight 63

9 library links. crates/tool-orphans-references → crates/tool-support-xiu → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-orphans-references depend on an interface implemented by crates/tool-support-xiu.

## 467. deep · crates/cli-dispatch · weight 60

30 library links. crates/cli-dispatch → crates/cli-routes → crates/cli-host-project → crates/cli-host-registry → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-dispatch depend on an interface implemented by crates/cli-routes.

## 468. deep · crates/tool-parse-check · weight 60

12 library links. crates/tool-parse-check → crates/tool-parse-check-syntax → crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-parse-check depend on an interface implemented by crates/tool-parse-check-syntax.

## 469. deep · crates/watch-sync-store · weight 60

20 library links. crates/watch-sync-store → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/watch-sync-store depend on an interface implemented by crates/index-engine.

## 470. duplicate · crates/cli-host-forms · weight 60

Identical test/library bodies after normalization (26 tokens). `crates/cli-host-forms/src/commander_scan.rs::digits` at `crates/cli-host-forms/src/commander_scan.rs:75:0`, `crates/cli-nav-support/src/parse_nav_args.rs::digits` at `crates/cli-nav-support/src/parse_nav_args.rs:130:0`, `crates/tessera-parity/tests/parity/mcp_text_entries.rs::is_number` at `crates/tessera-parity/tests/parity/mcp_text_entries.rs:199:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 471. duplicate · crates/resolve-cpp-using · weight 57

Identical library bodies after normalization (34 tokens). `crates/resolve-cpp-using/src/seen_from.rs::is_source_file` at `crates/resolve-cpp-using/src/seen_from.rs:11:0`, `crates/resolve-visibility/src/is_c_source_file.rs::is_c_source_file` at `crates/resolve-visibility/src/is_c_source_file.rs:9:0`.

Keep one copy in the lowest unit that covers every caller.

## 472. deep · crates/tool-orphans-render · weight 56

8 library links. crates/tool-orphans-render → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-orphans-render depend on an interface implemented by crates/tool-support-state.

## 473. deep · crates/tool-changed · weight 55

11 library links. crates/tool-changed → crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-changed depend on an interface implemented by crates/tool-support-registry.

## 474. deep · crates/tool-symbol · weight 55

11 library links. crates/tool-symbol → crates/tool-support-registry → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-symbol depend on an interface implemented by crates/tool-support-registry.

## 475. deep · crates/tool-orphans-orphaned-by · weight 54

9 library links. crates/tool-orphans-orphaned-by → crates/tool-support-xiu → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-orphans-orphaned-by depend on an interface implemented by crates/tool-support-xiu.

## 476. deep · crates/tool-orphans-reachable · weight 54

9 library links. crates/tool-orphans-reachable → crates/tool-support-xiu → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/tool-orphans-reachable depend on an interface implemented by crates/tool-support-xiu.

## 477. misplaced · crates/resolve-rust-tokens · weight 52

Public item crates/resolve-rust-tokens/src/expression_end.rs::expression_end called by `crates/resolve-rust-bindings/src/bind_closures.rs::body_end` at `crates/resolve-rust-bindings/src/bind_closures.rs:52:4`.

Move crates/resolve-rust-tokens/src/expression_end.rs::expression_end to crates/resolve-rust-bindings.

## 478. misplaced · crates/resolve-rust-tokens · weight 52

Public item crates/resolve-rust-tokens/src/pair_brackets.rs::pair_brackets called by `crates/resolve-rust-bindings/src/read_rust_scopes.rs::read_rust_scopes` at `crates/resolve-rust-bindings/src/read_rust_scopes.rs:20:16`.

Move crates/resolve-rust-tokens/src/pair_brackets.rs::pair_brackets to crates/resolve-rust-bindings.

## 479. misplaced · crates/resolve-rust-members · weight 51

Public item crates/resolve-rust-members/src/is_rust_assoc_binding.rs::is_rust_assoc_binding called by `crates/resolve-rust-scope/src/is_rust_name_in_scope.rs::is_rust_name_in_scope` at `crates/resolve-rust-scope/src/is_rust_name_in_scope.rs:74:42`.

Move crates/resolve-rust-members/src/is_rust_assoc_binding.rs::is_rust_assoc_binding to crates/resolve-rust-scope.

## 480. deep · crates/tool-orphans-io · weight 50

10 library links. crates/tool-orphans-io → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-io depend on an interface implemented by crates/tool-support-grep.

## 481. duplicate · crates/resolve-framework-navigation · weight 50

Identical library bodies after normalization (29 tokens). `crates/resolve-framework-navigation/src/vue_router_framework.rs::VueRouterFramework::clear_caches` at `crates/resolve-framework-navigation/src/vue_router_framework.rs:52:4`, `crates/resolve-framework-sveltekit-router/src/sveltekit_router_framework.rs::SveltekitRouterFramework::clear_caches` at `crates/resolve-framework-sveltekit-router/src/sveltekit_router_framework.rs:48:4`.

Keep one copy in the lowest unit that covers every caller.

## 482. deep · crates/cli-index-maintenance · weight 48

24 library links. crates/cli-index-maintenance → crates/cli-index-actions → crates/server-host-control → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-index-maintenance depend on an interface implemented by crates/cli-index-actions.

## 483. deep · crates/cli-nav-fresh · weight 48

6 library links. crates/cli-nav-fresh → crates/cli-nav-race → crates/tool-support-checkpoint → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-nav-fresh depend on an interface implemented by crates/cli-nav-race.

## 484. deep · crates/tool-explore · weight 48

16 library links. crates/tool-explore → crates/tool-explore-registry → crates/tool-explore-controller → crates/tool-explore-render → crates/tool-explore-clusters → crates/tool-explore-parts → crates/tool-explore-budget → crates/tool-explore-rank → crates/tool-explore-flow → crates/tool-explore-guards → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-explore depend on an interface implemented by crates/tool-explore-registry.

## 485. duplicate · crates/extract-discovery · weight 48

Identical test-setup bodies after normalization (44 tokens). `crates/extract-discovery/tests/discovery/discovery_support.rs::write` at `crates/extract-discovery/tests/discovery/discovery_support.rs:35:0` (test), `crates/extract-discovery/tests/discovery/scan_stats_support.rs::write_bytes` at `crates/extract-discovery/tests/discovery/scan_stats_support.rs:30:0` (test), `crates/source-files/tests/ignored_tally.rs::write` at `crates/source-files/tests/ignored_tally.rs:9:0` (test), `crates/source-files/tests/index_folder_skip.rs::write` at `crates/source-files/tests/index_folder_skip.rs:8:0` (test), `crates/source-files/tests/would_index.rs::write` at `crates/source-files/tests/would_index.rs:10:0` (test), `crates/tessera-cli-server-validation/tests/validation/support.rs::write` at `crates/tessera-cli-server-validation/tests/validation/support.rs:27:0` (test), `crates/tessera-sync/tests/sync/support.rs::write` at `crates/tessera-sync/tests/sync/support.rs:38:0` (test), `crates/tessera/tests/sync/support.rs::write` at `crates/tessera/tests/sync/support.rs:28:0` (test), `crates/watcher-runtime/tests/validation/support.rs::write` at `crates/watcher-runtime/tests/validation/support.rs:40:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 486. duplicate · crates/resolve-synthesis-graph · weight 48

Identical library bodies after normalization (41 tokens). `crates/resolve-synthesis-graph/src/staged_synthesis_graph.rs::same_identity` at `crates/resolve-synthesis-graph/src/staged_synthesis_graph.rs:72:0`, `crates/tool-nav-calls/src/callers/caller_rows_merge.rs::same_site` at `crates/tool-nav-calls/src/callers/caller_rows_merge.rs:29:0`.

Keep one copy in the lowest unit that covers every caller.

## 487. hub · crates/resolve-base-store · weight 48

Direct dependents include crates/cli-registry, crates/index-engine, crates/index-rebind, crates/index-resolution, crates/index-stamps, crates/resolve-store-driver, crates/resolve-store-parallel, crates/resolve-synthesis, crates/tool-orphans-reachable, crates/tool-parse-check-paths, crates/tool-suspects-handler. Side effects at `crates/resolve-base-store/src/disk_reads.rs:17` (std::fs::read_to_string), `crates/resolve-base-store/src/list_subdirectories.rs:12` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/resolve-base-store as its implementation in the program.

## 488. misplaced · crates/explore-render-fixtures · weight 48

Public item crates/explore-render-fixtures/src/lib.rs::gather called by `crates/tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs::name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven` at `crates/tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs:30:12` (test), `crates/tool-explore-clusters/tests/cases/delivery.rs::a_covered_body_becomes_a_reference_and_a_short_span_stays_verbatim` at `crates/tool-explore-clusters/tests/cases/delivery.rs:10:12` (test), `crates/tool-explore-delivery/tests/cases/explore_test_fixture.rs::gather` at `crates/tool-explore-delivery/tests/cases/explore_test_fixture.rs:34:10` (test), `crates/tool-explore-parts/tests/cases/body_focus_lines.rs::call_sites_into_other_named_symbols_are_body_focus_not_self_calls` at `crates/tool-explore-parts/tests/cases/body_focus_lines.rs:19:12` (test), `crates/tool-explore-render/tests/cases/render_explore_files.rs::no_allocated_files_does_not_hide_a_pending_graph_error` at `crates/tool-explore-render/tests/cases/render_explore_files.rs:13:12` (test), `crates/tool-explore-render/tests/cases/render_explore_files.rs::a_retained_section_carries_only_the_source_that_was_rendered` at `crates/tool-explore-render/tests/cases/render_explore_files.rs:30:12` (test), `crates/tool-explore-render/tests/cases/render_explore_files.rs::a_funded_file_that_cannot_be_read_fails_the_answer` at `crates/tool-explore-render/tests/cases/render_explore_files.rs:53:12` (test), `crates/tool-explore-summary/tests/cases/build_explore_empty_answer.rs::gather` at `crates/tool-explore-summary/tests/cases/build_explore_empty_answer.rs:10:10` (test).

Move crates/explore-render-fixtures/src/lib.rs::gather to crates/tool-explore-budget.

## 489. deep · crates/cli-botlink-transport · weight 46

23 library links. crates/cli-botlink-transport → crates/server-host-control → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-botlink-transport depend on an interface implemented by crates/server-host-control.

## 490. hub · crates/host-lock-writer · weight 46

Direct dependents include crates/host-lock, crates/host-lock-rebuild. Side effects at `crates/host-lock-writer/src/read_writer_lock_at_path.rs:19` (std::fs::read_to_string), `crates/host-lock-writer/src/release_writer_lock_at_path.rs:9` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/host-lock-writer as its implementation in the program.

## 491. deep · crates/cli-nav-race · weight 45

5 library links. crates/cli-nav-race → crates/tool-support-checkpoint → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-nav-race depend on an interface implemented by crates/tool-support-checkpoint.

## 492. hub · crates/resolve-csharp-scope · weight 45

Direct dependents include crates/resolve-csharp-receiver, crates/resolve-csharp-visibility, crates/resolve-framework-aspnet. Side effects at `crates/resolve-csharp-scope/src/csharp_project_files.rs:24` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/resolve-csharp-scope as its implementation in the program.

## 493. around · crates/extract-arkts · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-arkts/src/arkts/arkts_language.rs:57:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 494. around · crates/extract-cfml · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-cfml/src/cfscript/cfscript_language.rs:40:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 495. around · crates/extract-cobol · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-cobol/src/cobol_language.rs:18:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 496. around · crates/extract-erlang · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-erlang/src/erlang/erlang_language.rs:45:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 497. around · crates/extract-nix · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-nix/src/nix_language.rs:25:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 498. around · crates/extract-objc · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-objc/src/objc_language.rs:61:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 499. around · crates/extract-pascal · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-pascal/src/pascal_language.rs:51:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 500. around · crates/extract-solidity · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-solidity/src/solidity/solidity_language.rs:58:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 501. around · crates/extract-terraform · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-terraform/src/terraform_language.rs:25:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 502. around · crates/extract-vbnet · weight 42

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-vbnet/src/vbnet_language.rs:69:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 503. deep · crates/watch-sync · weight 42

21 library links. crates/watch-sync → crates/watch-sync-store → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/watch-sync depend on an interface implemented by crates/watch-sync-store.

## 504. duplicate · crates/resolve-framework-aspnet · weight 42

Identical library bodies after normalization (44 tokens). `crates/resolve-framework-aspnet/src/resolve_aspnet.rs::is_model_name` at `crates/resolve-framework-aspnet/src/resolve_aspnet.rs:20:0`, `crates/resolve-framework-spring/src/resolve_spring_convention.rs::is_entity_name` at `crates/resolve-framework-spring/src/resolve_spring_convention.rs:19:0`.

Keep one copy in the lowest unit that covers every caller.

## 505. deep · crates/cli-host-hook-index · weight 40

8 library links. crates/cli-host-hook-index → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/cli-host-hook-index depend on an interface implemented by crates/tool-support-text.

## 506. deep · crates/cli-host-render · weight 40

8 library links. crates/cli-host-render → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-host-render depend on an interface implemented by crates/tool-support-state.

## 507. deep · crates/tool-node · weight 40

20 library links. crates/tool-node → crates/tool-node-handler → crates/tool-node-details → crates/tool-node-file → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-node depend on an interface implemented by crates/tool-node-handler.

## 508. misplaced · crates/resolve-jsx-tokens · weight 39

Public item crates/resolve-jsx-tokens/src/blank_ranges.rs::blank_ranges called by `crates/resolve-jsx-code/src/jsx_lexer_read.rs::JsxLexer::read` at `crates/resolve-jsx-code/src/jsx_lexer_read.rs:38:13`.

Move crates/resolve-jsx-tokens/src/blank_ranges.rs::blank_ranges to crates/resolve-jsx-code.

## 509. around · crates/extract-preparse-csharp · weight 38

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-preparse-csharp/src/csharp_language.rs:64:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 510. around · crates/extract-preparse-kotlin · weight 38

Direct uses `crates/extract-base-context/src/language_hooks.rs::LanguageHooks` at `crates/extract-preparse-kotlin/src/kotlin_language.rs:61:28`. Public wrappers `crates/extract-base/src/lib.rs::LanguageHooks` at `crates/extract-base/src/lib.rs:43:54`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageHooks.

## 511. misplaced · crates/resolve-jsx-scopes · weight 38

Public item crates/resolve-jsx-scopes/src/functions_around.rs::functions_around called by `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs::FileTags::scoped_child` at `crates/resolve-jsx-tags/src/file_tags_scoped_child.rs:38:50`.

Move crates/resolve-jsx-scopes/src/functions_around.rs::functions_around to crates/resolve-jsx-tags.

## 512. around · crates/extract-recovery · weight 37

Direct uses `crates/extract-base-context/src/language_extractor.rs::LanguageExtractor` at `crates/extract-recovery/src/lib.rs:50:58`. Public wrappers `crates/extract-base/src/lib.rs::LanguageExtractor` at `crates/extract-base/src/lib.rs:43:35`.

Use crates/extract-base's item crates/extract-base/src/lib.rs::LanguageExtractor.

## 513. around · crates/resolve-const-alias · weight 37

Direct uses `crates/resolve-base-exports/src/is_stated_default_export.rs::is_stated_default_export` at `crates/resolve-const-alias/src/alias_target.rs:94:38`. Public wrappers `crates/resolve-base-resolver/src/lib.rs::is_stated_default_export` at `crates/resolve-base-resolver/src/lib.rs:42:8`.

Use crates/resolve-base-resolver's item crates/resolve-base-resolver/src/lib.rs::is_stated_default_export.

## 514. duplicate · crates/resolve-python-attributes · weight 37

Identical library bodies after normalization (69 tokens). `crates/resolve-python-attributes/src/match_python_attr_call.rs::innermost_class` at `crates/resolve-python-attributes/src/match_python_attr_call.rs:74:0`, `crates/resolve-python-builtins/src/match_python_member_function_ref.rs::enclosing_class` at `crates/resolve-python-builtins/src/match_python_member_function_ref.rs:43:0`.

Keep one copy in the lowest unit that covers every caller.

## 515. hub · crates/builder-folder · weight 37

Direct dependents include crates/builder, crates/builder-commands, crates/builder-ensure, crates/builder-holds, crates/builder-jobs, crates/builder-layers, crates/builder-maintenance, crates/builder-process-client, crates/builder-registry, crates/builder-seed, crates/server-host-session. Side effects at `crates/builder-folder/src/live_holder.rs:14` (std::process::Command::new), `crates/builder-folder/src/live_holder.rs:16` (std::process::Command::new), `crates/builder-folder/src/live_holder.rs:29` (std::fs::write).

Move the traits to an interface unit. Wire crates/builder-folder as its implementation in the program.

## 516. hub · crates/resolve-vbnet-source · weight 37

Direct dependents include crates/resolve-vbnet, crates/resolve-vbnet-binding, crates/resolve-vbnet-lookup, crates/resolve-vbnet-receiver. Side effects at `crates/resolve-vbnet-source/src/vb_project_of.rs:36` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/resolve-vbnet-source as its implementation in the program.

## 517. deep · crates/cli-host-replies · weight 36

6 library links. crates/cli-host-replies → crates/cli-support-requests → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-host-replies depend on an interface implemented by crates/cli-support-requests.

## 518. deep · crates/cli-host-xiu · weight 36

9 library links. crates/cli-host-xiu → crates/cli-host-render → crates/tool-support-state → crates/tool-support-completeness → crates/tool-support-lookup → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-host-xiu depend on an interface implemented by crates/cli-host-render.

## 519. duplicate · crates/index-frameworks · weight 36

Identical test/library bodies after normalization (36 tokens). `crates/index-frameworks/src/detection_context_framework_names.rs::DetectionContext::framework_names` at `crates/index-frameworks/src/detection_context_framework_names.rs:9:4`, `crates/tessera-cli-server-validation/tests/validation/resolve/frameworks_detection/detectors.rs::default_detected` at `crates/tessera-cli-server-validation/tests/validation/resolve/frameworks_detection/detectors.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 520. hub · crates/index-frameworks · weight 36

Direct dependents include crates/index, crates/index-build, crates/index-engine, crates/index-stamps, crates/index-status. Side effects at `crates/index-frameworks/src/detection_context_resolution_context.rs:55` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/index-frameworks as its implementation in the program.

## 521. hub · crates/index-git · weight 36

Direct dependents include crates/index, crates/index-build, crates/index-engine, crates/index-overlay, crates/index-project, crates/index-stamps, crates/index-status. Side effects at `crates/index-git/src/scope_digest.rs:41` (std::fs::read), `crates/index-git/src/scope_digest.rs:43` (std::fs::read), `crates/index-git/src/scope_digest.rs:74` (std::fs::read).

Move the traits to an interface unit. Wire crates/index-git as its implementation in the program.

## 522. duplicate · crates/resolve-pascal-calls · weight 35

Identical library bodies after normalization (59 tokens). `crates/resolve-pascal-calls/src/is_bare_call.rs::identifier_len` at `crates/resolve-pascal-calls/src/is_bare_call.rs:24:0`, `crates/resolve-pascal-types/src/declared_type_text.rs::identifier_len` at `crates/resolve-pascal-types/src/declared_type_text.rs:85:0`.

Keep one copy in the lowest unit that covers every caller.

## 523. duplicate · crates/resolve-vbnet-binding · weight 35

Identical library bodies after normalization (26 tokens). `crates/resolve-vbnet-binding/src/vb_takes_no_arguments.rs::unescaped` at `crates/resolve-vbnet-binding/src/vb_takes_no_arguments.rs:52:0`, `crates/resolve-vbnet-receiver/src/vb_unescaped.rs::vb_unescaped` at `crates/resolve-vbnet-receiver/src/vb_unescaped.rs:4:0`.

Keep one copy in the lowest unit that covers every caller.

## 524. duplicate · crates/resolve-gates · weight 34

Identical library bodies after normalization (42 tokens). `crates/resolve-gates/src/has_any_possible_match.rs::capitalized` at `crates/resolve-gates/src/has_any_possible_match.rs:9:0`, `crates/resolve-php/src/php_receiver_reaches.rs::capitalized` at `crates/resolve-php/src/php_receiver_reaches.rs:39:0`.

Keep one copy in the lowest unit that covers every caller.

## 525. hub · crates/watcher-scope · weight 34

Direct dependents include crates/builder-holds, crates/builder-jobs, crates/cli-registry, crates/index-overlay, crates/index-project, crates/watcher, crates/watcher-events. Side effects at `crates/watcher-scope/src/walk_watch_tree.rs:30` (std::fs::read_dir).

Move the traits to an interface unit. Wire crates/watcher-scope as its implementation in the program.

## 526. misplaced · crates/resolve-swift-calls · weight 34

Public item crates/resolve-swift-calls/src/is_swift_type_call.rs::is_swift_type_call called by `crates/resolve-swift-labels/src/language.rs::SwiftResolver::direct` at `crates/resolve-swift-labels/src/language.rs:29:12`.

Move crates/resolve-swift-calls/src/is_swift_type_call.rs::is_swift_type_call to crates/resolve-swift-labels.

## 527. duplicate · crates/resolve-gates · weight 33

Identical test/library bodies after normalization (26 tokens). `crates/resolve-gates/src/is_prerequisite.rs::is_prerequisite` at `crates/resolve-gates/src/is_prerequisite.rs:9:0`, `crates/tessera-resolve/tests/resolve/frameworks_support/project.rs::is_prerequisite` at `crates/tessera-resolve/tests/resolve/frameworks_support/project.rs:166:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 528. misplaced · crates/resolve-cfml · weight 33

Public item crates/resolve-cfml/src/match_lua_require.rs::match_lua_require called by `crates/resolve-driver/src/resolve_one_inner.rs::ReferenceResolver::resolve_one_inner` at `crates/resolve-driver/src/resolve_one_inner.rs:85:12`.

Move crates/resolve-cfml/src/match_lua_require.rs::match_lua_require to crates/resolve-driver.

## 529. misplaced · crates/resolve-gates · weight 33

Public item crates/resolve-gates/src/existence_name.rs::existence_name called by `crates/resolve-driver/src/resolve_one_inner.rs::ReferenceResolver::resolve_one_inner` at `crates/resolve-driver/src/resolve_one_inner.rs:137:19`.

Move crates/resolve-gates/src/existence_name.rs::existence_name to crates/resolve-driver.

## 530. misplaced · crates/resolve-gates · weight 33

Public item crates/resolve-gates/src/gate_dart_self_reference.rs::gate_dart_self_reference called by `crates/resolve-driver/src/gate_answer.rs::ReferenceResolver::gate_answer` at `crates/resolve-driver/src/gate_answer.rs:26:8`.

Move crates/resolve-gates/src/gate_dart_self_reference.rs::gate_dart_self_reference to crates/resolve-driver.

## 531. misplaced · crates/resolve-gates · weight 33

Public item crates/resolve-gates/src/gate_define_target.rs::gate_define_target called by `crates/resolve-driver/src/gate_answer.rs::ReferenceResolver::gate_answer` at `crates/resolve-driver/src/gate_answer.rs:21:20`.

Move crates/resolve-gates/src/gate_define_target.rs::gate_define_target to crates/resolve-driver.

## 532. misplaced · crates/resolve-gates · weight 33

Public item crates/resolve-gates/src/gate_framework_language.rs::gate_framework_language called by `crates/resolve-driver/src/frameworks_for.rs::ReferenceResolver::framework_candidates` at `crates/resolve-driver/src/frameworks_for.rs:28:16`.

Move crates/resolve-gates/src/gate_framework_language.rs::gate_framework_language to crates/resolve-driver.

## 533. misplaced · crates/resolve-gates · weight 33

Public item crates/resolve-gates/src/is_chain_call.rs::is_chain_call called by `crates/resolve-driver/src/resolve_framework_or_ordinary.rs::ReferenceResolver::resolve_framework_or_ordinary` at `crates/resolve-driver/src/resolve_framework_or_ordinary.rs:43:11`.

Move crates/resolve-gates/src/is_chain_call.rs::is_chain_call to crates/resolve-driver.

## 534. misplaced · crates/resolve-gates · weight 33

Public item crates/resolve-gates/src/is_go_stdlib_dropped_call.rs::is_go_stdlib_dropped_call called by `crates/resolve-driver/src/resolve_one_inner.rs::ReferenceResolver::resolve_one_inner` at `crates/resolve-driver/src/resolve_one_inner.rs:98:74`.

Move crates/resolve-gates/src/is_go_stdlib_dropped_call.rs::is_go_stdlib_dropped_call to crates/resolve-driver.

## 535. misplaced · crates/resolve-merge-chunks · weight 33

Public item crates/resolve-merge-chunks/src/merge_chunks.rs::merge_chunks called by `crates/resolve-resolver-pool/src/resolver_pool_finish_batch.rs::ResolverPool::finish_batch` at `crates/resolve-resolver-pool/src/resolver_pool_finish_batch.rs:45:26`.

Move crates/resolve-merge-chunks/src/merge_chunks.rs::merge_chunks to crates/resolve-resolver-pool.

## 536. deep · crates/tessera · weight 31

31 library links. crates/tessera → crates/cli-dispatch → crates/cli-routes → crates/cli-host-project → crates/cli-host-registry → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tessera depend on an interface implemented by crates/cli-dispatch.

## 537. deep · crates/tessera-cli-server-validation · weight 31

31 library links. crates/tessera-cli-server-validation → crates/cli-dispatch → crates/cli-routes → crates/cli-host-project → crates/cli-host-registry → crates/builder-process → crates/builder-process-host → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tessera-cli-server-validation depend on an interface implemented by crates/cli-dispatch.

## 538. hub · crates/builder-seed · weight 31

Direct dependents include crates/builder, crates/builder-commands, crates/builder-ensure, crates/builder-jobs, crates/builder-registry. Side effects at `crates/builder-seed/src/cleanup.rs:70` (std::fs::read_dir), `crates/builder-seed/src/cleanup.rs:91` (std::fs::read_dir), `crates/builder-seed/src/discard.rs:14` (std::fs::read_dir), `crates/builder-seed/src/install_seed.rs:50` (std::fs::OpenOptions::new), `crates/builder-seed/src/install_seed.rs:71` (std::fs::read_dir), `crates/builder-seed/src/nonce.rs:59` (std::fs::File::open), `crates/builder-seed/src/ownership.rs:22` (std::fs::read), `crates/builder-seed/src/seed.rs:56` (std::fs::OpenOptions::new), `crates/builder-seed/src/snapshot.rs:79` (std::process::Command::new), `crates/builder-seed/src/snapshot.rs:93` (std::fs::copy).

Move the traits to an interface unit. Wire crates/builder-seed as its implementation in the program.

## 539. deep · crates/watcher · weight 30

10 library links. crates/watcher → crates/watcher-runtime → crates/watcher-worker → crates/watcher-events → crates/watcher-scope → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/watcher depend on an interface implemented by crates/watcher-runtime.

## 540. hub · crates/builder-registry · weight 30

Direct dependents include crates/builder, crates/builder-commands, crates/builder-ensure, crates/builder-jobs, crates/builder-layers, crates/builder-maintenance, crates/builder-process-client, crates/cli-host-engine, crates/cli-host-registry, crates/server-host-control, crates/server-host-pinned. Side effects at `crates/builder-registry/src/layers.rs:24` (std::fs::read_to_string), `crates/builder-registry/src/pins.rs:17` (std::fs::read_to_string), `crates/builder-registry/src/pins.rs:34` (std::fs::read_to_string), `crates/builder-registry/src/records.rs:32` (std::fs::read_to_string), `crates/builder-registry/src/records.rs:53` (std::fs::read_dir), `crates/builder-registry/src/records.rs:60` (std::fs::read_to_string), `crates/builder-registry/src/register.rs:55` (std::fs::read_to_string), `crates/builder-registry/src/settle.rs:50` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/builder-registry as its implementation in the program.

## 541. hub · crates/index-pool · weight 30

Direct dependents include crates/index, crates/index-resolution. Side effects at `crates/index-pool/src/memory_budget_bytes.rs:13` (std::fs::read_to_string), `crates/index-pool/src/memory_budget_bytes.rs:14` (std::fs::read_to_string), `crates/index-pool/src/memory_budget_bytes.rs:22` (std::process::Command::new).

Move the traits to an interface unit. Wire crates/index-pool as its implementation in the program.

## 542. deep · crates/cli-host · weight 28

7 library links. crates/cli-host → crates/cli-host-forms → crates/cli-support-requests → crates/tool-support-folder → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/cli-host depend on an interface implemented by crates/cli-host-forms.

## 543. deep · crates/server-savings · weight 28

4 library links. crates/server-savings → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/server-savings depend on an interface implemented by crates/tool-protocol.

## 544. deep · crates/tool-nav · weight 28

14 library links. crates/tool-nav → crates/tool-nav-impact → crates/tool-nav-json → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-nav depend on an interface implemented by crates/tool-nav-impact.

## 545. hub · crates/watcher-policy · weight 28

Direct dependents include crates/builder-process-host, crates/cli-index-actions, crates/cli-index-offers, crates/watch-sync-hooks, crates/watcher, crates/watcher-events, crates/watcher-runtime. Side effects at `crates/watcher-policy/src/policy/detect_wsl.rs:12` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/watcher-policy as its implementation in the program.

## 546. hub · crates/index-build · weight 26

Direct dependents include crates/index, crates/index-project. Side effects at `crates/index-build/src/engine_test_support.rs:18` (std::fs::write).

Move the traits to an interface unit. Wire crates/index-build as its implementation in the program.

## 547. deep · crates/builder · weight 25

25 library links. crates/builder → crates/builder-service → crates/builder-jobs → crates/builder-maintenance → crates/builder-registry → crates/builder-seed → crates/builder-folder → crates/host-lock → crates/host-lock-rebuild → crates/host-lock-writer → crates/host-lock-index → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/builder depend on an interface implemented by crates/builder-service.

## 548. around · crates/builder-jobs · weight 24

Direct uses `crates/search-writer/src/search_writer.rs::SearchWriter` at `crates/builder-jobs/src/search.rs:20:12`, `crates/search-writer/src/search_writer.rs::SearchWriter` at `crates/builder-jobs/src/search.rs:36:101`. Public wrappers `crates/search/src/search.rs::SearchWriter` at `crates/search/src/search.rs:14:12`.

Use crates/search's item crates/search/src/search.rs::SearchWriter.

## 549. deep · crates/cli-host-service · weight 24

4 library links. crates/cli-host-service → crates/cli-host-files → crates/cli-host-manifest → crates/server-host-proxy → crates/session-focus.

Have crates/cli-host-service depend on an interface implemented by crates/cli-host-files.

## 550. deep · crates/cli-index-offers · weight 24

6 library links. crates/cli-index-offers → crates/source-files → crates/source-files-git → crates/source-files-ignore → crates/source-model → crates/source-data → crates/shared-model.

Have crates/cli-index-offers depend on an interface implemented by crates/source-files.

## 551. deep · crates/server-builder-fake · weight 24

4 library links. crates/server-builder-fake → crates/server-builder-api → crates/builder-protocol → crates/index-data → crates/shared-model.

Have crates/server-builder-fake depend on an interface implemented by crates/server-builder-api.

## 552. duplicate · crates/tool-orphans-model · weight 24

Identical library bodies after normalization (41 tokens). `crates/tool-orphans-model/src/span_lines.rs::number` at `crates/tool-orphans-model/src/span_lines.rs:10:0`, `crates/tool-suspects-handler/src/handlers/suspects/safe_integer.rs::digit_string` at `crates/tool-suspects-handler/src/handlers/suspects/safe_integer.rs:25:0`.

Keep one copy in the lowest unit that covers every caller.

## 553. hub · crates/index-project · weight 24

Direct dependents include crates/builder-commands, crates/builder-jobs, crates/index, crates/index-overlay. Side effects at `crates/index-project/src/update_index_error_log.rs:19` (std::fs::write).

Move the traits to an interface unit. Wire crates/index-project as its implementation in the program.

## 554. deep · crates/index · weight 22

22 library links. crates/index → crates/index-overlay → crates/index-project → crates/index-engine → crates/resolve-store-parallel → crates/resolve-store-driver → crates/resolve-driver → crates/resolve-rust-receivers → crates/resolve-rust-values → crates/resolve-rust-dispatch → crates/resolve-rust-calls → crates/resolve-rust-type-lookup → crates/resolve-rust-lookup → crates/resolve-rust-types → crates/resolve-rust-scope → crates/resolve-rust-items → crates/resolve-rust-modules → crates/resolve-rust-roots → crates/resolve-rust-context → crates/resolve-rust-uses → crates/resolve-rust-tokens → crates/strip-comments → crates/strip-comments-strings.

Have crates/index depend on an interface implemented by crates/index-overlay.

## 555. misplaced · crates/tool-explore-parts · weight 22

Public item crates/tool-explore-parts/src/wanted_from_nodes.rs::wanted_from_nodes called by `crates/tool-explore-adaptive/src/build_adaptive_section.rs::build_adaptive_section` at `crates/tool-explore-adaptive/src/build_adaptive_section.rs:69:16`, `crates/tool-explore-render/src/build_whole_source.rs::build_whole_source` at `crates/tool-explore-render/src/build_whole_source.rs:53:21`.

Move crates/tool-explore-parts/src/wanted_from_nodes.rs::wanted_from_nodes to crates/tool-explore-budget.

## 556. duplicate · crates/builder-holds · weight 21

Identical library bodies after normalization (26 tokens). `crates/builder-holds/src/service_shared.rs::ServiceShared::wait` at `crates/builder-holds/src/service_shared.rs:26:4`, `crates/builder-process-client/src/state.rs::ClientShared::wait` at `crates/builder-process-client/src/state.rs:30:4`.

Keep one copy in the lowest unit that covers every caller.

## 557. deep · crates/cli-index-notices · weight 20

5 library links. crates/cli-index-notices → crates/cli-index-sync → crates/cli-index-progress → crates/cli-support-help → crates/shared → crates/shared-text.

Have crates/cli-index-notices depend on an interface implemented by crates/cli-index-sync.

## 558. deep · crates/cli-index-sync · weight 20

4 library links. crates/cli-index-sync → crates/cli-index-progress → crates/cli-support-help → crates/shared → crates/shared-text.

Have crates/cli-index-sync depend on an interface implemented by crates/cli-index-progress.

## 559. deep · crates/tool-orphans-store · weight 20

4 library links. crates/tool-orphans-store → crates/tool-support-edges → crates/graph-api → crates/graph-data → crates/shared-model.

Have crates/tool-orphans-store depend on an interface implemented by crates/tool-support-edges.

## 560. duplicate · crates/builder-commands · weight 20

Identical test-setup bodies after normalization (161 tokens). `crates/builder-commands/tests/requests.rs::fixture` at `crates/builder-commands/tests/requests.rs:6:0` (test), `crates/builder-ensure/tests/automatic.rs::fixture` at `crates/builder-ensure/tests/automatic.rs:6:0` (test), `crates/builder-holds/tests/ownership.rs::fixture` at `crates/builder-holds/tests/ownership.rs:6:0` (test), `crates/builder-jobs/tests/runner.rs::fixture` at `crates/builder-jobs/tests/runner.rs:6:0` (test), `crates/builder-maintenance/tests/window.rs::fixture` at `crates/builder-maintenance/tests/window.rs:6:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 561. duplicate · crates/tessera-cli-server-validation · weight 20

Identical test-setup bodies after normalization (50 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs::BlastRepo::write` at `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs:33:4` (test), `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::write` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:65:4` (test), `crates/tessera-sync/tests/sync/module_config_nested/fixture.rs::Indexed::write` at `crates/tessera-sync/tests/sync/module_config_nested/fixture.rs:52:4` (test), `crates/tessera-tools/tests/tools/git_repo.rs::BlastRepo::write` at `crates/tessera-tools/tests/tools/git_repo.rs:33:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::write` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:62:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 562. deep · crates/tool-orphans · weight 18

18 library links. crates/tool-orphans → crates/tool-orphans-inline-check → crates/graph → crates/graph-store → crates/store → crates/store-overlay → crates/store-overrides → crates/store-shadow → crates/store-handle → crates/store-synthesis → crates/store-writes → crates/store-vocab → crates/store-connection → crates/store-revisions → crates/store-query → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-orphans depend on an interface implemented by crates/tool-orphans-inline-check.

## 563. duplicate · crates/cli-index-progress · weight 18

Identical library bodies after normalization (74 tokens). `crates/cli-index-progress/src/format_number.rs::format_number` at `crates/cli-index-progress/src/format_number.rs:4:0`, `crates/tool-explore-delivery/src/build_explore_epilogue.rs::comma_count` at `crates/tool-explore-delivery/src/build_explore_epilogue.rs:70:0`.

Keep one copy in the lowest unit that covers every caller.

## 564. hub · crates/server-host-maintenance · weight 18

Direct dependents include crates/server-host-daemon, crates/server-host-session, crates/server-host-transport. Side effects at `crates/server-host-maintenance/src/maintenance/append_window_record.rs:29` (std::fs::OpenOptions::new), `crates/server-host-maintenance/src/maintenance/last_window_record.rs:8` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/server-host-maintenance as its implementation in the program.

## 565. hub · crates/tool-explore-diagnostics · weight 18

Direct dependents include crates/explore-render-fixtures, crates/tool-explore, crates/tool-explore-budget, crates/tool-explore-controller, crates/tool-explore-delivery, crates/tool-explore-rank, crates/tool-explore-render, crates/tool-explore-summary. Side effects at `crates/tool-explore-diagnostics/src/explore_diagnostics_emit.rs:10` (std::fs::OpenOptions::new).

Move the traits to an interface unit. Wire crates/tool-explore-diagnostics as its implementation in the program.

## 566. deep · crates/savings-fake · weight 16

4 library links. crates/savings-fake → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/savings-fake depend on an interface implemented by crates/tool-protocol.

## 567. duplicate · crates/index-build · weight 16

Identical test-setup bodies after normalization (48 tokens). `crates/index-build/tests/support/project.rs::write` at `crates/index-build/tests/support/project.rs:10:0` (test), `crates/index-frameworks/tests/detection.rs::write` at `crates/index-frameworks/tests/detection.rs:4:0` (test), `crates/tessera-cli-server-validation/tests/server/orphans_cli.rs::write` at `crates/tessera-cli-server-validation/tests/server/orphans_cli.rs:24:0` (test), `crates/tessera-tools/tests/tools/tool_status_changes.rs::write` at `crates/tessera-tools/tests/tools/tool_status_changes.rs:30:0` (test), `crates/tessera-tools/tests/tools/tool_status_files.rs::write` at `crates/tessera-tools/tests/tools/tool_status_files.rs:43:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 568. deep · crates/tool-suspects · weight 15

15 library links. crates/tool-suspects → crates/tool-suspects-handler → crates/tool-suspects-store → crates/tool-suspects-rank → crates/tool-support → crates/tool-support-symbols → crates/tool-support-savings → crates/tool-support-answers → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-suspects depend on an interface implemented by crates/tool-suspects-handler.

## 569. deep · crates/tool-grep · weight 14

14 library links. crates/tool-grep → crates/tool-grep-handler → crates/tool-grep-query → crates/tool-grep-render → crates/tool-grep-index → crates/tool-support-grep → crates/tool-support-hits → crates/tool-support-text → crates/search → crates/search-writer → crates/store-wal → crates/store-kit → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/tool-grep depend on an interface implemented by crates/tool-grep-handler.

## 570. hub · crates/builder-process-client · weight 14

Direct dependents include crates/builder-process, crates/server-host-builder. Side effects at `crates/builder-process-client/src/spawn_builder.rs:19` (std::process::Command::new).

Move the traits to an interface unit. Wire crates/builder-process-client as its implementation in the program.

## 571. hub · crates/search-project-names · weight 13

Direct dependents include crates/tool-support-project. Side effects at `crates/search-project-names/src/lib.rs:40` (std::fs::read).

Move the traits to an interface unit. Wire crates/search-project-names as its implementation in the program.

## 572. misplaced · crates/index-project · weight 13

Public item crates/index-project/src/path_scope_in.rs::path_scope_in called by `crates/builder-commands/src/guard_paths.rs::guard_paths` at `crates/builder-commands/src/guard_paths.rs:25:23`.

Move crates/index-project/src/path_scope_in.rs::path_scope_in to crates/builder-commands.

## 573. deep · crates/server-tool-fake · weight 12

4 library links. crates/server-tool-fake → crates/tool-protocol → crates/source-api → crates/source-data → crates/shared-model.

Have crates/server-tool-fake depend on an interface implemented by crates/tool-protocol.

## 574. duplicate · crates/tessera-cli-server-validation · weight 12

Identical test-setup bodies after normalization (77 tokens). `crates/tessera-cli-server-validation/tests/validation/support.rs::temp_tree` at `crates/tessera-cli-server-validation/tests/validation/support.rs:17:0` (test), `crates/tessera-sync/tests/sync/support.rs::temp_tree` at `crates/tessera-sync/tests/sync/support.rs:28:0` (test), `crates/tessera/tests/sync/support.rs::temp_tree` at `crates/tessera/tests/sync/support.rs:18:0` (test), `crates/watcher-runtime/tests/validation/support.rs::temp_tree` at `crates/watcher-runtime/tests/validation/support.rs:30:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 575. hub · crates/server-host-launch · weight 12

Direct dependents include crates/server-host-control. Side effects at `crates/server-host-launch/src/control/read_server_lock.rs:10` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/server-host-launch as its implementation in the program.

## 576. misplaced · crates/builder-commands · weight 12

Public item crates/builder-commands/src/register_root.rs::register_root called by `crates/builder-service/src/handle_request.rs::handle_request` at `crates/builder-service/src/handle_request.rs:59:12`.

Move crates/builder-commands/src/register_root.rs::register_root to crates/builder-service.

## 577. misplaced · crates/explore-render-fixtures · weight 12

Public item crates/explore-render-fixtures/src/lib.rs::group called by `crates/tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs::name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven` at `crates/tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs:36:9` (test), `crates/tool-explore-clusters/tests/cases/delivery.rs::a_covered_body_becomes_a_reference_and_a_short_span_stays_verbatim` at `crates/tool-explore-clusters/tests/cases/delivery.rs:13:15` (test), `crates/tool-explore-render/tests/cases/render_explore_files.rs::a_retained_section_carries_only_the_source_that_was_rendered` at `crates/tool-explore-render/tests/cases/render_explore_files.rs:37:10` (test), `crates/tool-explore-render/tests/cases/render_explore_files.rs::a_funded_file_that_cannot_be_read_fails_the_answer` at `crates/tool-explore-render/tests/cases/render_explore_files.rs:58:10` (test).

Move crates/explore-render-fixtures/src/lib.rs::group to crates/tool-explore-budget.

## 578. misplaced · crates/tool-explore-diagnostics · weight 10

Public item crates/tool-explore-diagnostics/src/get_explore_budget.rs::get_explore_budget called by `crates/tool-explore-delivery/src/build_explore_epilogue.rs::build_explore_epilogue` at `crates/tool-explore-delivery/src/build_explore_epilogue.rs:53:497`.

Move crates/tool-explore-diagnostics/src/get_explore_budget.rs::get_explore_budget to crates/tool-explore-delivery.

## 579. duplicate · crates/extract-base · weight 9

Identical test-setup bodies after normalization (32 tokens). `crates/extract-base/tests/support/mod.rs::named` at `crates/extract-base/tests/support/mod.rs:46:0` (test), `crates/extract-discovery/tests/discovery/project_config_support.rs::language_map` at `crates/extract-discovery/tests/discovery/project_config_support.rs:58:0` (test), `crates/extract-discovery/tests/discovery/scan_stats_support.rs::tally` at `crates/extract-discovery/tests/discovery/scan_stats_support.rs:109:0` (test), `crates/tool-support-folder/tests/cases/stored_not_indexed_counts.rs::map` at `crates/tool-support-folder/tests/cases/stored_not_indexed_counts.rs:34:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 580. duplicate · crates/extract-golden · weight 9

Identical test/library bodies after normalization (27 tokens). `crates/extract-golden/src/lib.rs::named` at `crates/extract-golden/src/lib.rs:43:0`, `crates/extract-vue/tests/contracts/component.rs::named` at `crates/extract-vue/tests/contracts/component.rs:18:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 581. duplicate · crates/tessera-cli-server-validation · weight 9

Identical test-setup bodies after normalization (79 tokens). `crates/tessera-cli-server-validation/tests/validation/resolve/synth_index.rs::record` at `crates/tessera-cli-server-validation/tests/validation/resolve/synth_index.rs:33:0` (test), `crates/tessera-resolve/tests/resolve/support/store_index.rs::record` at `crates/tessera-resolve/tests/resolve/support/store_index.rs:49:0` (test), `crates/tessera-resolve/tests/resolve/support/synth_index.rs::record` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:49:0` (test), `crates/tessera/tests/resolve/support/synth_index.rs::record` at `crates/tessera/tests/resolve/support/synth_index.rs:49:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 582. hub · crates/builder-process-host · weight 9

Direct dependents include crates/builder-process. Side effects at `crates/builder-process-host/src/job_log_file.rs:20` (std::fs::OpenOptions::new).

Move the traits to an interface unit. Wire crates/builder-process-host as its implementation in the program.

## 583. hub · crates/cli-host-manifest · weight 9

Direct dependents include crates/cli-host-config, crates/cli-host-files, crates/cli-host-install, crates/cli-host-service, crates/cli-host-wiring. Side effects at `crates/cli-host-manifest/src/file_has_digest.rs:14` (std::fs::File::open), `crates/cli-host-manifest/src/load_manifest.rs:13` (std::fs::read_to_string), `crates/cli-host-manifest/src/save_manifest.rs:22` (std::fs::write).

Move the traits to an interface unit. Wire crates/cli-host-manifest as its implementation in the program.

## 584. hub · crates/cli-host-files · weight 7

Direct dependents include crates/cli-host-install, crates/cli-host-service, crates/cli-host-wiring. Side effects at `crates/cli-host-files/src/place_binary.rs:49` (std::fs::File::open), `crates/cli-host-files/src/place_binary.rs:65` (std::fs::copy), `crates/cli-host-files/src/remove_item.rs:36` (std::fs::read_dir), `crates/cli-host-files/src/remove_mcp_entry.rs:17` (std::fs::read_to_string), `crates/cli-host-files/src/remove_mcp_entry.rs:41` (std::fs::write), `crates/cli-host-files/src/write_skill.rs:23` (std::fs::write).

Move the traits to an interface unit. Wire crates/cli-host-files as its implementation in the program.

## 585. hub · crates/index-hooks · weight 7

Direct dependents include crates/cli-index-actions, crates/cli-index-offers, crates/index. Side effects at `crates/index-hooks/src/install_sync_hook_in.rs:46` (std::fs::read), `crates/index-hooks/src/remove_sync_hook_in.rs:31` (std::fs::read), `crates/index-hooks/src/sync_hook_installed_in.rs:24` (std::fs::read), `crates/index-hooks/src/write_hook.rs:11` (std::fs::write), `crates/index-hooks/src/write_hook.rs:19` (std::fs::write).

Move the traits to an interface unit. Wire crates/index-hooks as its implementation in the program.

## 586. hub · crates/server-savings · weight 7

Direct dependents include crates/server-host-daemon. Side effects at `crates/server-savings/src/config.rs:4` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/server-savings as its implementation in the program.

## 587. deep · crates/server-core · weight 6

6 library links. crates/server-core → crates/server-core-projects → crates/store-location → crates/store-schema → crates/store-row → crates/graph-data → crates/shared-model.

Have crates/server-core depend on an interface implemented by crates/server-core-projects.

## 588. duplicate · crates/cli-index-actions · weight 6

Identical test-setup bodies after normalization (49 tokens). `crates/cli-index-actions/tests/cases/fixture.rs::initialized` at `crates/cli-index-actions/tests/cases/fixture.rs:4:0` (test), `crates/cli-index-maintenance/tests/cases/fixture.rs::initialized` at `crates/cli-index-maintenance/tests/cases/fixture.rs:4:0` (test), `crates/cli-index-small/tests/cases/fixture.rs::initialized` at `crates/cli-index-small/tests/cases/fixture.rs:4:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 589. duplicate · crates/cli-registry · weight 6

Identical test-setup bodies after normalization (27 tokens). `crates/cli-registry/tests/cases/project_tool_call_tests.rs::indexed` at `crates/cli-registry/tests/cases/project_tool_call_tests.rs:73:0` (test), `crates/tessera-tools/tests/tools/tool_index_root.rs::open_table` at `crates/tessera-tools/tests/tools/tool_index_root.rs:73:0` (test), `crates/tool-support-project/src/index_root_fixture_tests.rs::open_table` at `crates/tool-support-project/src/index_root_fixture_tests.rs:35:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 590. duplicate · crates/extract-base · weight 6

Identical test-setup bodies after normalization (36 tokens). `crates/extract-base/tests/sfc/fold_script_result.rs::edge` at `crates/extract-base/tests/sfc/fold_script_result.rs:20:0` (test), `crates/graph-reader/src/contracts/rows.rs::edge` at `crates/graph-reader/src/contracts/rows.rs:51:0` (test), `crates/store-overlay/tests/stack/fixtures.rs::edge` at `crates/store-overlay/tests/stack/fixtures.rs:50:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 591. duplicate · crates/graph-store · weight 6

Identical test-setup bodies after normalization (25 tokens). `crates/graph-store/tests/lookup.rs::ids` at `crates/graph-store/tests/lookup.rs:33:0` (test), `crates/tessera-tools/tests/tools/tool_support_find_all_symbols.rs::ids` at `crates/tessera-tools/tests/tools/tool_support_find_all_symbols.rs:9:0` (test), `crates/tool-node-details/tests/contracts/narrow_matches.rs::ids` at `crates/tool-node-details/tests/contracts/narrow_matches.rs:15:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 592. duplicate · crates/index-rebind · weight 6

Identical test-setup bodies after normalization (35 tokens). `crates/index-rebind/tests/definitions.rs::pairs` at `crates/index-rebind/tests/definitions.rs:5:0` (test), `crates/tessera-parity/tests/parity/unit/done/overlay/judge_fold_tests.rs::meta` at `crates/tessera-parity/tests/parity/unit/done/overlay/judge_fold_tests.rs:9:0` (test), `crates/tool-support-folder/tests/cases/stored_not_indexed_counts.rs::metadata` at `crates/tool-support-folder/tests/cases/stored_not_indexed_counts.rs:38:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 593. duplicate · crates/resolve-driver · weight 6

Identical test-setup bodies after normalization (26 tokens). `crates/resolve-driver/tests/module_visibility.rs::func` at `crates/resolve-driver/tests/module_visibility.rs:14:0` (test), `crates/resolve-exact/tests/eligibility.rs::func` at `crates/resolve-exact/tests/eligibility.rs:15:0` (test), `crates/resolve-exact/tests/kinds.rs::func` at `crates/resolve-exact/tests/kinds.rs:15:0` (test), `crates/resolve-exact/tests/ranking.rs::func` at `crates/resolve-exact/tests/ranking.rs:15:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 594. duplicate · crates/resolve-synthesis · weight 6

Identical test-setup bodies after normalization (39 tokens). `crates/resolve-synthesis/tests/retry.rs::edge` at `crates/resolve-synthesis/tests/retry.rs:13:0` (test), `crates/tessera-resolve/tests/resolve/interface_fixture.rs::e` at `crates/tessera-resolve/tests/resolve/interface_fixture.rs:23:0` (test), `crates/tessera-resolve/tests/resolve/synthesis_interface_cap.rs::e` at `crates/tessera-resolve/tests/resolve/synthesis_interface_cap.rs:17:0` (test), `crates/tessera-resolve/tests/resolve/synthesize_store.rs::edge` at `crates/tessera-resolve/tests/resolve/synthesize_store.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 595. duplicate · crates/tessera-cli-server-validation · weight 6

Identical test-setup bodies after normalization (68 tokens). `crates/tessera-cli-server-validation/tests/cli/partial_answer_sign.rs::git` at `crates/tessera-cli-server-validation/tests/cli/partial_answer_sign.rs:35:0` (test), `crates/tessera-cli-server-validation/tests/server/partial_index_one_listing.rs::git` at `crates/tessera-cli-server-validation/tests/server/partial_index_one_listing.rs:22:0` (test), `crates/tessera-tools/tests/tools/focus_prefixes.rs::git` at `crates/tessera-tools/tests/tools/focus_prefixes.rs:12:0` (test), `crates/tessera-tools/tests/tools/partial_folder/fixture.rs::git` at `crates/tessera-tools/tests/tools/partial_folder/fixture.rs:3:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 596. duplicate · crates/tessera-cli-server-validation · weight 6

Identical test-setup bodies after normalization (104 tokens). `crates/tessera-cli-server-validation/tests/validation/resolve/synth_index.rs::SynthIndex::synthesized` at `crates/tessera-cli-server-validation/tests/validation/resolve/synth_index.rs:100:4` (test), `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::synthesized` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:183:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::synthesized` at `crates/tessera/tests/resolve/support/synth_index.rs:183:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 597. duplicate · crates/tessera-cli-server-validation · weight 6

Identical test-setup bodies after normalization (92 tokens). `crates/tessera-cli-server-validation/tests/validation/resolve/synth_index.rs::temp_dir` at `crates/tessera-cli-server-validation/tests/validation/resolve/synth_index.rs:24:0` (test), `crates/tessera-resolve/tests/resolve/support/synth_index.rs::temp_dir` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:40:0` (test), `crates/tessera/tests/resolve/support/synth_index.rs::temp_dir` at `crates/tessera/tests/resolve/support/synth_index.rs:40:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 598. duplicate · crates/tessera-cli-server-validation · weight 6

Identical test-setup bodies after normalization (222 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/indexed_repo.rs::IndexedRepo::new` at `crates/tessera-cli-server-validation/tests/validation/tools/indexed_repo.rs:26:4` (test), `crates/tessera-resolve/tests/resolve/support/indexed_repo.rs::IndexedRepo::new` at `crates/tessera-resolve/tests/resolve/support/indexed_repo.rs:31:4` (test), `crates/tessera-tools/tests/tools/indexed_repo.rs::IndexedRepo::new` at `crates/tessera-tools/tests/tools/indexed_repo.rs:30:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 599. duplicate · crates/tessera-resolve · weight 6

Identical test-setup bodies after normalization (84 tokens). `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::named` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:71:4` (test), `crates/tessera-sync/tests/sync/module_config_nested/fixture.rs::Indexed::named` at `crates/tessera-sync/tests/sync/module_config_nested/fixture.rs:58:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::named` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:68:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 600. duplicate · crates/tessera-resolve · weight 6

Identical test-setup bodies after normalization (80 tokens). `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::outgoing` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:101:4` (test), `crates/tessera-sync/tests/sync/module_config_nested/fixture.rs::Indexed::outgoing` at `crates/tessera-sync/tests/sync/module_config_nested/fixture.rs:70:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::outgoing` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:98:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 601. duplicate · crates/tessera-sync · weight 6

Identical test-setup bodies after normalization (37 tokens). `crates/tessera-sync/tests/sync/layer_not_indexed_counts.rs::options` at `crates/tessera-sync/tests/sync/layer_not_indexed_counts.rs:17:0` (test), `crates/tessera-sync/tests/sync/layer_scope_catch_up.rs::options` at `crates/tessera-sync/tests/sync/layer_scope_catch_up.rs:18:0` (test), `crates/tessera-sync/tests/sync/overlay_wire.rs::options` at `crates/tessera-sync/tests/sync/overlay_wire.rs:30:0` (test), `crates/tessera-sync/tests/sync/scope_digest_catch_up.rs::options` at `crates/tessera-sync/tests/sync/scope_digest_catch_up.rs:17:0` (test), `crates/tessera-sync/tests/sync/scope_digest_revert.rs::options` at `crates/tessera-sync/tests/sync/scope_digest_revert.rs:19:0` (test), `crates/tessera-sync/tests/sync/seed_catch_up_fold.rs::options` at `crates/tessera-sync/tests/sync/seed_catch_up_fold.rs:20:0` (test), `crates/tessera-sync/tests/sync/seed_copied_in_mark.rs::options` at `crates/tessera-sync/tests/sync/seed_copied_in_mark.rs:18:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 602. duplicate · crates/tool-blast-handler · weight 6

Identical test-setup bodies after normalization (131 tokens). `crates/tool-blast-handler/tests/contracts/sessions.rs::read_only_session_reports_pending_file` at `crates/tool-blast-handler/tests/contracts/sessions.rs:54:4` (test), `crates/tool-grep-handler/tests/contracts/fresh.rs::read_only_session_reports_pending_file` at `crates/tool-grep-handler/tests/contracts/fresh.rs:54:4` (test), `crates/tool-suspects-handler/tests/contracts/suspects_tool_call.rs::read_only_session_reports_pending_file` at `crates/tool-suspects-handler/tests/contracts/suspects_tool_call.rs:66:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 603. duplicate · crates/tool-blast-radius · weight 6

Identical test-setup bodies after normalization (41 tokens). `crates/tool-blast-radius/tests/radius/test_support.rs::changed` at `crates/tool-blast-radius/tests/radius/test_support.rs:3:0` (test), `crates/tool-blast-render/tests/contracts/test_support.rs::changed` at `crates/tool-blast-render/tests/contracts/test_support.rs:5:0` (test), `crates/tool-support-diff/tests/cases/apply_hunks.rs::bare` at `crates/tool-support-diff/tests/cases/apply_hunks.rs:3:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 604. duplicate · crates/tool-orphans-orphaned-by · weight 6

Identical library bodies after normalization (28 tokens). `crates/tool-orphans-orphaned-by/src/orphaned_by_read.rs::symbol_id` at `crates/tool-orphans-orphaned-by/src/orphaned_by_read.rs:61:0`, `crates/tool-orphans-reachable/src/reachable_json.rs::symbol_id` at `crates/tool-orphans-reachable/src/reachable_json.rs:37:0`.

Keep one copy in the lowest unit that covers every caller.

## 605. duplicate · crates/tool-orphans-store · weight 6

Identical test-setup bodies after normalization (26 tokens). `crates/tool-orphans-store/tests/cases/fake_reads_tests.rs::ids` at `crates/tool-orphans-store/tests/cases/fake_reads_tests.rs:34:0` (test), `crates/tool-support-edges/tests/cases/rows.rs::ids` at `crates/tool-support-edges/tests/cases/rows.rs:31:0` (test), `crates/tool-support-segments/tests/cases/indexed_project_segment_matches.rs::names` at `crates/tool-support-segments/tests/cases/indexed_project_segment_matches.rs:16:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 606. duplicate · crates/watch-sync-driver · weight 6

Identical test-setup bodies after normalization (35 tokens). `crates/watch-sync-driver/tests/driver/main.rs::changed` at `crates/watch-sync-driver/tests/driver/main.rs:66:0` (test), `crates/watch-sync-schedule/tests/schedule.rs::changed` at `crates/watch-sync-schedule/tests/schedule.rs:11:0` (test), `crates/watch-sync-store/tests/sync.rs::changed` at `crates/watch-sync-store/tests/sync.rs:42:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 607. hub · crates/cli-host-config · weight 6

Direct dependents include crates/cli-host-wiring. Side effects at `crates/cli-host-config/src/wire_json_mcp.rs:51` (std::fs::write), `crates/cli-host-config/src/wire_json_mcp.rs:67` (std::fs::read_to_string), `crates/cli-host-config/src/wire_toml_mcp.rs:28` (std::fs::read_to_string), `crates/cli-host-config/src/wire_toml_mcp.rs:47` (std::fs::write).

Move the traits to an interface unit. Wire crates/cli-host-config as its implementation in the program.

## 608. hub · crates/cli-host-service · weight 6

Direct dependents include crates/cli-host-install, crates/cli-host-wiring. Side effects at `crates/cli-host-service/src/register_service.rs:74` (std::fs::write).

Move the traits to an interface unit. Wire crates/cli-host-service as its implementation in the program.

## 609. hub · crates/tool-blast-handler · weight 6

Direct dependents include crates/tool-blast. Side effects at `crates/tool-blast-handler/src/jin/jin_tests_for.rs:21` (std::process::Command::new).

Move the traits to an interface unit. Wire crates/tool-blast-handler as its implementation in the program.

## 610. hub · crates/tool-orphans-inline-check · weight 6

Direct dependents include crates/cli-registry, crates/tool-orphans. Side effects at `crates/tool-orphans-inline-check/src/call_sites.rs:36` (std::fs::read_to_string), `crates/tool-orphans-inline-check/src/read_inline_check.rs:44` (std::fs::read), `crates/tool-orphans-inline-check/src/read_inline_check.rs:47` (std::fs::read_to_string).

Move the traits to an interface unit. Wire crates/tool-orphans-inline-check as its implementation in the program.

## 611. duplicate · crates/cli-host-harness · weight 4

Identical test-setup bodies after normalization (26 tokens). `crates/cli-host-harness/tests/cases/parse_install_args_tests.rs::args` at `crates/cli-host-harness/tests/cases/parse_install_args_tests.rs:3:0` (test), `crates/cli-host-harness/tests/cases/parse_uninstall_args_tests.rs::args` at `crates/cli-host-harness/tests/cases/parse_uninstall_args_tests.rs:3:0` (test), `crates/cli-host-install/tests/cases/test_support.rs::owned` at `crates/cli-host-install/tests/cases/test_support.rs:49:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 612. duplicate · crates/resolve-callbacks · weight 4

Identical test-setup bodies after normalization (42 tokens). `crates/resolve-callbacks/tests/callback_imports.rs::pick` at `crates/resolve-callbacks/tests/callback_imports.rs:36:0` (test), `crates/resolve-callbacks/tests/callback_ranking.rs::pick` at `crates/resolve-callbacks/tests/callback_ranking.rs:35:0` (test), `crates/resolve-callbacks/tests/callbacks.rs::pick` at `crates/resolve-callbacks/tests/callbacks.rs:24:0` (test), `crates/resolve-callbacks/tests/qualified_callbacks.rs::pick` at `crates/resolve-callbacks/tests/qualified_callbacks.rs:36:0` (test), `crates/resolve-callbacks/tests/swift_callbacks.rs::pick` at `crates/resolve-callbacks/tests/swift_callbacks.rs:35:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 613. duplicate · crates/resolve-framework-sveltekit-router · weight 4

Identical test-setup bodies after normalization (42 tokens). `crates/resolve-framework-sveltekit-router/tests/support/mod.rs::add_page` at `crates/resolve-framework-sveltekit-router/tests/support/mod.rs:5:0` (test), `crates/resolve-sveltekit/tests/sveltekit_link_edges.rs::add_page` at `crates/resolve-sveltekit/tests/sveltekit_link_edges.rs:10:0` (test), `crates/resolve-sveltekit/tests/sveltekit_page_component_edges.rs::add_page` at `crates/resolve-sveltekit/tests/sveltekit_page_component_edges.rs:10:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 614. duplicate · crates/resolve-jsx-tags · weight 4

Identical test-setup bodies after normalization (29 tokens). `crates/resolve-jsx-tags/tests/parents.rs::Fixture::nodes_by_name` at `crates/resolve-jsx-tags/tests/parents.rs:55:4` (test), `crates/resolve-jsx-tags/tests/render.rs::Fixture::nodes_by_name` at `crates/resolve-jsx-tags/tests/render.rs:55:4` (test), `crates/resolve-pascal-form/tests/support/mod.rs::Graph::nodes_by_name` at `crates/resolve-pascal-form/tests/support/mod.rs:16:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 615. duplicate · crates/resolve-jsx-tags · weight 4

Identical test-setup bodies after normalization (29 tokens). `crates/resolve-jsx-tags/tests/parents.rs::Fixture::nodes_of_kind` at `crates/resolve-jsx-tags/tests/parents.rs:49:4` (test), `crates/resolve-jsx-tags/tests/render.rs::Fixture::nodes_of_kind` at `crates/resolve-jsx-tags/tests/render.rs:49:4` (test), `crates/resolve-pascal-form/tests/support/mod.rs::Graph::nodes_of_kind` at `crates/resolve-pascal-form/tests/support/mod.rs:14:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 616. duplicate · crates/tessera-sync · weight 4

Identical test-setup bodies after normalization (80 tokens). `crates/tessera-sync/tests/sync/layer_scope_catch_up.rs::files` at `crates/tessera-sync/tests/sync/layer_scope_catch_up.rs:52:0` (test), `crates/tessera-sync/tests/sync/overlay_stack.rs::files` at `crates/tessera-sync/tests/sync/overlay_stack.rs:20:0` (test), `crates/tessera-sync/tests/sync/overlay_wire/comparison.rs::files` at `crates/tessera-sync/tests/sync/overlay_wire/comparison.rs:28:0` (test), `crates/tessera-sync/tests/sync/scope_digest_catch_up.rs::files` at `crates/tessera-sync/tests/sync/scope_digest_catch_up.rs:37:0` (test), `crates/tessera-sync/tests/sync/seed_catch_up_fold.rs::files` at `crates/tessera-sync/tests/sync/seed_catch_up_fold.rs:72:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 617. duplicate · crates/tessera-tools · weight 4

Identical test-setup bodies after normalization (34 tokens). `crates/tessera-tools/tests/tools/tool_support_indexed_project_search_nodes_usize_max.rs::named` at `crates/tessera-tools/tests/tools/tool_support_indexed_project_search_nodes_usize_max.rs:14:0` (test), `crates/tool-support-project/tests/cases/indexed_project_search_nodes.rs::named` at `crates/tool-support-project/tests/cases/indexed_project_search_nodes.rs:12:0` (test), `crates/tool-support-project/tests/cases/indexed_project_search_nodes_js_limit.rs::named` at `crates/tool-support-project/tests/cases/indexed_project_search_nodes_js_limit.rs:19:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 618. misplaced · crates/explore-render-fixtures · weight 4

Public item crates/explore-render-fixtures/src/lib.rs::budget called by `crates/tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs::name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven` at `crates/tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs:39:9` (test), `crates/tool-explore-clusters/tests/cases/delivery.rs::a_covered_body_becomes_a_reference_and_a_short_span_stays_verbatim` at `crates/tool-explore-clusters/tests/cases/delivery.rs:16:51` (test).

Move crates/explore-render-fixtures/src/lib.rs::budget to crates/tool-explore-budget.

## 619. duplicate · crates/tessera-parity · weight 3

Identical test-setup bodies after normalization (40 tokens). `crates/tessera-parity/tests/parity/compare_answer_sets_tests.rs::set` at `crates/tessera-parity/tests/parity/compare_answer_sets_tests.rs:7:0` (test), `crates/tessera-parity/tests/parity/skipped_absent_tests.rs::listed` at `crates/tessera-parity/tests/parity/skipped_absent_tests.rs:8:0` (test), `crates/tessera-parity/tests/parity/split_left_skipped_tests.rs::listed` at `crates/tessera-parity/tests/parity/split_left_skipped_tests.rs:8:0` (test), `crates/tessera-parity/tests/parity/split_skipped_tests.rs::listed` at `crates/tessera-parity/tests/parity/split_skipped_tests.rs:10:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 620. duplicate · crates/tessera-parity · weight 3

Identical test-setup bodies after normalization (45 tokens). `crates/tessera-parity/tests/parity/unit/done/overlay/judge_base_untouched_tests.rs::stamps` at `crates/tessera-parity/tests/parity/unit/done/overlay/judge_base_untouched_tests.rs:5:0` (test), `crates/tessera-parity/tests/parity/unit/done/overlay/judge_fold_tests.rs::stamps` at `crates/tessera-parity/tests/parity/unit/done/overlay/judge_fold_tests.rs:5:0` (test), `crates/tessera-parity/tests/parity/unit/done/overlay/read_file_stamps_tests.rs::stamps` at `crates/tessera-parity/tests/parity/unit/done/overlay/read_file_stamps_tests.rs:5:0` (test), `crates/tessera-parity/tests/parity/unit/done/overlay/restamped_paths_tests.rs::stamps` at `crates/tessera-parity/tests/parity/unit/done/overlay/restamped_paths_tests.rs:5:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 621. duplicate · crates/tessera-resolve · weight 3

Identical test-setup bodies after normalization (45 tokens). `crates/tessera-resolve/tests/resolve/frameworks_bridge.rs::with_nodes` at `crates/tessera-resolve/tests/resolve/frameworks_bridge.rs:112:0` (test), `crates/tessera-resolve/tests/resolve/frameworks_swift.rs::ctx` at `crates/tessera-resolve/tests/resolve/frameworks_swift.rs:29:0` (test), `crates/tessera-resolve/tests/resolve/objc_messages.rs::project` at `crates/tessera-resolve/tests/resolve/objc_messages.rs:53:0` (test), `crates/tessera-resolve/tests/resolve/objc_typed_receivers.rs::project` at `crates/tessera-resolve/tests/resolve/objc_typed_receivers.rs:22:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 622. hub · crates/cli-host-server · weight 3

Direct dependents include crates/tessera, crates/tessera-cli-server-validation. Side effects at `crates/cli-host-server/src/process_install_system.rs:45` (std::process::Command::new).

Move the traits to an interface unit. Wire crates/cli-host-server as its implementation in the program.

## 623. duplicate · crates/builder-process-host · weight 2

Identical test-setup bodies after normalization (27 tokens). `crates/builder-process-host/tests/pipes.rs::Output::write` at `crates/builder-process-host/tests/pipes.rs:18:4` (test), `crates/cli-host-server/tests/cases/test_out.rs::SharedOut::write` at `crates/cli-host-server/tests/cases/test_out.rs:10:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 624. duplicate · crates/cli-index-report · weight 2

Identical test-setup bodies after normalization (33 tokens). `crates/cli-index-report/tests/cases/render_status_text_tests.rs::layer` at `crates/cli-index-report/tests/cases/render_status_text_tests.rs:9:0` (test), `crates/tool-support-answers/tests/cases/stale_layer_answer.rs::state` at `crates/tool-support-answers/tests/cases/stale_layer_answer.rs:8:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 625. duplicate · crates/cli-nav-context · weight 2

Identical test-setup bodies after normalization (26 tokens). `crates/cli-nav-context/tests/cases/context_cli_command_tests.rs::keys` at `crates/cli-nav-context/tests/cases/context_cli_command_tests.rs:63:0` (test), `crates/cli-nav-render/tests/cases/graph_json_tests.rs::keys` at `crates/cli-nav-render/tests/cases/graph_json_tests.rs:40:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 626. duplicate · crates/cli-nav-graph · weight 2

Identical test-setup bodies after normalization (54 tokens). `crates/cli-nav-graph/tests/cases/callees_answer_tests.rs::layer_state` at `crates/cli-nav-graph/tests/cases/callees_answer_tests.rs:38:0` (test), `crates/cli-nav-graph/tests/cases/callers_answer_tests.rs::layer_state` at `crates/cli-nav-graph/tests/cases/callers_answer_tests.rs:38:0` (test), `crates/cli-nav-graph/tests/cases/impact_answer_tests.rs::layer_state` at `crates/cli-nav-graph/tests/cases/impact_answer_tests.rs:34:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 627. duplicate · crates/cli-nav-graph · weight 2

Identical test-setup bodies after normalization (61 tokens). `crates/cli-nav-graph/tests/cases/graph_command_tests.rs::node` at `crates/cli-nav-graph/tests/cases/graph_command_tests.rs:18:0` (test), `crates/cli-nav-traversal/tests/cases/read_graph_answer_tests.rs::node` at `crates/cli-nav-traversal/tests/cases/read_graph_answer_tests.rs:10:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 628. duplicate · crates/cli-nav-hierarchy · weight 2

Identical test-setup bodies after normalization (65 tokens). `crates/cli-nav-hierarchy/tests/cases/answer_implementations_tests.rs::writes` at `crates/cli-nav-hierarchy/tests/cases/answer_implementations_tests.rs:76:0` (test), `crates/cli-nav-listing/tests/cases/files_command_tests.rs::writes` at `crates/cli-nav-listing/tests/cases/files_command_tests.rs:28:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 629. duplicate · crates/cli-support-server · weight 2

Identical test-setup bodies after normalization (87 tokens). `crates/cli-support-server/tests/cases/serve_env_from_process_tests.rs::env` at `crates/cli-support-server/tests/cases/serve_env_from_process_tests.rs:3:0` (test), `crates/cli-support-terminal/tests/cases/supports_unicode_tests.rs::env` at `crates/cli-support-terminal/tests/cases/supports_unicode_tests.rs:4:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 630. duplicate · crates/extract-base · weight 2

Identical test-setup bodies after normalization (44 tokens). `crates/extract-base/tests/pascal.rs::contains` at `crates/extract-base/tests/pascal.rs:22:0` (test), `crates/extract-cobol/tests/contracts/cobol_support.rs::contains` at `crates/extract-cobol/tests/contracts/cobol_support.rs:22:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 631. duplicate · crates/extract-erlang · weight 2

Identical test-setup bodies after normalization (44 tokens). `crates/extract-erlang/tests/extraction.rs::references` at `crates/extract-erlang/tests/extraction.rs:16:0` (test), `crates/extract-nix/tests/contracts/nix_support.rs::names` at `crates/extract-nix/tests/contracts/nix_support.rs:12:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 632. duplicate · crates/extract-nix · weight 2

Identical test-setup bodies after normalization (30 tokens). `crates/extract-nix/tests/extraction.rs::refs` at `crates/extract-nix/tests/extraction.rs:14:0` (test), `crates/extract-solidity/tests/extraction.rs::references` at `crates/extract-solidity/tests/extraction.rs:16:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 633. duplicate · crates/extract-pascal · weight 2

Identical test-setup bodies after normalization (122 tokens). `crates/extract-pascal/tests/parse_comparison.rs::native_tree_dump::walk` at `crates/extract-pascal/tests/parse_comparison.rs:4:4` (test), `crates/extract-terraform/tests/parse_comparison.rs::native_tree_dump::walk` at `crates/extract-terraform/tests/parse_comparison.rs:8:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 634. duplicate · crates/extract-svelte · weight 2

Identical test-setup bodies after normalization (57 tokens). `crates/extract-svelte/tests/contracts/svelte.rs::calls_from` at `crates/extract-svelte/tests/contracts/svelte.rs:6:0` (test), `crates/extract-vue/tests/contracts/component.rs::calls_from` at `crates/extract-vue/tests/contracts/component.rs:22:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 635. duplicate · crates/graph-hierarchy · weight 2

Identical test-setup bodies after normalization (37 tokens). `crates/graph-hierarchy/tests/support/tree.rs::synthesized_edge` at `crates/graph-hierarchy/tests/support/tree.rs:17:0` (test), `crates/graph-hops/tests/dispatch.rs::synthesized_edge` at `crates/graph-hops/tests/dispatch.rs:45:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 636. duplicate · crates/graph-reader · weight 2

Identical test-setup bodies after normalization (101 tokens). `crates/graph-reader/src/contracts/rows.rs::node` at `crates/graph-reader/src/contracts/rows.rs:11:0` (test), `crates/resolve-base-model/src/test_support.rs::node` at `crates/resolve-base-model/src/test_support.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 637. duplicate · crates/resolve-base-exports · weight 2

Identical test-setup bodies after normalization (43 tokens). `crates/resolve-base-exports/tests/cases/fixtures.rs::decl` at `crates/resolve-base-exports/tests/cases/fixtures.rs:11:0` (test), `crates/resolve-base-resolver/tests/cases/fixtures.rs::decl` at `crates/resolve-base-resolver/tests/cases/fixtures.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 638. duplicate · crates/resolve-base-exports · weight 2

Identical test-setup bodies after normalization (40 tokens). `crates/resolve-base-exports/tests/cases/fixtures.rs::member` at `crates/resolve-base-exports/tests/cases/fixtures.rs:25:0` (test), `crates/resolve-base-resolver/tests/cases/fixtures.rs::member` at `crates/resolve-base-resolver/tests/cases/fixtures.rs:28:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 639. duplicate · crates/resolve-base-exports · weight 2

Identical test-setup bodies after normalization (65 tokens). `crates/resolve-base-exports/tests/cases/fixtures.rs::project` at `crates/resolve-base-exports/tests/cases/fixtures.rs:53:0` (test), `crates/resolve-base-resolver/tests/cases/fixtures.rs::project` at `crates/resolve-base-resolver/tests/cases/fixtures.rs:56:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 640. duplicate · crates/resolve-base-exports · weight 2

Identical test-setup bodies after normalization (38 tokens). `crates/resolve-base-exports/tests/cases/fixtures.rs::python_decl` at `crates/resolve-base-exports/tests/cases/fixtures.rs:39:0` (test), `crates/resolve-base-resolver/tests/cases/fixtures.rs::python_decl` at `crates/resolve-base-resolver/tests/cases/fixtures.rs:42:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 641. duplicate · crates/resolve-driver · weight 2

Identical test-setup bodies after normalization (59 tokens). `crates/resolve-driver/tests/type_qualified.rs::node_at` at `crates/resolve-driver/tests/type_qualified.rs:89:0` (test), `crates/resolve-swift-calls/tests/support/mod.rs::node_at` at `crates/resolve-swift-calls/tests/support/mod.rs:46:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 642. duplicate · crates/resolve-exact · weight 2

Identical test-setup bodies after normalization (60 tokens). `crates/resolve-exact/tests/eligibility.rs::target` at `crates/resolve-exact/tests/eligibility.rs:27:0` (test), `crates/resolve-exact/tests/kinds.rs::target` at `crates/resolve-exact/tests/kinds.rs:27:0` (test), `crates/resolve-exact/tests/ranking.rs::target` at `crates/resolve-exact/tests/ranking.rs:27:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 643. duplicate · crates/resolve-mybatis · weight 2

Identical test-setup bodies after normalization (25 tokens). `crates/resolve-mybatis/tests/mybatis_java_xml_edges.rs::Graph::node_by_id` at `crates/resolve-mybatis/tests/mybatis_java_xml_edges.rs:27:4` (test), `crates/resolve-test-request/tests/support/mod.rs::RouteGraph::node_by_id` at `crates/resolve-test-request/tests/support/mod.rs:26:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 644. duplicate · crates/resolve-mybatis · weight 2

Identical test-setup bodies after normalization (29 tokens). `crates/resolve-mybatis/tests/mybatis_java_xml_edges.rs::Graph::nodes_by_name` at `crates/resolve-mybatis/tests/mybatis_java_xml_edges.rs:31:4` (test), `crates/resolve-test-request/tests/support/mod.rs::RouteGraph::nodes_by_name` at `crates/resolve-test-request/tests/support/mod.rs:29:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 645. duplicate · crates/resolve-mybatis · weight 2

Identical test-setup bodies after normalization (29 tokens). `crates/resolve-mybatis/tests/mybatis_java_xml_edges.rs::Graph::nodes_of_kind` at `crates/resolve-mybatis/tests/mybatis_java_xml_edges.rs:15:4` (test), `crates/resolve-test-request/tests/support/mod.rs::RouteGraph::nodes_of_kind` at `crates/resolve-test-request/tests/support/mod.rs:13:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 646. duplicate · crates/resolve-vbnet · weight 2

Identical test-setup bodies after normalization (32 tokens). `crates/resolve-vbnet/tests/match_vb_path_call.rs::vb` at `crates/resolve-vbnet/tests/match_vb_path_call.rs:4:0` (test), `crates/resolve-vbnet/tests/match_vb_typed_call.rs::vb` at `crates/resolve-vbnet/tests/match_vb_typed_call.rs:3:0` (test), `crates/resolve-vbnet/tests/support/mod.rs::vb` at `crates/resolve-vbnet/tests/support/mod.rs:11:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 647. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (143 tokens). `crates/tessera-cli-server-validation/tests/validation/parallel_resolution_support.rs::build` at `crates/tessera-cli-server-validation/tests/validation/parallel_resolution_support.rs:39:0` (test), `crates/tessera/tests/sync/index_parallel_resolution.rs::build` at `crates/tessera/tests/sync/index_parallel_resolution.rs:39:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 648. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (59 tokens). `crates/tessera-cli-server-validation/tests/validation/parallel_resolution_support.rs::fixture` at `crates/tessera-cli-server-validation/tests/validation/parallel_resolution_support.rs:15:0` (test), `crates/tessera/tests/sync/index_parallel_resolution.rs::fixture` at `crates/tessera/tests/sync/index_parallel_resolution.rs:15:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 649. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (37 tokens). `crates/tessera-cli-server-validation/tests/validation/parallel_resolution_support.rs::options` at `crates/tessera-cli-server-validation/tests/validation/parallel_resolution_support.rs:28:0` (test), `crates/tessera/tests/sync/index_parallel_resolution.rs::options` at `crates/tessera/tests/sync/index_parallel_resolution.rs:28:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 650. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (30 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs::BlastRepo::commit` at `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs:58:4` (test), `crates/tessera-tools/tests/tools/git_repo.rs::BlastRepo::commit` at `crates/tessera-tools/tests/tools/git_repo.rs:72:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 651. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (118 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs::BlastRepo::git` at `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs:40:4` (test), `crates/tessera-tools/tests/tools/git_repo.rs::BlastRepo::git` at `crates/tessera-tools/tests/tools/git_repo.rs:40:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 652. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (29 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs::BlastRepo::new` at `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs:18:4` (test), `crates/tessera-tools/tests/tools/git_repo.rs::BlastRepo::new` at `crates/tessera-tools/tests/tools/git_repo.rs:18:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 653. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (51 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs::BlastRepo::plain` at `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs:25:4` (test), `crates/tessera-tools/tests/tools/git_repo.rs::BlastRepo::plain` at `crates/tessera-tools/tests/tools/git_repo.rs:25:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 654. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (108 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs::index_at` at `crates/tessera-cli-server-validation/tests/validation/tools/blast_repo.rs:70:0` (test), `crates/tessera-tools/tests/tools/git_repo.rs::index_at` at `crates/tessera-tools/tests/tools/git_repo.rs:85:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 655. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (277 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/index.rs::written` at `crates/tessera-cli-server-validation/tests/validation/tools/index.rs:17:0` (test), `crates/tessera-tools/tests/tools/index.rs::written` at `crates/tessera-tools/tests/tools/index.rs:17:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 656. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (45 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/project.rs::edge` at `crates/tessera-cli-server-validation/tests/validation/tools/project.rs:41:0` (test), `crates/tessera-tools/tests/tools/project.rs::edge` at `crates/tessera-tools/tests/tools/project.rs:41:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 657. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (54 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/project.rs::file` at `crates/tessera-cli-server-validation/tests/validation/tools/project.rs:54:0` (test), `crates/tessera-tools/tests/tools/project.rs::file` at `crates/tessera-tools/tests/tools/project.rs:54:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 658. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (135 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/project.rs::node` at `crates/tessera-cli-server-validation/tests/validation/tools/project.rs:14:0` (test), `crates/tessera-tools/tests/tools/project.rs::node` at `crates/tessera-tools/tests/tools/project.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 659. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (105 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/search_index.rs::sym` at `crates/tessera-cli-server-validation/tests/validation/tools/search_index.rs:14:0` (test), `crates/tessera-tools/tests/tools/search_index.rs::sym` at `crates/tessera-tools/tests/tools/search_index.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 660. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (42 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/search_index.rs::write` at `crates/tessera-cli-server-validation/tests/validation/tools/search_index.rs:75:0` (test), `crates/tessera-tools/tests/tools/search_index.rs::write` at `crates/tessera-tools/tests/tools/search_index.rs:118:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 661. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (34 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/tool_explore_calls.rs::answer_text` at `crates/tessera-cli-server-validation/tests/validation/tools/tool_explore_calls.rs:37:0` (test), `crates/tessera-tools/tests/tools/tool_explore_calls.rs::answer_text` at `crates/tessera-tools/tests/tools/tool_explore_calls.rs:37:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 662. duplicate · crates/tessera-cli-server-validation · weight 2

Identical test-setup bodies after normalization (142 tokens). `crates/tessera-cli-server-validation/tests/validation/tools/tool_explore_calls.rs::focused_call` at `crates/tessera-cli-server-validation/tests/validation/tools/tool_explore_calls.rs:14:0` (test), `crates/tessera-tools/tests/tools/tool_explore_calls.rs::focused_call` at `crates/tessera-tools/tests/tools/tool_explore_calls.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 663. duplicate · crates/tessera-parity · weight 2

Identical test-setup bodies after normalization (35 tokens). `crates/tessera-parity/tests/parity/cleanup/snapshot_assoc_run.rs::AssocRun::get` at `crates/tessera-parity/tests/parity/cleanup/snapshot_assoc_run.rs:16:4` (test), `crates/tessera-parity/tests/parity/cleanup/snapshot_reval_run.rs::RevalRun::get` at `crates/tessera-parity/tests/parity/cleanup/snapshot_reval_run.rs:17:4` (test), `crates/tessera-parity/tests/parity/cleanup/stop_poll_tests.rs::PollRun::get` at `crates/tessera-parity/tests/parity/cleanup/stop_poll_tests.rs:28:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 664. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (114 tokens). `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::edges` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:83:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::edges` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:80:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 665. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (78 tokens). `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::from_json` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:21:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::from_json` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:18:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 666. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (102 tokens). `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::module_imports` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:118:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::module_imports` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:115:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 667. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (209 tokens). `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs::Indexed::new` at `crates/tessera-resolve/tests/resolve/promoted_rits/fixture.rs:31:4` (test), `crates/tessera/tests/resolve/promoted_rits/fixture.rs::Indexed::new` at `crates/tessera/tests/resolve/promoted_rits/fixture.rs:28:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 668. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (45 tokens). `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::at` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:232:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::at` at `crates/tessera/tests/resolve/support/synth_index.rs:232:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 669. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (474 tokens). `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::build` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:94:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::build` at `crates/tessera/tests/resolve/support/synth_index.rs:94:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 670. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (72 tokens). `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::node` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:206:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::node` at `crates/tessera/tests/resolve/support/synth_index.rs:206:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 671. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (75 tokens). `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::nodes_named` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:219:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::nodes_named` at `crates/tessera/tests/resolve/support/synth_index.rs:219:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 672. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (39 tokens). `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::pairs` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:240:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::pairs` at `crates/tessera/tests/resolve/support/synth_index.rs:240:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 673. duplicate · crates/tessera-resolve · weight 2

Identical test-setup bodies after normalization (63 tokens). `crates/tessera-resolve/tests/resolve/support/synth_index.rs::SynthIndex::with_frameworks` at `crates/tessera-resolve/tests/resolve/support/synth_index.rs:86:4` (test), `crates/tessera/tests/resolve/support/synth_index.rs::SynthIndex::with_frameworks` at `crates/tessera/tests/resolve/support/synth_index.rs:86:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 674. duplicate · crates/tessera-sync · weight 2

Identical test-setup bodies after normalization (61 tokens). `crates/tessera-sync/tests/sync/index_status_writes.rs::build` at `crates/tessera-sync/tests/sync/index_status_writes.rs:23:0` (test), `crates/tessera-sync/tests/sync/sync_engine.rs::build` at `crates/tessera-sync/tests/sync/sync_engine.rs:59:0` (test), `crates/tessera-sync/tests/sync/sync_heal.rs::build` at `crates/tessera-sync/tests/sync/sync_heal.rs:31:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 675. duplicate · crates/tessera-sync · weight 2

Identical test-setup bodies after normalization (77 tokens). `crates/tessera-sync/tests/sync/overlay_engine.rs::land` at `crates/tessera-sync/tests/sync/overlay_engine.rs:44:0` (test), `crates/tessera-sync/tests/sync/overlay_wire.rs::land` at `crates/tessera-sync/tests/sync/overlay_wire.rs:117:0` (test), `crates/tessera-sync/tests/sync/zit_overlay_status.rs::land` at `crates/tessera-sync/tests/sync/zit_overlay_status.rs:41:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 676. duplicate · crates/tessera-sync · weight 2

Identical test-setup bodies after normalization (94 tokens). `crates/tessera-sync/tests/sync/support.rs::watch` at `crates/tessera-sync/tests/sync/support.rs:78:0` (test), `crates/watcher-runtime/tests/validation/support.rs::watch` at `crates/watcher-runtime/tests/validation/support.rs:48:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 677. duplicate · crates/tessera-tools · weight 2

Identical test-setup bodies after normalization (46 tokens). `crates/tessera-tools/tests/tools/tool_grep.rs::text` at `crates/tessera-tools/tests/tools/tool_grep.rs:47:0` (test), `crates/tool-symbol/tests/tool_symbol/xiu_session.rs::text` at `crates/tool-symbol/tests/tool_symbol/xiu_session.rs:25:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 678. duplicate · crates/tessera-tools · weight 2

Identical test-setup bodies after normalization (36 tokens). `crates/tessera-tools/tests/tools/tool_orphans_check_index_currency.rs::changed` at `crates/tessera-tools/tests/tools/tool_orphans_check_index_currency.rs:21:4` (test), `crates/tool-orphans-freshness/tests/cases/unsynced_files.rs::file` at `crates/tool-orphans-freshness/tests/cases/unsynced_files.rs:4:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 679. duplicate · crates/tool-blast-handler · weight 2

Identical test-setup bodies after normalization (34 tokens). `crates/tool-blast-handler/tests/contracts/reports.rs::hit` at `crates/tool-blast-handler/tests/contracts/reports.rs:20:0` (test), `crates/tool-blast-render/tests/contracts/test_support.rs::hit` at `crates/tool-blast-render/tests/contracts/test_support.rs:31:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 680. duplicate · crates/tool-blast-handler · weight 2

Identical test-setup bodies after normalization (79 tokens). `crates/tool-blast-handler/tests/contracts/reports.rs::module` at `crates/tool-blast-handler/tests/contracts/reports.rs:28:0` (test), `crates/tool-blast-render/tests/contracts/test_support.rs::module` at `crates/tool-blast-render/tests/contracts/test_support.rs:39:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 681. duplicate · crates/tool-blast-handler · weight 2

Identical test-setup bodies after normalization (81 tokens). `crates/tool-blast-handler/tests/contracts/reports.rs::report` at `crates/tool-blast-handler/tests/contracts/reports.rs:4:0` (test), `crates/tool-blast-render/tests/contracts/test_support.rs::report` at `crates/tool-blast-render/tests/contracts/test_support.rs:15:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 682. duplicate · crates/tool-grep-handler · weight 2

Identical test-setup bodies after normalization (199 tokens). `crates/tool-grep-handler/tests/contracts/fresh.rs::rit_tool_fresh_route_session_syncs_index_root` at `crates/tool-grep-handler/tests/contracts/fresh.rs:34:4` (test), `crates/tool-suspects-handler/tests/contracts/suspects_tool_call.rs::rit_tool_fresh_route_session_syncs_index_root` at `crates/tool-suspects-handler/tests/contracts/suspects_tool_call.rs:49:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 683. duplicate · crates/tool-parse-check-paths · weight 2

Identical test-setup bodies after normalization (76 tokens). `crates/tool-parse-check-paths/tests/contracts/missing_imports.rs::assert_stale` at `crates/tool-parse-check-paths/tests/contracts/missing_imports.rs:5:0` (test), `crates/tool-parse-check-paths/tests/contracts/xiu_imports.rs::assert_stale` at `crates/tool-parse-check-paths/tests/contracts/xiu_imports.rs:62:0` (test), `crates/tool-parse-check-paths/tests/contracts/xiu_module_path.rs::assert_stale` at `crates/tool-parse-check-paths/tests/contracts/xiu_module_path.rs:11:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 684. duplicate · crates/tool-support-answers · weight 2

Identical test-setup bodies after normalization (33 tokens). `crates/tool-support-answers/tests/cases/one_state_text_with_folder.rs::state` at `crates/tool-support-answers/tests/cases/one_state_text_with_folder.rs:7:0` (test), `crates/tool-support-state/tests/cases/unsettled_text.rs::state` at `crates/tool-support-state/tests/cases/unsettled_text.rs:5:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 685. duplicate · crates/tool-support-project · weight 2

Identical test-setup bodies after normalization (34 tokens). `crates/tool-support-project/tests/cases/indexed_project_context_search_nodes_ranking.rs::score_of` at `crates/tool-support-project/tests/cases/indexed_project_context_search_nodes_ranking.rs:32:0` (test), `crates/tool-support-project/tests/cases/indexed_project_search_nodes.rs::score_of` at `crates/tool-support-project/tests/cases/indexed_project_search_nodes.rs:80:0` (test), `crates/tool-support-project/tests/cases/indexed_project_search_nodes_js_limit_ranking.rs::score_of` at `crates/tool-support-project/tests/cases/indexed_project_search_nodes_js_limit_ranking.rs:35:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 686. duplicate · crates/tool-support-project · weight 2

Identical test-setup bodies after normalization (97 tokens). `crates/tool-support-project/tests/cases/indexed_project_context_search_nodes_ranking.rs::write_config` at `crates/tool-support-project/tests/cases/indexed_project_context_search_nodes_ranking.rs:24:0` (test), `crates/tool-support-project/tests/cases/indexed_project_deprioritized_paths.rs::write_config` at `crates/tool-support-project/tests/cases/indexed_project_deprioritized_paths.rs:34:0` (test), `crates/tool-support-project/tests/cases/indexed_project_search_nodes.rs::write_config` at `crates/tool-support-project/tests/cases/indexed_project_search_nodes.rs:72:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 687. duplicate · crates/cli-botlink-transport · weight 1

Identical test-setup bodies after normalization (44 tokens). `crates/cli-botlink-transport/tests/cases/connect_bot_transport_tests.rs::names` at `crates/cli-botlink-transport/tests/cases/connect_bot_transport_tests.rs:13:0` (test), `crates/cli-botlink-transport/tests/cases/connect_http_transport_tests.rs::names` at `crates/cli-botlink-transport/tests/cases/connect_http_transport_tests.rs:13:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 688. duplicate · crates/cli-host-server · weight 1

Identical test-setup bodies after normalization (26 tokens). `crates/cli-host-server/tests/cases/builder_command_tests.rs::env_for` at `crates/cli-host-server/tests/cases/builder_command_tests.rs:8:0` (test), `crates/cli-host-server/tests/cases/daemon_command_tests.rs::env_for` at `crates/cli-host-server/tests/cases/daemon_command_tests.rs:23:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 689. duplicate · crates/cli-nav-render · weight 1

Identical test-setup bodies after normalization (28 tokens). `crates/cli-nav-render/tests/cases/graph_json_tests.rs::edge` at `crates/cli-nav-render/tests/cases/graph_json_tests.rs:19:0` (test), `crates/cli-nav-render/tests/cases/print_graph_text_tests.rs::edge` at `crates/cli-nav-render/tests/cases/print_graph_text_tests.rs:19:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 690. duplicate · crates/cli-nav-snapshot · weight 1

Identical test-setup bodies after normalization (44 tokens). `crates/cli-nav-snapshot/tests/cases/format_checkpoint_json_tests.rs::clean` at `crates/cli-nav-snapshot/tests/cases/format_checkpoint_json_tests.rs:5:0` (test), `crates/cli-nav-snapshot/tests/cases/print_checkpoint_tests.rs::fresh` at `crates/cli-nav-snapshot/tests/cases/print_checkpoint_tests.rs:10:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 691. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (34 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::Widget::clone_self` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:85:4` (test), `crates/extract/tests/extract/fixtures/torture.rs::Widget::clone_self` at `crates/extract/tests/extract/fixtures/torture.rs:85:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 692. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (45 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::Widget::via_field` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:77:4` (test), `crates/extract/tests/extract/fixtures/torture.rs::Widget::via_field` at `crates/extract/tests/extract/fixtures/torture.rs:77:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 693. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (150 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::caller` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:226:0` (test), `crates/extract/tests/extract/fixtures/torture.rs::caller` at `crates/extract/tests/extract/fixtures/torture.rs:226:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 694. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (25 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::fetch_data` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:210:0` (test), `crates/extract/tests/extract/fixtures/torture.rs::fetch_data` at `crates/extract/tests/extract/fixtures/torture.rs:210:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 695. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (39 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::mount` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:296:0` (test), `crates/extract/tests/extract/fixtures/torture.rs::mount` at `crates/extract/tests/extract/fixtures/torture.rs:296:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 696. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (133 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::turbofish_calls` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:321:0` (test), `crates/extract/tests/extract/fixtures/torture.rs::turbofish_calls` at `crates/extract/tests/extract/fixtures/torture.rs:321:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 697. duplicate · crates/extract · weight 1

Identical test-setup bodies after normalization (60 tokens). `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs::wiring` at `crates/extract/tests/extract/fixtures/defer_fallback/torture.rs:263:0` (test), `crates/extract/tests/extract/fixtures/torture.rs::wiring` at `crates/extract/tests/extract/fixtures/torture.rs:263:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 698. duplicate · crates/extract-recovery · weight 1

Identical test-setup bodies after normalization (88 tokens). `crates/extract-recovery/tests/contracts/dart.rs::span` at `crates/extract-recovery/tests/contracts/dart.rs:22:4` (test), `crates/extract-recovery/tests/contracts/kotlin.rs::span` at `crates/extract-recovery/tests/contracts/kotlin.rs:22:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 699. duplicate · crates/resolve-base-resolver · weight 1

Identical test-setup bodies after normalization (25 tokens). `crates/resolve-base-resolver/tests/cases/find_exported_symbol.rs::want` at `crates/resolve-base-resolver/tests/cases/find_exported_symbol.rs:13:0` (test), `crates/resolve-base-resolver/tests/cases/follow_re_exports.rs::named` at `crates/resolve-base-resolver/tests/cases/follow_re_exports.rs:29:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 700. duplicate · crates/resolve-cpp-using · weight 1

Identical test-setup bodies after normalization (28 tokens). `crates/resolve-cpp-using/tests/headers.rs::answer` at `crates/resolve-cpp-using/tests/headers.rs:36:0` (test), `crates/resolve-cpp-using/tests/scope.rs::answer` at `crates/resolve-cpp-using/tests/scope.rs:36:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 701. duplicate · crates/resolve-cpp-using · weight 1

Identical test-setup bodies after normalization (120 tokens). `crates/resolve-cpp-using/tests/headers.rs::route` at `crates/resolve-cpp-using/tests/headers.rs:20:0` (test), `crates/resolve-cpp-using/tests/scope.rs::route` at `crates/resolve-cpp-using/tests/scope.rs:20:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 702. duplicate · crates/resolve-driver · weight 1

Identical test-setup bodies after normalization (75 tokens). `crates/resolve-driver/tests/resolve_all.rs::graph` at `crates/resolve-driver/tests/resolve_all.rs:22:0` (test), `crates/resolve-driver/tests/resolve_all_with_progress.rs::graph` at `crates/resolve-driver/tests/resolve_all_with_progress.rs:24:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 703. duplicate · crates/resolve-driver · weight 1

Identical test-setup bodies after normalization (51 tokens). `crates/resolve-driver/tests/resolve_all.rs::reference` at `crates/resolve-driver/tests/resolve_all.rs:8:0` (test), `crates/resolve-driver/tests/resolve_all_with_progress.rs::reference` at `crates/resolve-driver/tests/resolve_all_with_progress.rs:10:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 704. duplicate · crates/resolve-gates · weight 1

Identical test-setup bodies after normalization (61 tokens). `crates/resolve-gates/tests/metadata.rs::edge_of` at `crates/resolve-gates/tests/metadata.rs:25:0` (test), `crates/resolve-gates/tests/promotions.rs::edge_of` at `crates/resolve-gates/tests/promotions.rs:25:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 705. duplicate · crates/resolve-gates · weight 1

Identical test-setup bodies after normalization (156 tokens). `crates/resolve-gates/tests/metadata.rs::kinds` at `crates/resolve-gates/tests/metadata.rs:10:0` (test), `crates/resolve-gates/tests/promotions.rs::kinds` at `crates/resolve-gates/tests/promotions.rs:10:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 706. duplicate · crates/resolve-jsx-tags · weight 1

Identical test-setup bodies after normalization (65 tokens). `crates/resolve-jsx-tags/tests/parents.rs::Fixture::add` at `crates/resolve-jsx-tags/tests/parents.rs:35:4` (test), `crates/resolve-jsx-tags/tests/render.rs::Fixture::add` at `crates/resolve-jsx-tags/tests/render.rs:35:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 707. duplicate · crates/resolve-jsx-tags · weight 1

Identical test-setup bodies after normalization (51 tokens). `crates/resolve-jsx-tags/tests/parents.rs::Fixture::file` at `crates/resolve-jsx-tags/tests/parents.rs:30:4` (test), `crates/resolve-jsx-tags/tests/render.rs::Fixture::file` at `crates/resolve-jsx-tags/tests/render.rs:30:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 708. duplicate · crates/resolve-jsx-tags · weight 1

Identical test-setup bodies after normalization (43 tokens). `crates/resolve-jsx-tags/tests/parents.rs::add_default` at `crates/resolve-jsx-tags/tests/parents.rs:24:0` (test), `crates/resolve-jsx-tags/tests/render.rs::add_default` at `crates/resolve-jsx-tags/tests/render.rs:24:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 709. duplicate · crates/resolve-jsx-tags · weight 1

Identical test-setup bodies after normalization (116 tokens). `crates/resolve-jsx-tags/tests/parents.rs::edge` at `crates/resolve-jsx-tags/tests/parents.rs:14:0` (test), `crates/resolve-jsx-tags/tests/render.rs::edge` at `crates/resolve-jsx-tags/tests/render.rs:14:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 710. duplicate · crates/resolve-rust-receivers · weight 1

Identical test-setup bodies after normalization (30 tokens). `crates/resolve-rust-receivers/tests/receiver.rs::target_of` at `crates/resolve-rust-receivers/tests/receiver.rs:16:0` (test), `crates/resolve-rust-receivers/tests/trait_methods.rs::target_of` at `crates/resolve-rust-receivers/tests/trait_methods.rs:18:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 711. duplicate · crates/resolve-swift-calls · weight 1

Identical test-setup bodies after normalization (25 tokens). `crates/resolve-swift-calls/tests/resolve_swift_type_call.rs::call` at `crates/resolve-swift-calls/tests/resolve_swift_type_call.rs:25:0` (test), `crates/resolve-swift-calls/tests/swift_unresolved_type_member_edges.rs::call` at `crates/resolve-swift-calls/tests/swift_unresolved_type_member_edges.rs:18:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 712. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (42 tokens). `crates/tessera-parity/tests/parity/build_parity_outcome_tests.rs::set` at `crates/tessera-parity/tests/parity/build_parity_outcome_tests.rs:10:0` (test), `crates/tessera-parity/tests/parity/unit/build_parity_outcome_core_tests.rs::set` at `crates/tessera-parity/tests/parity/unit/build_parity_outcome_core_tests.rs:7:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 713. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (45 tokens). `crates/tessera-parity/tests/parity/cleanup/guard_observation_tests.rs::bounded` at `crates/tessera-parity/tests/parity/cleanup/guard_observation_tests.rs:60:0` (test), `crates/tessera-parity/tests/parity/cleanup/guard_output_tests.rs::bounded` at `crates/tessera-parity/tests/parity/cleanup/guard_output_tests.rs:24:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 714. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (37 tokens). `crates/tessera-parity/tests/parity/cleanup/guard_output_tests.rs::start` at `crates/tessera-parity/tests/parity/cleanup/guard_output_tests.rs:308:0` (test), `crates/tessera-parity/tests/parity/cleanup/guard_teardown_lock_tests.rs::start` at `crates/tessera-parity/tests/parity/cleanup/guard_teardown_lock_tests.rs:70:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 715. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (74 tokens). `crates/tessera-parity/tests/parity/json_core_entries.rs::collect` at `crates/tessera-parity/tests/parity/json_core_entries.rs:18:0` (test), `crates/tessera-parity/tests/parity/scorecard/json_returned_entries.rs::collect` at `crates/tessera-parity/tests/parity/scorecard/json_returned_entries.rs:17:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 716. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (38 tokens). `crates/tessera-parity/tests/parity/unit/done/render_assertions_tests.rs::assertion` at `crates/tessera-parity/tests/parity/unit/done/render_assertions_tests.rs:3:0` (test), `crates/tessera-parity/tests/parity/unit/done/vcs/judge_git_calls_tests.rs::assertion` at `crates/tessera-parity/tests/parity/unit/done/vcs/judge_git_calls_tests.rs:8:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 717. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (52 tokens). `crates/tessera-parity/tests/parity/unit/done/vcs/judge_git_calls_tests.rs::call` at `crates/tessera-parity/tests/parity/unit/done/vcs/judge_git_calls_tests.rs:4:0` (test), `crates/tessera-parity/tests/parity/unit/done/vcs/read_git_trace_tests.rs::call` at `crates/tessera-parity/tests/parity/unit/done/vcs/read_git_trace_tests.rs:3:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 718. duplicate · crates/tessera-parity · weight 1

Identical test-setup bodies after normalization (26 tokens). `crates/tessera-parity/tests/parity/unit/scorecard_json_returned_entries_tests.rs::entry` at `crates/tessera-parity/tests/parity/unit/scorecard_json_returned_entries_tests.rs:5:0` (test), `crates/tessera-parity/tests/parity/unit/scorecard_text_returned_entries_tests.rs::entry` at `crates/tessera-parity/tests/parity/unit/scorecard_text_returned_entries_tests.rs:4:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 719. duplicate · crates/tessera-resolve · weight 1

Identical test-setup bodies after normalization (49 tokens). `crates/tessera-resolve/tests/resolve/cfml_indexed.rs::project` at `crates/tessera-resolve/tests/resolve/cfml_indexed.rs:53:0` (test), `crates/tessera-resolve/tests/resolve/cfml_receivers.rs::project` at `crates/tessera-resolve/tests/resolve/cfml_receivers.rs:31:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 720. duplicate · crates/tessera-resolve · weight 1

Identical test-setup bodies after normalization (42 tokens). `crates/tessera-resolve/tests/resolve/kotlin_receivers.rs::calls` at `crates/tessera-resolve/tests/resolve/kotlin_receivers.rs:179:0` (test), `crates/tessera-resolve/tests/resolve/scala_receivers.rs::calls` at `crates/tessera-resolve/tests/resolve/scala_receivers.rs:96:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 721. duplicate · crates/tessera-resolve · weight 1

Identical test-setup bodies after normalization (27 tokens). `crates/tessera-resolve/tests/resolve/kotlin_receivers.rs::edge` at `crates/tessera-resolve/tests/resolve/kotlin_receivers.rs:213:0` (test), `crates/tessera-resolve/tests/resolve/ruby_receivers.rs::edge` at `crates/tessera-resolve/tests/resolve/ruby_receivers.rs:146:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 722. duplicate · crates/tessera-resolve · weight 1

Identical test-setup bodies after normalization (36 tokens). `crates/tessera-resolve/tests/resolve/kotlin_receivers.rs::target_lines` at `crates/tessera-resolve/tests/resolve/kotlin_receivers.rs:184:0` (test), `crates/tessera-resolve/tests/resolve/scala_receivers.rs::target_lines` at `crates/tessera-resolve/tests/resolve/scala_receivers.rs:101:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 723. duplicate · crates/tessera-resolve · weight 1

Identical test-setup bodies after normalization (93 tokens). `crates/tessera-resolve/tests/resolve/rust_receiver_readers.rs::unresolved` at `crates/tessera-resolve/tests/resolve/rust_receiver_readers.rs:43:0` (test), `crates/tessera-resolve/tests/resolve/type_receiver_kinds.rs::unresolved` at `crates/tessera-resolve/tests/resolve/type_receiver_kinds.rs:12:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 724. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (89 tokens). `crates/tessera-sync/tests/sync/build_stamp.rs::row` at `crates/tessera-sync/tests/sync/build_stamp.rs:37:0` (test), `crates/tessera-sync/tests/sync/index_status_writes.rs::row` at `crates/tessera-sync/tests/sync/index_status_writes.rs:30:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 725. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (40 tokens). `crates/tessera-sync/tests/sync/builder_index_requests.rs::client` at `crates/tessera-sync/tests/sync/builder_index_requests.rs:21:0` (test), `crates/tessera-sync/tests/sync/builder_progress.rs::client` at `crates/tessera-sync/tests/sync/builder_progress.rs:13:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 726. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (35 tokens). `crates/tessera-sync/tests/sync/builder_index_requests.rs::hold` at `crates/tessera-sync/tests/sync/builder_index_requests.rs:27:0` (test), `crates/tessera-sync/tests/sync/builder_sync_paths.rs::held` at `crates/tessera-sync/tests/sync/builder_sync_paths.rs:30:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 727. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (62 tokens). `crates/tessera-sync/tests/sync/overlay_engine.rs::build` at `crates/tessera-sync/tests/sync/overlay_engine.rs:37:0` (test), `crates/tessera-sync/tests/sync/zit_overlay_status.rs::build` at `crates/tessera-sync/tests/sync/zit_overlay_status.rs:34:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 728. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (33 tokens). `crates/tessera-sync/tests/sync/overlay_engine.rs::options` at `crates/tessera-sync/tests/sync/overlay_engine.rs:23:0` (test), `crates/tessera-sync/tests/sync/zit_overlay_status.rs::options` at `crates/tessera-sync/tests/sync/zit_overlay_status.rs:20:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 729. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (78 tokens). `crates/tessera-sync/tests/sync/overlay_engine.rs::repository` at `crates/tessera-sync/tests/sync/overlay_engine.rs:27:0` (test), `crates/tessera-sync/tests/sync/zit_overlay_status.rs::repository` at `crates/tessera-sync/tests/sync/zit_overlay_status.rs:24:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 730. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (70 tokens). `crates/tessera-sync/tests/sync/scope_digest_catch_up.rs::answers` at `crates/tessera-sync/tests/sync/scope_digest_catch_up.rs:43:0` (test), `crates/tessera-sync/tests/sync/seed_catch_up_fold.rs::answers` at `crates/tessera-sync/tests/sync/seed_catch_up_fold.rs:80:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 731. duplicate · crates/tessera-sync · weight 1

Identical test-setup bodies after normalization (173 tokens). `crates/tessera-sync/tests/sync/sync_synthesis.rs::synthesized` at `crates/tessera-sync/tests/sync/sync_synthesis.rs:21:0` (test), `crates/tessera-sync/tests/sync/sync_synthesis_flag.rs::synthesized` at `crates/tessera-sync/tests/sync/sync_synthesis_flag.rs:42:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 732. duplicate · crates/tessera-tools · weight 1

Identical test-setup bodies after normalization (37 tokens). `crates/tessera-tools/tests/tools/search_raw_kind.rs::ranked` at `crates/tessera-tools/tests/tools/search_raw_kind.rs:20:0` (test), `crates/tessera-tools/tests/tools/tool_support_indexed_project_search_nodes_js_limit_raw_kind.rs::ranked` at `crates/tessera-tools/tests/tools/tool_support_indexed_project_search_nodes_js_limit_raw_kind.rs:31:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 733. duplicate · crates/tessera-tools · weight 1

Identical test-setup bodies after normalization (198 tokens). `crates/tessera-tools/tests/tools/tool_explore_branch_switch.rs::CheckoutSync::sync_now` at `crates/tessera-tools/tests/tools/tool_explore_branch_switch.rs:43:4` (test), `crates/tessera-tools/tests/tools/tool_source_branch_switch.rs::CheckoutSync::sync_now` at `crates/tessera-tools/tests/tools/tool_source_branch_switch.rs:31:4` (test).

Keep one copy in the lowest unit that covers every caller.

## 734. duplicate · crates/tessera-tools · weight 1

Identical test-setup bodies after normalization (39 tokens). `crates/tessera-tools/tests/tools/tool_support_indexed_project_explore_miss_diagnostics.rs::with_text` at `crates/tessera-tools/tests/tools/tool_support_indexed_project_explore_miss_diagnostics.rs:7:0` (test), `crates/tessera-tools/tests/tools/tool_support_indexed_project_unseen_explore_names.rs::with_text` at `crates/tessera-tools/tests/tools/tool_support_indexed_project_unseen_explore_names.rs:7:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 735. duplicate · crates/tool-parse-check-paths · weight 1

Identical test-setup bodies after normalization (52 tokens). `crates/tool-parse-check-paths/tests/contracts/missing_imports.rs::assert_unsupported` at `crates/tool-parse-check-paths/tests/contracts/missing_imports.rs:18:0` (test), `crates/tool-parse-check-paths/tests/contracts/unsupported_imports.rs::assert_unsupported` at `crates/tool-parse-check-paths/tests/contracts/unsupported_imports.rs:6:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 736. duplicate · crates/tool-support-answers · weight 1

Identical test-setup bodies after normalization (32 tokens). `crates/tool-support-answers/tests/cases/one_state_json.rs::answer` at `crates/tool-support-answers/tests/cases/one_state_json.rs:17:0` (test), `crates/tool-support-answers/tests/cases/one_state_text.rs::answer` at `crates/tool-support-answers/tests/cases/one_state_text.rs:17:0` (test).

Keep one copy in the lowest unit that covers every caller.

## 737. duplicate · crates/tool-support-answers · weight 1

Identical test-setup bodies after normalization (29 tokens). `crates/tool-support-answers/tests/cases/one_state_json.rs::state` at `crates/tool-support-answers/tests/cases/one_state_json.rs:8:0` (test), `crates/tool-support-answers/tests/cases/one_state_text.rs::state` at `crates/tool-support-answers/tests/cases/one_state_text.rs:8:0` (test).

Keep one copy in the lowest unit that covers every caller.
