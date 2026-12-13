//! Shared MCP tool support.
//!
//! `project` is the open project a tool answers from; `handlers` provide shared tool answers, and
//! `file_symbol_nodes` (from `handlers::node`) is re-exported at the root;
//! `registry` supports tool registration; `text` holds shared orderings and formats;
//! `queries_shared` holds the candidate-edge predicate, the diff source blast is to share with orphans and its
//! types, the blast walk's store queries, `TEST_PATH` and `BlastNode`; `checkpoint` holds the answer checkpoint and
//! its footer; `folder` tells a partial folder (a sparse working copy) and holds the texts that say so;
//! `text_search` is grep's in-process search of the indexed files, kept here so orphans can share it;
//! `completeness` judges whether a callers, impact or orphans answer may be missing edges, and prints it;
//! `tokens_saved` counts the tokens-saved estimate of an answer that replaces reading and puts its line or JSON
//! `saved` object on the answer.

pub mod checkpoint {
    pub use tool_support_checkpoint::{
        append_checkpoint_footer, checkpoint_of_wait, format_checkpoint_text, fresh_asked, fresh_checkpoint,
        measure_pending, read_checkpoint, resolve_fresh_timeout_ms, wait_for_fresh,
        with_answer_checkpoint_properties, AnswerCheckpoint, Dirty, FreshWait, READ_ONLY_SYNC_ERROR,
    };
}
pub mod completeness {
    pub use tool_support_completeness::{
        callers_completeness, completeness, completeness_json, completeness_line, completeness_reason,
        dispatch_reachable, nodes_completeness, not_found_completeness, reason_details, reason_kind, unheld_paths,
        Completeness, CompletenessReason, ReasonKind,
    };
    pub use tool_support_folder::{
        not_indexed_counts, size_exceeded_not_indexed_count, stored_not_indexed_counts, NotIndexedCounts,
    };
    pub use tool_support_state::{
        index_state_json, index_state_line, stale_block, stale_file_lines, stale_files, state_completeness,
        unsettled_completeness, unsettled_json, unsettled_state_completeness, unsettled_text, used_records,
    };
}
pub mod folder {
    pub use tool_support_folder::{
        append_partial_index_sign, is_outside_folder, is_partial_folder, is_partial_index, outside_folder_text,
        unheld_path_counts, PARTIAL_INDEX_SIGN,
    };
}
pub mod handlers {
    pub use tool_support_answers::{
        answer_in_one_state, answer_json_in_one_state, answer_json_in_one_state_caught_up,
        answer_json_in_one_state_with_folder, answer_json_judged_in_one_state, answer_judged_in_one_state,
        folder_move, one_state_answer, one_state_json, one_state_json_with_folder, one_state_text,
        one_state_text_with_folder, read_caught_up, read_moved_caught_up, stale_layer_answer, stale_layer_read,
        stale_with_moved, OneStateAnswer,
    };
    #[cfg(feature = "test-support")]
    pub use tool_support_arguments::test_graph;
    pub use tool_support_arguments::{
        clamped_number, error_result, format_refusal, js_number, open_failure_guidance, project_path_property,
        read_only_annotations, required_string, tool_failure, OPEN_FAILURE_GUIDANCE,
    };
    pub mod focus {
        pub use tool_support_focus::{
            focus_prefixes_of_call, in_focus, nothing_in_focus_text, scope_property, split_by_focus,
            SESSION_FOCUS_ARG,
        };
    }
    pub mod node {
        pub use tool_support_lookup::{file_symbol_nodes, is_config_language, is_config_leaf_node};
    }
    pub mod symbols {
        pub use tool_support_lookup::{
            file_filter_note, file_miss_note_text, find_all_symbols, find_symbol_matches, unlinked_callers_note,
            unlinked_names_note, unlinked_reference_sites, SymbolMatches,
        };
        pub use tool_support_symbols::{
            definition_heading, edge_label, format_node_list, line_suffix, neighbour_answer,
            neighbour_answer_noting, node_list_line, NeighbourSide,
        };
    }
    pub mod xiu {
        pub use tool_support_revision::{
            bytes_hash, catch_up, folder_moved_files, folder_revision_moved, is_stale, moved_files, revision_move,
            revision_moved, RevisionMove,
        };
        pub use tool_support_xiu::{
            answer_of, behind, byte_range, candidates_json, file_stale, files_json, id_file, indexes_path,
            lookup_target, not_found, root_relative, symbol_answer, symbol_answer_of, symbol_id, symbol_lookup,
            symbols_in_answer, SymbolAnswer, SymbolId, SymbolsInAnswer, NOT_INDEXED,
        };
    }
}
pub mod project {
    #[cfg(feature = "test-support")]
    pub use tool_support_project::test_project;
    pub use tool_support_project::{
        open_indexed_project, open_indexed_project_in, open_indexed_project_over, open_indexed_project_over_in,
        stat_index, with_indexed_project, IndexStat, IndexedProject, SegmentMatch,
    };
}
pub mod queries_shared {
    pub use tool_support_diff::{
        apply_hunks, changed_files, ref_exists, ChangeStatus, ChangedFile, ChangedSet, Hunk, HunkLine, HunkShape,
        LineRange,
    };
    pub use tool_support_edges::{
        confidence_json, edge_confidence, edge_marks_json, edge_marks_text, is_candidate_edge, mark_edge,
        store_over, BlastNode, BlastStore, BlastStoreOver, EdgeMarks, IncomingEdge, DECLARED_INSTANCE_CONFIDENCE,
        SUSPECT_CONFIDENCE_CUTOFF, TEST_PATH,
    };
}
pub mod registry {
    #[cfg(feature = "test-support")]
    pub use tool_support_registry::index_root_fixture_tests;
    pub use tool_support_registry::{
        admit_call_root, call_data_folder, not_indexed_text, project_answer, project_tool, refuse_path_argument,
        refuse_sensitive_path, ProjectAnswer, ProjectTool,
    };
}
pub mod text {
    pub use tool_support_text::{
        follow_up_name, megabytes_fixed_two, number_source_lines, trim_js_whitespace, truncate_output,
    };
}
pub mod text_search {
    pub use tool_support_grep::{
        is_canonical_indexed_path, normalize_grep_prefix, search_index_text, search_stage, GrepOptions,
        GrepTruncated, RawSearchResult, DEFAULT_MAX_HITS,
    };
    pub use tool_support_hits::{CappedHits, GrepError, RawHit};
    pub use tool_support_pattern::js_pattern_error;
}
pub mod tokens_saved {
    pub use tool_support_savings::{
        answer_noting_in_one_state, count_tokens_saved, settled_files, with_tokens_saved, TokensSaved,
        TOKENS_SAVED_HELP,
    };
}
pub use handlers::node::file_symbol_nodes;
