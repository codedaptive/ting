// codechi:test zit
use super::open_status_over_chain::open_status_over_chain;
use ::shared::test_repo::{git, TempDir};
use std::path::Path;

pub(super) fn layered(root: &Path) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    git(root, &["checkout", "-q", "-b", "b1"]);
    git(root, &["config", "branch.b1.ccvcslibparent", "main"]);
}

#[test]
fn zit_open_status_over_chain_names_the_own_index_dir_of_an_unbuilt_layered_folder_and_ccting_db_otherwise() {
    let plain = TempDir::new("status-chain-plain");
    let stack = TempDir::new("status-chain-layered");
    let state = TempDir::new("status-chain-state");
    let plain_root = std::fs::canonicalize(&plain.path).unwrap();
    let layered_root = std::fs::canonicalize(&stack.path).unwrap();
    layered(&layered_root);
    let rows: &[(&str, &Path, String, bool)] = &[
        ("plain", &plain_root, format!("{}/.ccting/ccting.db", plain_root.display()), true),
        ("layered", &layered_root, format!("Could not open the Ting database at {0}/.ccting: no index at {0}/.ccting.", layered_root.display()), false),
    ];
    let mut failures = Vec::new();
    for (case, root, names, names_db) in rows {
        match open_status_over_chain(&state.path, root, None) {
            Ok(_) => failures.push(format!("{case}: an unbuilt folder opened")),
            Err(error) => {
                let good = error.message.starts_with("Could not open the Ting database at ")
                    && error.message.contains(names.as_str())
                    && error.message.contains("ccting.db") == *names_db;
                if !good {
                    failures.push(format!("{case}: {}", error.message));
                }
            }
        }
    }
    assert!(failures.is_empty(), "open_status_over_chain:\n{}", failures.join("\n"));
}
