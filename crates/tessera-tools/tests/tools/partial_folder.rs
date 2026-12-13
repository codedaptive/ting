//! Partial-folder answers over a real sparse working copy and a real index.
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use ::cli_registry::tool_registry;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{ToolCall, ToolResult};
use ::shared::test_support::TempDir;
use ::shared::{Language, NodeKind};
use ::store::location::database_path;
use ::store::{Store, StoreBatch};
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_grep::handlers::grep::handle_grep;
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_nav::handlers::files::{files_definition, handle_files};
use ::tool_nav::handlers::impact::handle_impact::handle_impact;
use ::tool_node::handlers::node::handle_file_view;
use ::tool_support::folder::{
    is_outside_folder, is_partial_folder, is_partial_index, outside_folder_text, unheld_path_counts,
    PARTIAL_INDEX_SIGN,
};
use ::tool_support::completeness::NotIndexedCounts;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::test_project::{file_record, TestProject};
use ::tool_support::registry::project_tool::ProjectTool;
use serde_json::json;

mod fixture;
use fixture::*;

mod unheld;
use unheld::*;

mod detection;
use detection::*;

mod paths;
use paths::*;

mod answers;
use answers::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, unheld_count;
        zit_unheld_git_sparse: (("git-sparse", NotIndexedCounts { code: 1, data: 1 })),
        zit_unheld_git_all: (("git-all", NotIndexedCounts { code: 0, data: 0 })),
        zit_unheld_git_full: (("git-full", NotIndexedCounts { code: 0, data: 0 })),
        zit_unheld_jj_sparse: (("jj-sparse", NotIndexedCounts { code: 1, data: 1 })),
        zit_unheld_jj_all: (("jj-all", NotIndexedCounts { code: 0, data: 0 })),
        zit_unheld_no_repo: (("none", NotIndexedCounts { code: 0, data: 0 })),
    );
    rows!(cases, callers_unheld;
        zit_callers_unheld_sparse: (true),
        zit_callers_unheld_full: (false),
    );
    rows!(cases, detection;
        partial_folder_detect_plain: ("plain"),
        partial_folder_detect_git_full: ("git-full"),
        partial_folder_detect_git_sparse: ("git-sparse"),
        partial_folder_detect_git_sparse_all: ("git-sparse-all"),
        partial_folder_detect_git_disabled: ("git-disabled"),
        partial_folder_detect_jj_sparse: ("jj-sparse"),
        partial_folder_detect_jj_full: ("jj-full"),
        partial_folder_detect_jj_garbage: ("jj-garbage"),
    );
    rows!(cases, outside_path;
        partial_folder_outside_relative: ("relative"),
        partial_folder_outside_absolute: ("absolute"),
        partial_folder_outside_backslash: ("backslash"),
        partial_folder_outside_dot: ("dot"),
        partial_folder_outside_slash: ("slash"),
        partial_folder_outside_trailing_slash: ("trailing_slash"),
        partial_folder_outside_empty_part: ("empty_part"),
        partial_folder_outside_dot_part: ("dot_part"),
        partial_folder_outside_dot_dot: ("dot_dot"),
        partial_folder_outside_untracked: ("untracked"),
        partial_folder_outside_partial_component: ("partial_component"),
        partial_folder_outside_present: ("present"),
        partial_folder_outside_full: ("full"),
        partial_folder_outside_nowhere: ("nowhere"),
    );
    rows!(cases, jj_only_path;
        partial_folder_jj_outside_not_called_outside: ("outside/b.rs"),
        partial_folder_jj_nowhere_not_called_outside: ("nowhere/x.rs"),
        partial_folder_jj_nested_git_not_called_outside: ("nested"),
    );
    rows!(cases, shared_answer;
        partial_folder_answer_partial: ("partial"),
        partial_folder_answer_full: ("full"),
        partial_folder_answer_error: ("error"),
    );
    rows!(cases, file_view;
        partial_folder_node_outside: ("outside"),
        partial_folder_node_line: ("line"),
        partial_folder_node_present_unindexed: ("present"),
        partial_folder_node_full_miss: ("full"),
        partial_folder_node_nowhere_miss: ("nowhere"),
    );
    rows!(cases, symbol_answer;
        partial_folder_callers_outside: ("callers"),
        partial_folder_impact_outside: ("impact"),
    );
    scenarios!(cases;
        zit_callers_missing_unheld_sparse,
        zit_orphans_unheld_sparse,
        zit_reachable_sparse_shape_follows_index_state,
        zit_reachable_keeps_a_pending_store_error,
        zit_reachable_unheld_sparse,
        partial_folder_index_answer_follows_state,
        partial_folder_is_partial_index_leaves_a_pending_error,
        partial_folder_answer_leaves_no_pending_error,
        partial_folder_files_outside,
        partial_folder_grep_outside,
        partial_folder_explore_outside,
    );
}
