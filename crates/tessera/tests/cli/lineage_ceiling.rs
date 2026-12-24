// codechi:test zit
use crate::cli_server::Server;
use crate::process_slot::process_slot;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

fn lineage(root: &Path, levels: usize) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    for n in 1..levels {
        let branch = format!("b{n}");
        let parent = if n == 1 { "main".to_owned() } else { format!("b{}", n - 1) };
        git(root, &["checkout", "-q", "-b", &branch]);
        git(root, &["config", &format!("branch.{branch}.ccvcslibparent"), &parent]);
        std::fs::write(root.join(format!("{branch}.rs")), format!("pub fn {branch}() {{}}\n")).unwrap();
        git(root, &["add", "."]);
        git(root, &["commit", "-q", "-m", &branch]);
    }
}

fn guidance(root: &Path, text: &str) -> bool {
    [root.display().to_string(), "has 9 lineage levels".into(), "at most 8".into(),
        "branch.<branch>.ccvcslibParent".into(), "shared::LINEAGE_LEVEL_CEILING".into()]
        .iter().all(|token| text.contains(token))
}

fn report(args: &[&str], output: &Output) -> String {
    format!("{args:?}: exit {:?}, stdout {:?}, stderr {:?}", output.status.code(),
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

#[test]
fn zit_a_nine_level_folder_gets_the_lineage_guidance_on_every_command() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-guidance");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 9);
    let server = Server::outside_root();
    let root_arg = root.to_str().unwrap();
    let rows: &[(&[&str], i32, bool)] = &[
        (&["init", "-y", root_arg], 1, false),
        (&["index", root_arg], 1, false),
        (&["sync"], 1, false),
        (&["callers", "base"], 1, false),
        (&["explore", "base"], 1, false),
        (&["callers", "base", "--json"], 1, true),
        (&["blast", "--base", "main"], 1, false),
        (&["blast", "--base", "main", "--format", "json"], 1, true),
        (&["orphans", "--base", "main"], 1, false),
        (&["orphans", "--base", "main", "--json"], 1, true),
        (&["symbol", "base"], 1, false),
        (&["symbol", "base", "--json"], 1, true),
        (&["suspects"], 1, false),
        (&["suspects", "--json"], 1, true),
        (&["project", "seed", root_arg], 1, false),
        (&["status"], 0, false),
        (&["status", "--json"], 0, true),
    ];
    let mut failures = Vec::new();
    for (args, code, json) in rows {
        let output = server.command(&root).args(*args).output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let correct = if *json {
            serde_json::from_str::<serde_json::Value>(&stdout).ok().is_some_and(|value| {
                value.as_object().is_some_and(|object| object.len() == 1
                    && object.get("message").and_then(|message| message.as_str())
                        .is_some_and(|message| guidance(&root, message)))
            })
        } else {
            guidance(&root, &stdout)
        };
        let initialized = args[0] == "init" && ::store::location::is_initialized_in(&root, None);
        if output.status.code() != Some(*code) || !correct || initialized {
            failures.push(format!("{}; expected exit {code}, guidance{}; initialized after init: {initialized}",
                report(args, &output), if *json { " as the only JSON message" } else { "" }));
        }
    }
    assert!(failures.is_empty(), "lineage guidance assertions:\n{}", failures.join("\n"));
}

#[test]
fn zit_init_over_the_lineage_ceiling_precedes_foreign_database_check() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-foreign-db");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 9);
    let database = ::store::location::database_path(&root);
    std::fs::create_dir_all(database.parent().unwrap()).unwrap();
    std::fs::write(&database, "not a SQLite database").unwrap();
    let server = Server::outside_root();
    let args = ["init", "-y", root.to_str().unwrap()];
    let output = server.command(&root).args(args).output().unwrap();
    assert!(output.status.code() == Some(1) && guidance(&root, &String::from_utf8_lossy(&output.stdout)),
        "expected exit 1 and guidance; {}", report(&args, &output));
}

#[test]
fn zit_project_seed_over_the_lineage_ceiling_without_a_server() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-seed-offline");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 9);
    let state = ::shared::test_support::TempDir::new("lineage-offline-state");
    let file = state.path.join("file");
    std::fs::write(&file, "not a directory").unwrap();
    let server = Server::new(file.join("state"));
    let args = ["project", "seed", root.to_str().unwrap()];
    let output = server.command(&root).args(args).output().unwrap();
    assert!(output.status.code() == Some(1) && guidance(&root, &String::from_utf8_lossy(&output.stdout)),
        "expected exit 1 and guidance; {}", report(&args, &output));
}

fn prompt_hook(server: &Server, root: &Path) -> Output {
    let mut child = server.command(root).arg("prompt-hook")
        .env_remove("CCTING_NO_PROMPT_HOOK").env_remove("CCTING_PROMPT_HOOK")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    let payload = serde_json::json!({
        "session_id": "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0",
        "transcript_path": root.join("transcript.jsonl"),
        "cwd": root,
        "permission_mode": "default",
        "hook_event_name": "UserPromptSubmit",
        "prompt": "how does base work?"
    });
    if let Err(error) = write!(child.stdin.take().unwrap(), "{payload}") {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().unwrap()
}

#[test]
fn zit_prompt_hook_is_silent_on_a_nine_level_folder() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-prompt-hook");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 9);
    let server = Server::outside_root();
    let output = prompt_hook(&server, &root);
    assert!(output.status.code() == Some(0) && output.stdout.is_empty(),
        "expected exit 0 and empty stdout; {}", report(&["prompt-hook"], &output));
}

#[test]
fn zit_a_folder_deepened_past_the_ceiling_after_its_build_gets_guidance_and_a_silent_hook() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-deepened");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 8);
    let server = Server::outside_root();
    let root_arg = root.to_str().unwrap();
    let init_args = ["init", "-y", root_arg];
    let init = server.command(&root).args(init_args).output().unwrap();
    assert!(init.status.code() == Some(0) && ::store::location::is_initialized_in(&root, None),
        "expected exit 0 and initialized index; {}", report(&init_args, &init));
    let before = prompt_hook(&server, &root);
    assert!(before.status.code() == Some(0) && !before.stdout.is_empty(),
        "expected exit 0 and injected context before deepening; {}", report(&["prompt-hook"], &before));

    git(&root, &["branch", "extra", "main"]);
    git(&root, &["config", "branch.extra.ccvcslibparent", "main"]);
    git(&root, &["config", "branch.b1.ccvcslibparent", "extra"]);

    let rows: &[(&[&str], i32)] = &[(&["callers", "base"], 1), (&["status"], 0)];
    let mut failures = Vec::new();
    for (args, code) in rows {
        let output = server.command(&root).args(*args).output().unwrap();
        if output.status.code() != Some(*code) || !guidance(&root, &String::from_utf8_lossy(&output.stdout)) {
            failures.push(format!("{}; expected exit {code} and guidance", report(args, &output)));
        }
    }
    let after = prompt_hook(&server, &root);
    if after.status.code() != Some(0) || !after.stdout.is_empty() {
        failures.push(format!("{}; expected exit 0 and empty stdout", report(&["prompt-hook"], &after)));
    }
    assert!(failures.is_empty(), "deepened lineage assertions:\n{}", failures.join("\n"));
}

#[test]
fn zit_version_runs_on_a_nine_level_folder() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-version");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 9);
    let server = Server::outside_root();
    let output = server.command(&root).arg("version").output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.code() == Some(0) && !stdout.trim().is_empty() && !stdout.contains("lineage levels"),
        "expected exit 0 and version output without guidance; {}", report(&["version"], &output));
}

#[test]
fn zit_an_eight_level_folder_builds_and_answers() {
    let _slot = process_slot(false);
    let temp = ::shared::test_support::TempDir::new("lineage-eight");
    let root = std::fs::canonicalize(&temp.path).unwrap();
    lineage(&root, 8);
    let server = Server::outside_root();
    let root_arg = root.to_str().unwrap();
    let rows: &[&[&str]] = &[&["init", "-y", root_arg], &["status"], &["callers", "base"]];
    let mut failures = Vec::new();
    for args in rows {
        let output = server.command(&root).args(*args).output().unwrap();
        let initialized = ::store::location::is_initialized_in(&root, None);
        if output.status.code() != Some(0) || !initialized
            || String::from_utf8_lossy(&output.stdout).contains("lineage levels") {
            failures.push(format!("{}; expected exit 0, initialized index and no guidance; initialized: {initialized}", report(args, &output)));
        }
    }
    assert!(failures.is_empty(), "eight-level assertions:\n{}", failures.join("\n"));
}
