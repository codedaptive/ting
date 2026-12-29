//! Integration tests of the tools over a real index: `StoreGraph` reads, in a temp folder, what the store's writer
//! wrote, and every read and graph algorithm gives what `InMemoryGraph` gives for the same rows (`store_parity`).
//! File import cycles are found over real indexes of the fork's cycle fixtures (`graph_file_cycles`). The search
//! sidecar is written and read over real files (`search_sidecar`). `search_nodes` runs over a real index and sidecar
//! (`search_rank`). `status` and `files` answer through the server's `Tool` over a repository
//! `index_repo` indexed
//! (`tool_status_files`), and so do `search`, `callers`, `callees` and
//! `impact` (`tool_nav`) and `node` (`tool_node`), over `indexed_repo`. Call-site answers and
//! trails are checked in `tool_call_sites`. A requested `checkpoint` footer ends answers measured on disk
//! (`tool_checkpoint`). Explore's segment seeds are capped over live names (`tool_context_segment_seeds`). A `fresh: true` call
//! syncs before it answers, through a session's `FreshSync` (`tool_fresh`). `explore`
//! is answered through the registered `Tool` over real indexes (`tool_explore`, with its `tool_explore_*` siblings),
//! including relationship uncertainty marks (`tool_edge_marks`), revision catch-up and
//! incomplete-index answers.
//! `tool_explore_session_*` drive explore through a real server `Session::handle_line`, with the session slot read
//! through a test probe `Tool` (`tool_explore_session_probe`) and built over `tool_explore_session_fixture`. The dedup
//! setting is chosen per call, in process (`tool_explore_session_activation`). `blast` answers
//! through its `Tool` over real git history and a real index (`tool_blast`, `tool_blast_focus`, over `blast_repo`),
//! and its diff and store seams are checked on their own (`blast_changed_files`, `blast_store_over`).
//! CLI-chosen roots replace tool index selection and skip the worktree notice, while `status` keeps its own
//! worktree warning (`tool_cli_index_root`). A tool call opens its root in the call's data folder
//! (`tool_answer_call_folder`).
//! Walk metadata adds passed-over code to `not-indexed` and data counts to JSON only; the topmost layer
//! holding each count wins (`tool_not_indexed_walk_counts`).
//! Xiu Part B and C answers over indexed Rust and Python fixtures (`xiu_references`, `xiu_reachable`, `xiu_orphaned_by`, `xiu_inline_check`).
//! A builder-published own-layer chain opens and answers across its layers (`zit_indexed_project_over_own_layer`).

mod blast_changed_files;
mod blast_repo;
mod blast_store_over;
mod checkpoint_dirty_hash;
mod deprioritize_config;
mod deprioritize_fixture;
mod fixture_slot_tests;
mod focus_prefixes;
mod graph_file_cycles;
mod index;
mod index_path;
mod indexed_project_concurrent_reads;
mod indexed_project_overlay;
mod indexed_project_pooled_reads;
mod indexed_repo;
mod partial_folder;
mod project;
mod project_tool_answer_call;
mod search_index;
mod search_rank;
mod search_sidecar;
mod search_stamp_check;
mod store_parity;
mod tool_answer_call_folder;
mod tool_blast;
mod tool_blast_focus;
mod tool_building_index_answers;
mod tool_call_sites;
mod tool_callers_json;
mod tool_checkpoint;
mod tool_cli_index_root;
mod tool_completeness;
mod tool_completeness_unresolved_names;
mod tool_context_segment_seeds;
mod tool_edge_marks;
mod tool_explore;
mod tool_explore_branch_switch;
mod tool_explore_budget;
mod tool_explore_calls;
mod tool_explore_capabilities;
mod tool_explore_dispatch;
mod tool_explore_errors;
mod tool_explore_focus;
mod tool_explore_repeat;
mod tool_explore_revision_moved;
mod tool_explore_session_activation;
mod tool_explore_session_bounds;
mod tool_explore_session_ceiling;
mod tool_explore_session_ceiling_fixture;
mod tool_explore_session_errors;
mod tool_explore_session_fixture;
mod tool_explore_session_helpers;
mod tool_explore_session_isolation;
mod tool_explore_session_overlap;
mod tool_explore_session_probe;
mod tool_explore_session_read;
mod tool_explore_session_repeat;
mod tool_explore_session_slot;
mod tool_explore_skeleton;
mod tool_explore_text;
mod tool_fresh;
mod tool_grep;
mod tool_grep_call_root;
mod tool_grep_in_degree;
mod tool_grep_root;
mod tool_grep_saved_for;
mod tool_incomplete_index_answers;
mod tool_index_root;
mod tool_index_state;
mod tool_impact_json;
mod tool_index_state_all;
mod tool_nav;
mod tool_nav_find_all_symbols_failure;
mod tool_nav_handle_callees;
mod tool_nav_handle_callers;
mod tool_nav_handle_files;
mod tool_nav_handle_impact;
mod tool_nav_impact_focus;
mod tool_nav_project_tool_call_with_answer;
mod tool_nav_rework;
mod tool_nav_search_hits;
mod tool_nav_unlinked_callers;
mod tool_node;
mod tool_node_container_outline;
mod tool_node_format_trail;
mod tool_node_handle_file_view;
mod tool_node_handle_node;
mod tool_node_handle_node_js_offset;
mod tool_node_is_file_stale_on_disk;
mod tool_node_render_node_section;
mod tool_node_stale_node_section;
mod tool_not_indexed_source_only;
mod tool_not_indexed_walk_counts;
mod tool_orphans_check_index_currency;
mod tool_orphans_completeness;
mod tool_orphans_decl;
mod tool_orphans_line_span;
mod tool_orphans_parse_rust;
mod tool_orphans_parse_swift;
mod tool_oversize_not_indexed;
mod tool_sensitive_path;
mod tool_source_branch_switch;
mod tool_stale_catch_up;
mod tokens_saved_session;
mod tool_tokens_saved_baseline;
mod tool_tokens_saved_json;
mod tool_tokens_saved_line;
mod tool_tokens_saved_noting;
mod tool_tokens_saved_record;
mod tool_tokens_saved_registry;
mod tool_status_changes;
mod tool_status_files;
mod tool_status_handle_status;
mod tool_status_handle_status_with_measure;
mod tool_support_find_all_symbols;
mod tool_support_find_symbol_matches;
mod tool_support_fresh_checkpoint;
mod tool_support_indexed_project_close;
mod tool_support_indexed_project_context_segment_seeds;
mod tool_support_indexed_project_explore_miss_diagnostics;
mod tool_support_indexed_project_graph;
mod tool_support_indexed_project_layer_view;
mod tool_support_indexed_project_lookup_failure;
mod tool_support_indexed_project_search_nodes_js_limit_raw_kind;
mod tool_support_indexed_project_search_nodes_usize_max;
mod tool_support_indexed_project_symbol_lookup;
mod tool_support_indexed_project_unseen_explore_names;
mod tool_support_neighbour_focus;
mod tool_support_neighbour_unlinked_cut;
mod tool_support_open_indexed_project;
mod tool_support_open_indexed_project_in;
mod tool_support_open_indexed_project_over;
mod tool_support_open_indexed_project_over_in;
mod tool_unsettled_folder_move;
mod xiu_inline_check;
mod xiu_reachable_workspace;
mod xiu_is_stale;
mod xiu_b_fixture;
mod xiu_references;
mod xiu_reachable;
mod xiu_orphaned_by;
mod zit_explore_flat_sparse_allocation;
mod zit_files_json;
mod zit_indexed_project_over_own_layer;
mod zit_layered_sparse_grep;
mod zit_shared_base_reader;
mod zit_sparse_judgement;
mod zit_two_graphs_one_folder;
