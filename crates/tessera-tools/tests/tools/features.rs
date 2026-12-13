//! One entry per tool feature. Each module supplies named rows or scenarios over a common fixture.
use super::*;

macro_rules! feature {
    ($name:ident: $($module:ident),+ $(,)?) => {
        feature!($name with 1: $($module),+);
    };
    ($name:ident with $workers:literal: $($module:ident),+ $(,)?) => {
        #[test]
        fn $name() {
            let mut cases = Cases::default();
            $($module::cases(&mut cases);)+
            cases.finish($workers);
        }
    };
}

#[test]
fn blast_answers() {
    blast_repo::without_jin(|cases| {
        tool_blast::cases(cases);
        tool_blast_focus::cases(cases);
        blast_changed_files::cases(cases);
        blast_store_over::cases(cases);
    });
}

#[test]
fn answer_metadata() {
    blast_repo::without_jin(tool_index_state_all::cases);
}

feature!(checkpoint: checkpoint_dirty_hash, tool_checkpoint, tool_fresh, tool_support_fresh_checkpoint);
feature!(graph: graph_file_cycles, store_parity);
feature!(overlay:
    indexed_project_overlay,
    tool_support_open_indexed_project_over,
    tool_support_open_indexed_project_over_in,
);
feature!(partial_folders with 4: partial_folder);
feature!(index_roots with 4:
    tool_answer_call_folder,
    tool_cli_index_root,
    tool_index_root,
    tool_grep_root,
    tool_support_open_indexed_project,
    tool_support_open_indexed_project_in,
    tool_support_indexed_project_close,
    tool_support_indexed_project_graph,
    focus_prefixes,
    tool_sensitive_path,
);
feature!(completeness with 4: tool_completeness, tool_incomplete_index_answers, tool_orphans_completeness);
feature!(not_indexed with 4: tool_not_indexed_source_only, tool_not_indexed_walk_counts, tool_oversize_not_indexed);
feature!(index_state: tool_index_state);
feature!(branch_switch with 4: tool_source_branch_switch);
feature!(explore_revision with 4: tool_explore_branch_switch, tool_explore_revision_moved);
feature!(source_freshness:
    tool_stale_catch_up,
    tool_node_is_file_stale_on_disk,
    tool_node_stale_node_section,
    tool_orphans_check_index_currency,
);
feature!(explore_answers:
    tool_explore,
    tool_explore_dispatch,
    tool_explore_errors,
    tool_explore_focus,
    tool_explore_repeat,
    tool_explore_text,
    tool_edge_marks,
    tool_context_segment_seeds,
    tool_support_indexed_project_context_segment_seeds,
    tool_support_indexed_project_explore_miss_diagnostics,
    tool_support_indexed_project_unseen_explore_names,
);
feature!(explore_budget: tool_explore_budget, tool_explore_capabilities, tool_explore_skeleton);
feature!(explore_history with 4:
    tool_explore_session_bounds,
    tool_explore_session_activation,
    tool_explore_session_isolation,
    tool_explore_session_repeat,
    tool_explore_session_slot,
    tool_explore_session_helpers,
    tool_explore_session_errors,
);
feature!(grep: tool_grep, tool_grep_in_degree, tool_grep_saved_for);
feature!(neighbours:
    tool_nav_handle_callees,
    tool_nav_handle_callers,
    tool_nav_handle_impact,
    tool_nav_impact_focus,
    tool_nav_unlinked_callers,
    tool_support_neighbour_focus,
    tool_support_neighbour_unlinked_cut,
    tool_call_sites,
    tool_node_format_trail,
);
feature!(navigation:
    tool_nav,
    tool_nav_rework,
    tool_nav_project_tool_call_with_answer,
    tool_nav_search_hits,
    tool_callers_json,
    tool_impact_json,
);
feature!(symbol_search:
    tool_support_find_all_symbols,
    tool_support_find_symbol_matches,
    tool_support_indexed_project_symbol_lookup,
    tool_support_indexed_project_search_nodes_js_limit_raw_kind,
    tool_support_indexed_project_search_nodes_usize_max,
    search_rank,
    deprioritize_config,
    search_sidecar,
);
feature!(node_answers:
    tool_node,
    tool_node_container_outline,
    tool_node_handle_file_view,
    tool_node_render_node_section,
    tool_node_handle_node,
    tool_node_handle_node_js_offset,
);
feature!(orphan_declarations:
    tool_orphans_parse_rust,
    tool_orphans_parse_swift,
    tool_orphans_decl,
);
feature!(status_and_files:
    tool_status_changes,
    tool_status_files,
    tool_status_handle_status,
    tool_status_handle_status_with_measure,
    tool_nav_handle_files,
);
feature!(token_savings:
    tool_tokens_saved_baseline,
    tool_tokens_saved_json,
    tool_tokens_saved_line,
    tool_tokens_saved_noting,
    tool_tokens_saved_record,
);
feature!(xiu: xiu_inline_check, xiu_is_stale, xiu_orphaned_by, xiu_reachable, xiu_reachable_workspace, xiu_references);
