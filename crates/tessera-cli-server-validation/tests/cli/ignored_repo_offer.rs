//! The init and index offer for nested git repositories excluded by the super-repository's .gitignore.

mod interactive;
pub(crate) use interactive::*;

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_support::TempDir;
use ::source_files::PROJECT_CONFIG_FILENAME;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}: {status}");
}

fn fixture(with_nodes: bool) -> (TempDir, PathBuf) {
    let dir = TempDir::new("ignored-repo-offer");
    let root = dir.path.join("repo");
    std::fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q"]);
    std::fs::write(root.join(".gitignore"), "child/\n").unwrap();
    if with_nodes {
        std::fs::write(root.join("main.ts"), "export function main() { return 1; }\n").unwrap();
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "init"]);
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    git(&child, &["init", "-q"]);
    std::fs::write(child.join("a.ts"), "export const a = 1;\n").unwrap();
    (dir, root)
}

fn init(server: &Server, root: &Path) -> Output {
    init_with(server, root, &["init", "-y"])
}

/// Runs the binary with `args` and `root`, stdin not a terminal, and checks it exits 0.
fn init_with(server: &Server, root: &Path, args: &[&str]) -> Output {
    let output = server.command(root)
        .env_remove("CCTING_DIR")
        .env("CCTING_ASCII", "1")
        .env("NO_COLOR", "1")
        .args(args)
        .arg(root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    output
}

/// Under `-y`, and without `-y` with stdin not a terminal, init asks no (Y/n) question for the
/// ignored repository. Both print the warning and the include-ignored hint and write no project config file.
pub(crate) fn zit_init_on_an_empty_super_repo_warns_and_prints_the_include_ignored_hint() {
    let _slot = process_slot(false);
    let cases: [(&str, &[&str]); 2] = [
        ("init -y", &["init", "-y"]),
        ("init, stdin not a terminal", &["init"]),
    ];
    for (case, args) in cases {
        let (_dir, root) = fixture(false);
        let server = Server::outside_root();
        let output = init_with(&server, &root, args);
        let stdout = String::from_utf8(output.stdout).unwrap();
        for line in [
            "Your .gitignore excludes a nested git repository here, so it was not indexed: child.".to_string(),
            format!("If it's your code, add it to {PROJECT_CONFIG_FILENAME} and re-index:"),
            "  { \"includeIgnored\": [\"/child/\"] }".to_string(),
        ] {
            assert!(stdout.contains(&line), "{case}: missing {line:?} in {stdout:?}");
        }
        assert!(!stdout.contains("(Y/n)"), "{case}: asked a question: {stdout}");
        assert!(!root.join("ccting.json").exists(), "{case}: wrote ccting.json");
    }
}

pub(crate) fn zit_init_that_indexed_nodes_prints_no_offer() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(true);
    let server = Server::outside_root();
    let output = init(&server, &root);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("Your .gitignore excludes"), "init: {stdout}");
}

pub(crate) fn zit_index_that_indexed_nodes_prints_no_offer() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(true);
    let server = Server::outside_root();
    init(&server, &root);
    let output = server.command(&root)
        .env_remove("CCTING_DIR")
        .env("CCTING_ASCII", "1")
        .env("NO_COLOR", "1")
        .arg("index")
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "index: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Done"), "{stdout}");
    assert!(!stdout.contains("Your .gitignore excludes"), "{stdout}");
    assert!(!root.join("ccting.json").exists());
}

pub(crate) fn zit_quiet_index_prints_nothing_for_the_offer() {
    let _slot = process_slot(false);
    let (_dir, root) = fixture(false);
    let server = Server::outside_root();
    init(&server, &root);
    let output = server.command(&root)
        .env_remove("CCTING_DIR")
        .env("CCTING_ASCII", "1")
        .env("NO_COLOR", "1")
        .args(["index", "-q"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "index: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stdout, b"");
}
