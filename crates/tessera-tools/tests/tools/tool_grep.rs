//! Registered grep over indexes built by sync.
use super::indexed_repo::IndexedRepo;
use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::cli_registry::tool_registry;

const FILES: &[(&str, &str)] = &[
    (
        "src/inside/a.ts",
        "export function alpha() { return 'Needle.foo'; }\n",
    ),
    (
        "src/outside/b.ts",
        "export function beta() { return 'needleXfoo'; }\n",
    ),
];

/// The repository the read-only tests here share, indexed once.
fn repo() -> &'static IndexedRepo {
    IndexedRepo::shared("grep", FILES)
}

fn call(repo: &IndexedRepo, focus: &[&str], args: Value) -> ToolResult {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: focus.iter().map(|s| s.to_string()).collect(),
        args,
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    tool_registry()
        .get("grep")
        .expect("grep registered")
        .call(&call)
        .unwrap()
}

fn text(repo: &IndexedRepo, focus: &[&str], args: Value) -> String {
    let result = call(repo, focus, args);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

mod matches;
use matches::*;

mod scope;
use scope::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_text_groups_hits_under_symbols,
        rit_json_has_fork_key_order_and_strict_flag,
        rit_cross_file_exact_match_is_questionable_and_strict_drops_it,
        rit_json_answer_matches_the_complete_fork_text,
        rit_ignore_case_and_fixed_are_forwarded,
        rit_in_scope_and_unknown_prefix_guidance,
        rit_focus_reports_outside_hits_and_repo_scope_lifts_it,
        rit_zero_hits_explain_the_index_was_searched,
        rit_invalid_inputs_are_success_shaped_guidance,
        rit_edited_indexed_file_is_a_stale_unattributed_group,
    );
}
