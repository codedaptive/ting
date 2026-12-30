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

fn outside(command: &str, args: &[&str], expected: fn(&str, &str)) {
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

    let status = server.command(&root).args(["status", "-j", root_arg])
        .env("CCTING_STATUS_DEADLINE_MS", "60000").output().unwrap();
    assert!(status.status.success(), "status: {status:?}");
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    let layers = status["indexState"].as_array().unwrap_or_else(|| panic!("missing indexState array: {status}"));
    assert!(layers.iter().any(|layer| layer.get("generation").is_some()), "{status}");
    assert!(layers.iter().any(|layer| layer["folder"] == "main" && layer.get("graph").is_some()), "{status}");
    assert_eq!(status["fileCount"], 2, "{status}");

    let result = server.command(&root).arg(command).args(args).args(["-p", root_arg]).output().unwrap();
    let out = String::from_utf8(result.stdout).unwrap();
    let err = String::from_utf8(result.stderr).unwrap();
    let answer = format!("exit {:?}, stdout {out:?}, stderr {err:?}", result.status.code());
    assert!(!out.contains(&outside_folder_text("outside")) && !err.contains(&outside_folder_text("outside")), "{answer}");
    assert!(!out.contains(PARTIAL_INDEX_SIGN) && !err.contains(PARTIAL_INDEX_SIGN), "{answer}");
    assert_eq!(result.status.code(), Some(0), "{answer}");
    expected(&out, &answer);
}

macro_rules! cases {
    ($($name:ident: ($command:expr, $args:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { outside($command, $args, $expected); })+
    };
}

cases! {
    zit_cli_layered_outside_index_files: ("files", &["--filter", "outside", "--format", "flat"], files_names_b),
    zit_cli_layered_outside_index_grep: ("grep", &["beta", "--in", "outside"], grep_names_b_line_one),
}

fn files_names_b(out: &str, answer: &str) {
    assert!(out.contains("outside/b.rs"), "{answer}");
}

fn names_b(line: &str) -> bool {
    line.match_indices("outside/b.rs").any(|(start, path)| {
        let before = line[..start].chars().next_back();
        let after = line[start + path.len()..].chars().next();
        before.is_none_or(|c| !c.is_ascii_alphanumeric() && !"/._-".contains(c))
            && after.is_none_or(|c| c == ':' || c.is_whitespace())
    })
}

fn grep_names_b_line_one(out: &str, answer: &str) {
    let lines: Vec<&str> = out.lines().collect();
    let file = lines.iter().position(|line| names_b(line));
    assert!(file.is_some(), "{answer}");
    let hit = lines.get(file.unwrap() + 1).copied().unwrap_or("");
    assert!(hit.trim_start().starts_with("L1:") && hit.contains("beta"), "{answer}");
    assert!(!out.contains("changed since indexed"), "{answer}");
}
