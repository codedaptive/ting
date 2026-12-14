//! The "Changes since index" line of `status` over real repositories: `index_repo` indexes populated or empty
//! roots (`IndexedRepo`), and tests leave them unchanged or edit them. The count tests answer through
//! `handle_status_with_measure` with repo-state's inline count (`count_changes_since_index`), measured on disk on the
//! test's own thread: no measurement worker, deadline or shared slot. The registered status `Tool` answers the tests of
//! what a call can and cannot change (a nested project path, forged arguments), measured from the index's root whatever
//! path the call names; those share the `status_calls` lock through measurement cleanup. A failed measurement is
//! unknown, while a failed store read is still the tool's failure.

use std::path::Path;

use rusqlite::Connection;
use serde_json::{json, Map, Value};
use ::root_api::RepoAnchor;
use ::tool_protocol::ToolCall;
use ::tool_protocol::ToolResult;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::cli_registry::tool_registry;
use ::tool_status::handlers::status::handle_status_with_measure::handle_status_with_measure;

use super::indexed_repo::IndexedRepo;

pub(crate) mod status_calls;
mod status_lock_audit;

use status_calls::status_calls;

const UNKNOWN: &str = "**Changes since index:** unknown (measurement timed out or failed; do not assume the index is current)";

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(full, text).unwrap();
}

/// The status answer for a call whose `projectPath` is `project_path`, from `repo`'s session with `args` as the wire
/// arguments.
fn status_from(repo: &IndexedRepo, project_path: &Path, args: Value) -> ToolResult {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    let call = ToolCall {
        project_path: project_path.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    tool_registry().get("status").unwrap().call(&call).unwrap()
}

/// The status answer for `repo` with its changes counted inline from the project's root, reader and scan.
fn status_counted(repo: &IndexedRepo) -> ToolResult {
    handle_status_with_measure(&repo.project(), &Map::new(), None, |root, store, options| {
        ::repo_state_freshness::count_changes_since_index(&source_files::DiskSource, root, store, &options.scan).map(Some).map_err(Into::into)
    })
}

/// The text of a successful `status_counted` answer.
fn status_counted_text(repo: &IndexedRepo) -> String {
    let result = status_counted(repo);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

mod counts;
use counts::*;

mod root;
use root::*;

fn rit_tools_status_changes_an_undecodable_file_hash_answers_the_status_with_unknown_changes() {
    let repo = IndexedRepo::new(
        "status-changes-undecodable",
        &[("src/a.rs", "pub fn a() {}\n"), ("src/b.rs", "pub fn b() {}\n")],
    );
    let conn = Connection::open(database_path(repo.root())).unwrap();
    conn.execute("UPDATE files SET content_hash = X'00'", []).unwrap();
    let result = status_counted(&repo);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("\n**Files indexed:** 2\n"), "{text}");
    assert!(text.contains(&format!("\n{UNKNOWN}\n")), "{text}");
}

#[test]
fn rit_tools_status_changes_an_unrelated_indexed_at_error_is_still_a_tool_failure() {
    let repo = IndexedRepo::new("status-changes-indexed-at", &[("src/a.rs", "pub fn a() {}\n")]);
    let conn = Connection::open(database_path(repo.root())).unwrap();
    conn.execute("UPDATE files SET indexed_at = 'later'", []).unwrap();
    // The read fails at the latest indexed time, before any measurement starts, so this call needs no status lock.
    let result = status_from(&repo, repo.root(), json!({}));
    let text = &result.content[0].text;
    assert!(result.is_error, "{text}");
    assert!(
        text.contains("Tool execution failed: index row: column indexed_at holds "),
        "{text}"
    );
    assert!(!text.contains("Changes since index"), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_tools_status_changes_render_the_added_modified_and_removed_counts_of_a_real_repo,
        rit_tools_status_changes_an_unchanged_indexed_repo_renders_zero_counts,
        rit_tools_status_changes_an_empty_index_with_no_files_on_disk_measures_zero,
        rit_tools_status_changes_a_nested_project_path_measures_the_whole_index_root,
        rit_tools_status_changes_forged_arguments_cannot_redirect_the_measurement,
        rit_tools_status_changes_an_undecodable_file_hash_answers_the_status_with_unknown_changes,
    );
}
