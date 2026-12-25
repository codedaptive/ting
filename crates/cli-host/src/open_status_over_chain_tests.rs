// codechi:test zit
use super::open_status_over_chain::open_status_over_chain;
use ::builder::{BuilderRequest, BuilderService, BuilderToServer};
use ::builder_process::BuilderProcessOptions;
use ::shared::test_repo::{git, TempDir};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(super) fn layered(root: &Path, publish_in: Option<&Path>) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    git(root, &["checkout", "-q", "-b", "b1"]);
    git(root, &["config", "branch.b1.ccvcslibparent", "main"]);
    let Some(state) = publish_in else { return };
    std::fs::write(root.join("child.rs"), "pub fn child() {}\n").unwrap();
    git(root, &["add", "child.rs"]);
    git(root, &["commit", "-q", "-m", "child"]);
    let mut options = BuilderProcessOptions::new(state).service;
    options.home = Some(state.to_path_buf());
    let watch_options = options.watch_options;
    options.watch_options = Arc::new(move || {
        let mut options = watch_options();
        options.watch.probe.env = Some([("CCTING_NO_WATCH".into(), "1".into())].into());
        options
    });
    options.send = Arc::new(|message| {
        if let BuilderToServer::Reply(reply) = message {
            assert!(reply.ok, "{reply:?}");
        }
    });
    let builder = BuilderService::start(options).unwrap();
    builder.handle(BuilderRequest::Init { id: 1, root: root.to_str().unwrap().into(), folder: None });
    builder.stop(Duration::from_secs(60));
}

#[test]
fn zit_open_status_over_chain_opens_the_published_own_layer() {
    let stack = TempDir::new("status-chain-built");
    let state = TempDir::new("status-chain-built-state");
    layered(&stack.path, Some(&state.path));
    let project = open_status_over_chain(&state.path, &stack.path, None).unwrap();
    assert!(project.db_path.file_name().unwrap().to_str().unwrap().starts_with("ccting-own-"));
}

#[test]
fn zit_open_status_over_chain_names_the_own_index_dir_of_an_unbuilt_layered_folder_and_ccting_db_otherwise() {
    let plain = TempDir::new("status-chain-plain");
    let stack = TempDir::new("status-chain-layered");
    let state = TempDir::new("status-chain-state");
    let plain_root = std::fs::canonicalize(&plain.path).unwrap();
    let layered_root = std::fs::canonicalize(&stack.path).unwrap();
    layered(&layered_root, None);
    let rows: &[(&str, &Path, String, bool)] = &[
        ("plain", &plain_root, format!("{}/.ccting/ccting.db", plain_root.display()), true),
        ("layered", &layered_root, format!("Could not open the Ting database at {0}/.ccting: no index at {0}/.ccting.", layered_root.display()), false),
    ];
    let mut failures = Vec::new();
    for (case, root, names, names_db) in rows {
        match open_status_over_chain(&state.path, root, None) {
            Ok(_) => failures.push(format!("{case}: an unbuilt folder opened")),
            Err(error) => {
                let good = error.starts_with("Could not open the Ting database at ")
                    && error.contains(names.as_str())
                    && error.contains("ccting.db") == *names_db;
                if !good {
                    failures.push(format!("{case}: {error}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "open_status_over_chain:\n{}", failures.join("\n"));
}
