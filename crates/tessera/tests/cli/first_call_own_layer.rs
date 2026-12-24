// codechi:test zit
use crate::cli_server::Server;
use crate::first_build_note::is_building_answer;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use std::path::PathBuf;
use std::process::Command;

fn linked_worktree(fixture: &Repo) -> PathBuf {
    let added = Command::new("git")
        .args(["worktree", "add", "-q", "--detach", "../wt"])
        .current_dir(fixture.repo())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap();
    assert!(added.success(), "git worktree add");
    fixture.dir.join("wt")
}

#[test]
fn zit_first_call_on_an_unindexed_vcs_child_queues_its_own_layer() {
    let _slot = process_slot(false);
    let queued = Repo::new("first-call-own-layer");
    let child = linked_worktree(&queued);
    let quiet = Repo::new("first-call-quiet");
    let quiet_child = linked_worktree(&quiet);
    let server = Server::outside_root();
    let note = format!("Ting is building the index for {}", child.display());
    let rows: &[(&str, &std::path::Path, &[&str])] = &[
        ("first callers", &child, &["callers", "util", "--json"]),
        ("explore", &child, &["explore", "util"]),
        ("queued status", &child, &["status", "-j"]),
        ("quiet status first", &quiet_child, &["status", "-j"]),
        ("quiet status second", &quiet_child, &["status", "-j"]),
    ];
    let mut failures = Vec::new();
    for (case, cwd, args) in rows {
        let mut command = server.command(cwd);
        command.args(*args);
        if *case == "first callers" {
            command.env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000");
        }
        let output = command.output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let parsed = serde_json::from_str::<serde_json::Value>(&stdout);
        let good = match *case {
            "first callers" | "queued status" => output.status.code() == Some(75)
                && parsed.as_ref().is_ok_and(|answer| is_building_answer(&child, answer)),
            "explore" => output.status.code() == Some(0) && stdout.contains(&note)
                && !stderr.contains("not initialized") && !stderr.contains("isn't available"),
            _ => output.status.code() == Some(0) && parsed.as_ref().is_ok_and(|answer| {
                answer.is_object() && answer["initialized"] == false && answer.get("indexBuild").is_none()
            }),
        };
        if !good {
            failures.push(format!("{case}: unexpected exit {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()));
        }
    }
    assert!(failures.is_empty(), "first-call assertions:\n{}", failures.join("\n"));
}
