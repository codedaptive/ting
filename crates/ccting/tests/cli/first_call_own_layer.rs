// codechi:test zit
use crate::cli_server::Server;
use crate::first_build_note::is_building_answer;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use std::path::{Path, PathBuf};
use std::process::Command;

fn linked_worktree(fixture: &Repo, name: &str) -> PathBuf {
    let added = Command::new("git")
        .args(["worktree", "add", "-q", "--detach", &format!("../{name}")])
        .current_dir(fixture.repo())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .status()
        .unwrap();
    assert!(added.success(), "git worktree add");
    fixture.dir.join(name)
}

#[test]
fn zit_first_call_on_an_unindexed_vcs_child_queues_its_own_layer() {
    let _slot = process_slot(false);
    let queued = Repo::new("first-call-own-layer");
    let child = linked_worktree(&queued, "wt");
    let quiet = Repo::new("first-call-quiet");
    let quiet_child = linked_worktree(&quiet, "wt");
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

#[test]
fn zit_first_call_on_an_unfinished_index_queues_the_build() {
    let _slot = process_slot(false);
    let count_zero = Repo::new("first-call-count-zero");
    let count_root = linked_worktree(&count_zero, "wt");
    ::store::Store::open_writer(&::store::location::database_path(&count_root)).unwrap().close().unwrap();
    let schemaless = Repo::new("first-call-schemaless");
    let schema_root = linked_worktree(&schemaless, "wt");
    let index_dir = schema_root.join(::store::location::DEFAULT_INDEX_DIR);
    std::fs::create_dir_all(&index_dir).unwrap();
    std::fs::write(index_dir.join(::store::location::DATABASE_FILENAME), b"").unwrap();
    let rider = Repo::new("first-call-tool-forms");
    let blast = linked_worktree(&rider, "wt-blast");
    let orphans = linked_worktree(&rider, "wt-orphans");
    let suspects = linked_worktree(&rider, "wt-suspects");
    let server = Server::outside_root();
    let rows: &[(&str, &Path, &Path, &[&str])] = &[
        ("count-0 status", &count_root, &count_root, &["status", "-j"]),
        ("count-0 callers", &count_root, &count_root, &["callers", "util", "--json"]),
        ("schema-less callers", &schema_root, &schema_root, &["callers", "util", "--json"]),
        ("schema-less explore -p", &schemaless.dir, &schema_root, &["explore", "util", "-p", schema_root.to_str().unwrap()]),
        ("blast", &blast, &blast, &["blast"]),
        ("orphans", &orphans, &orphans, &["orphans", "--base", "HEAD"]),
        ("suspects", &rider.dir, &suspects, &["suspects", "-p", suspects.to_str().unwrap()]),
    ];
    let mut failures = Vec::new();
    for (case, cwd, root, args) in rows {
        let output = server.command(cwd).args(*args)
            .env("CCTING_BUILDER_COLD_BUILD_DELAY_MS", "3600000")
            .output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let good = match *case {
            "count-0 status" | "count-0 callers" | "schema-less callers" => {
                output.status.code() == Some(75)
                    && serde_json::from_str::<serde_json::Value>(&stdout)
                        .is_ok_and(|answer| is_building_answer(root, &answer))
            }
            _ => output.status.code() == Some(0)
                && stdout.contains(&format!("Ting is building the index for {}", root.display()))
                && !["not initialized", "isn't available", "No Ting index", "no Ting index"]
                    .iter().any(|text| stderr.contains(text)),
        };
        if !good {
            failures.push(format!("{case}: unexpected exit {:?}, stdout {stdout:?}, stderr {stderr:?}", output.status.code()));
        }
    }
    assert!(failures.is_empty(), "first-call assertions:\n{}", failures.join("\n"));
}
