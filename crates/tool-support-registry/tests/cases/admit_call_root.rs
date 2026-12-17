use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use project_fake::{Table, FakeProject};
use std::sync::Arc;
use project_roots::index_root_admission;
use tool_protocol::ToolResult;
use shared_paths::sensitive_path::validate_project_path_with_home;
use shared::test_support::TempDir;

use crate::admission::wire_call;
use tool_support_arguments::error_result;
use tool_support_registry::admit_call_root;

/// The guidance a root outside the anchor gets, as a text answer that is not an error.
fn outside(anchor: &Path, root: &Path) -> ToolResult {
    let call = wire_call(anchor, anchor, json!({}), &Arc::new(Table::default()));
    ToolResult::text(index_root_admission(call.projects.root_probe(), &call.anchor, root).expect("the root is outside the anchor"))
}

#[test]
fn admit_call_root_picks_and_refuses_in_fork_order() {
    let home = TempDir::new("admit-root-home");
    let project = home.join("project");
    let other = home.join("other");
    let ssh = home.join(".ssh");
    for dir in [&project, &other, &ssh] {
        fs::create_dir(dir).unwrap();
    }
    let validate = |p: &Path| validate_project_path_with_home(p, Some(&home.path));
    let ordinary = json!({"path": "src/a.rs"});
    let bad_path = json!({"path": 5});
    let sensitive = format!("Refusing to operate on sensitive directory: {}", ssh.display());
    let missing = home.join("no-such-dir");
    // `indexed` holds an index in the default folder; `indexed/sub` holds one only in the folder named `cli-data`.
    let indexed = home.join("indexed");
    let sub = indexed.join("sub");
    fs::create_dir_all(&sub).unwrap();
    let mut projects = Table::default();
    projects.register(None, Arc::new(FakeProject::new(&indexed)));
    projects.register(Some("cli-data"), Arc::new(FakeProject::new(&sub)));
    let projects = Arc::new(projects);
    // (row, projectPath, anchor, args, cli_index_root, no_index_root, expected)
    let rows: [(
        &str,
        &Path,
        &Path,
        &serde_json::Value,
        Option<&Path>,
        Option<&Path>,
        Result<Option<PathBuf>, ToolResult>,
    ); 10] = [
        (
            "a cli root inside anchor",
            &project,
            &project,
            &ordinary,
            Some(&project),
            None,
            Ok(Some(project.clone())),
        ),
        (
            "b cli root outside anchor",
            &project,
            &project,
            &ordinary,
            Some(&other),
            None,
            Err(outside(&project, &other)),
        ),
        ("c no index, no fallback", &project, &project, &ordinary, None, None, Ok(None)),
        (
            "d no index, fallback outside anchor",
            &other,
            &project,
            &ordinary,
            None,
            Some(&other),
            Err(outside(&project, &other)),
        ),
        ("e sensitive projectPath", &ssh, &ssh, &ordinary, None, None, Err(error_result(&sensitive))),
        (
            "f path argument beats sensitive",
            &ssh,
            &ssh,
            &bad_path,
            None,
            None,
            Err(error_result("path must be a string")),
        ),
        (
            "g admission beats path argument",
            &project,
            &project,
            &bad_path,
            Some(&other),
            None,
            Err(outside(&project, &other)),
        ),
        (
            "h missing projectPath with fallback is admitted",
            &missing,
            &home.path,
            &ordinary,
            None,
            Some(&missing),
            Ok(Some(missing.clone())),
        ),
        (
            "i sensitive projectPath with fallback",
            &ssh,
            &ssh,
            &ordinary,
            None,
            Some(&ssh),
            Err(error_result(&sensitive)),
        ),
        (
            "k no cli root picks in the server's folder",
            &sub,
            &indexed,
            &ordinary,
            None,
            None,
            Ok(Some(indexed.clone())),
        ),
    ];
    let mut failures = Vec::new();
    for (row, path, anchor, args, cli_root, no_index_root, expected) in rows {
        let call = wire_call(path, anchor, args.clone(), &projects);
        let actual = admit_call_root(&call, true, cli_root, no_index_root, &["path", "pattern"], validate);
        if actual != expected {
            failures.push(format!("{row}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(projects.roots().is_empty(), "admission opened a project");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
