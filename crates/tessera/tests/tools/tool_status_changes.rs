// codechi:test rit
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
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::cli::registry::tool_registry;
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
        ::repo_state::count_changes_since_index(root, store, &options.scan).map(Some)
    })
}

/// The text of a successful `status_counted` answer.
fn status_counted_text(repo: &IndexedRepo) -> String {
    let result = status_counted(repo);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[test]
fn rit_tools_status_changes_render_the_added_modified_and_removed_counts_of_a_real_repo() {
    let repo = IndexedRepo::new(
        "status-changes-counts",
        &[
            ("src/keep.rs", "pub fn keep() {}\n"),
            ("src/edit.rs", "pub fn edit() {}\n"),
            ("src/gone_a.rs", "pub fn gone_a() {}\n"),
            ("src/gone_b.rs", "pub fn gone_b() {}\n"),
            ("src/gone_c.rs", "pub fn gone_c() {}\n"),
        ],
    );
    write(repo.root(), "src/edit.rs", "pub fn edit() {}\npub fn edit_again() {}\n");
    write(repo.root(), "src/new_a.rs", "pub fn new_a() {}\n");
    write(repo.root(), "src/new_b.rs", "pub fn new_b() {}\n");
    for gone in ["src/gone_a.rs", "src/gone_b.rs", "src/gone_c.rs"] {
        std::fs::remove_file(repo.root().join(gone)).unwrap();
    }
    let text = status_counted_text(&repo);
    assert!(text.contains("\n**Changes since index:** 2 added, 1 modified, 3 removed\n"), "{text}");
}

#[test]
fn rit_tools_status_changes_an_unchanged_indexed_repo_renders_zero_counts() {
    let repo = IndexedRepo::new(
        "status-changes-unchanged",
        &[("src/keep.rs", "pub fn keep() {}\n"), ("src/other.rs", "pub fn other() {}\n")],
    );
    let text = status_counted_text(&repo);
    assert!(text.contains("\n**Changes since index:** 0 added, 0 modified, 0 removed\n"), "{text}");
}

#[test]
fn rit_tools_status_changes_an_empty_index_with_no_files_on_disk_measures_zero() {
    let repo = IndexedRepo::new("status-changes-empty", &[]);
    let text = status_counted_text(&repo);
    assert!(text.contains("\n**Files indexed:** 0\n"), "{text}");
    assert!(text.contains("\n**Changes since index:** 0 added, 0 modified, 0 removed\n"), "{text}");
}

#[test]
fn rit_tools_status_changes_a_nested_project_path_measures_the_whole_index_root() {
    let repo = IndexedRepo::new(
        "status-changes-nested",
        &[
            ("src/lib.rs", "pub fn lib() {}\n"),
            ("tool.py", "def tool():\n    return 1\n"),
            ("old.py", "def old():\n    return 2\n"),
        ],
    );
    write(repo.root(), "tool.py", "def tool():\n    return 3\n");
    write(repo.root(), "root_a.py", "def root_a():\n    return 4\n");
    write(repo.root(), "root_b.py", "def root_b():\n    return 5\n");
    std::fs::remove_file(repo.root().join("old.py")).unwrap();
    let _status = status_calls();
    let result = status_from(&repo, &repo.root().join("src"), json!({}));
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("\n**Changes since index:** 2 added, 1 modified, 1 removed\n"), "{text}");
    assert_eq!(repo.projects.roots(), [repo.root().to_path_buf()]);
}

#[test]
fn rit_tools_status_changes_forged_arguments_cannot_redirect_the_measurement() {
    let repo = IndexedRepo::new("status-changes-forged", &[("src/lib.rs", "pub fn lib() {}\n")]);
    let decoy = TempDir::new("status-changes-decoy");
    write(repo.root(), "src/extra.rs", "pub fn extra() {}\n");
    let decoy_text = decoy.path.display().to_string();
    let _status = status_calls();
    let result = status_from(
        &repo,
        repo.root(),
        json!({"root": decoy_text, "projectPath": decoy_text, "db": decoy_text}),
    );
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("\n**Changes since index:** 1 added, 0 modified, 0 removed\n"), "{text}");
    assert_eq!(repo.projects.roots(), [repo.root().to_path_buf()]);
}

#[test]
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
