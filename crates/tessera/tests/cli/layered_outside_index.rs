// codechi:test zit
use std::path::Path;
use std::process::Command;

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_support::TempDir;
use ::tool_support::folder::{outside_folder_text, PARTIAL_INDEX_SIGN};

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

fn outside(command: &str, args: &[&str]) {
    let _slot = process_slot(false);
    let temp = TempDir::new("cli-layered-outside");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    std::fs::create_dir_all(root.join("inside")).unwrap();
    std::fs::write(root.join("inside/a.rs"), "pub fn alpha() {}\n").unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    git(&root, &["add", "inside/a.rs"]);
    git(&root, &["commit", "-q", "-m", "main"]);
    git(&root, &["checkout", "-q", "-b", "b1"]);
    git(&root, &["config", "branch.b1.ccvcslibparent", "main"]);
    std::fs::create_dir_all(root.join("outside")).unwrap();
    std::fs::write(root.join("outside/b.rs"), "pub fn beta() {}\n").unwrap();
    git(&root, &["add", "outside/b.rs"]);
    git(&root, &["commit", "-q", "-m", "branch"]);
    git(&root, &["sparse-checkout", "set", "inside"]);
    assert!(!root.join("outside/b.rs").exists());

    let server = Server::outside_root();
    let init = server.command(&root).env_remove("CCTING_DIR")
        .args(["init", "-y"]).arg(&root).output().unwrap();
    assert!(init.status.success(), "init: {init:?}");
    let root_arg = root.to_str().unwrap();

    let status = server.command(&root).args(["status", "-j", root_arg]).output().unwrap();
    assert!(status.status.success(), "status: {status:?}");
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    let layers = status["indexState"].as_array().unwrap();
    assert!(layers.iter().any(|layer| layer.get("generation").is_some()), "{status}");
    assert!(layers.iter().any(|layer| layer["folder"] == "main" && layer.get("graph").is_some()), "{status}");
    assert_eq!(status["fileCount"], 1, "{status}");

    let result = server.command(&root).arg(command).args(args).args(["-p", root_arg]).output().unwrap();
    let out = String::from_utf8(result.stdout).unwrap();
    let err = String::from_utf8(result.stderr).unwrap();
    let answer = format!("exit {:?}, stdout {out:?}, stderr {err:?}", result.status.code());
    assert!(!out.contains(&outside_folder_text("outside")) && !err.contains(&outside_folder_text("outside")), "{answer}");
    assert!(!out.contains(PARTIAL_INDEX_SIGN) && !err.contains(PARTIAL_INDEX_SIGN), "{answer}");
    match command {
        "files" => {
            assert_eq!(result.status.code(), Some(0), "{answer}");
            assert!(out.contains("No files found matching the criteria."), "{answer}");
        }
        _ => {
            assert_eq!(result.status.code(), Some(1), "{answer}");
            assert!(out.is_empty() && err.contains("outside"), "{answer}");
        }
    }
}

macro_rules! cases {
    ($($name:ident: ($command:expr, $args:expr)),+ $(,)?) => {
        $(#[test] fn $name() { outside($command, $args); })+
    };
}

cases! {
    zit_cli_layered_outside_index_files: ("files", &["--filter", "outside"]),
    zit_cli_layered_outside_index_grep: ("grep", &["alpha", "--in", "outside"]),
}
