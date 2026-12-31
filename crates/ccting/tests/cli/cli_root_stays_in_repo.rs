use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_repo::{git, TempDir};

#[test]
fn zit_cli_read_in_a_layered_checkout_below_a_built_index_stays_in_the_checkout() {
    let _slot = process_slot(false);
    let temp = TempDir::new("cli-root-above-repo");
    let parent = std::fs::canonicalize(&temp.path).unwrap();
    std::fs::write(parent.join("parent.rs"), "pub fn parent_symbol() {}\n").unwrap();
    let init_server = Server::outside_root();
    let init = init_server.command(&parent)
        .env_remove("CCTING_DIR")
        .env("CCTING_NO_WATCH", "1")
        .args(["init", "-y"])
        .arg(&parent)
        .output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init: {init:?}");
    assert!(::store::location::is_initialized_in(&parent, None));
    drop(init_server);

    let repo = parent.join("repo");
    std::fs::create_dir(&repo).unwrap();
    std::fs::write(repo.join("child.rs"), "pub fn child_symbol() {}\n").unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "ccvcslib.trunk", "main"]);
    git(&repo, &["add", "child.rs"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    git(&repo, &["checkout", "-q", "-b", "child"]);
    git(&repo, &["config", "branch.child.ccvcslibparent", "main"]);
    assert!(!repo.join(".ccting").exists());

    let server = Server::outside_root();
    let output = server.command(&repo)
        .env_remove("CCTING_DIR")
        .env("CCTING_NO_WATCH", "1")
        .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000")
        .args(["callers", "parent_symbol", "--json"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(75), "stdout: {stdout}, stderr: {stderr}");
    let answer: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(answer["root"].as_str(), repo.to_str(), "{answer}");
    assert!(matches!(answer["indexBuild"].as_str(), Some("building" | "queued")), "{answer}");
}
