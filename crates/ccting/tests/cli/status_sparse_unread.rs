// codechi:test zit

use cli_index::StatusCliCommand;
use cli_support::{GlyphChoice, ASCII_GLYPHS};
use host_lock::fault_log::{FaultLogTarget, FileFaultLog};
use index::{index_repo, IndexOptions, NoSearchSink};
use repo_state::GitVcs;
use server_core::deadline::{Clock, Deadline};
use server_core::projects::{open_status_project, OpenProjects};
use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use shared::test_support::TempDir;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};
use store::{location::database_path, Store};
use tool_support::project::open_indexed_project::open_indexed_project;

struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn zit_status_reports_an_unreadable_sparse_set() {
    for (case, unreadable) in [("readable", false), ("unreadable", true)] {
        let tree = TempDir::new(case);
        let root = tree.path.join("repo");
        for (folder, contents) in [("inside", "pub fn inside() {}\n"), ("outside", "pub fn outside() {}\n")] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
            std::fs::write(root.join(folder).join("a.rs"), contents).unwrap();
        }
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "fixture"]);
        let db = database_path(&root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        let store = Store::open_writer(&db).unwrap();
        let vcs = GitVcs::default();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(&vcs), ..IndexOptions::default() };
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "{case}: {result:?}");
        drop(store);
        git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
        if unreadable {
            let patterns = root.join(".git/info/sparse-checkout");
            std::fs::remove_file(&patterns).unwrap();
            std::fs::create_dir(&patterns).unwrap();
        }
        std::fs::write(root.join("inside/a.rs"), "pub fn changed_inside() {}\n").unwrap();
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None)
            .with_status_opener(Arc::new(|root, folder| {
                Ok(Arc::new(open_status_project(root, &[], folder, None)?))
            })));
        let mut observations = Vec::new();
        for json in [true, false] {
            let request = CliCommandRequest {
                command: "status".into(), args: if json { vec!["-j".into()] } else { vec![] },
                launch_dir: root.clone(), start: root.clone(), start_is_root: false, folder: None,
                glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)), env: Default::default(), stdin: None,
            };
            let log_path = tree.path.join(if json { "json-faults.jsonl" } else { "text-faults.jsonl" });
            let log = FileFaultLog::new(FaultLogTarget::Named(log_path.clone()), "test");
            let answer = StatusCliCommand::default().answer_with_fault_log(&CliCommandCall {
                status_registry: None, index_built: None, request: &request, index_root: root.clone(), projects: projects.clone(), layer_state: None,
                queue_place: None, rebuild_in_progress: false, fresh_sync: None, savings: None,
                deadline: Deadline::after(Arc::new(RealClock), Duration::from_secs(30)), not_read_in_time: vec![],
            }, Some(&log));
            assert_eq!(answer.exit_code, 0, "{case} json={json}: {answer:?}");
            let faults = match std::fs::read_to_string(&log_path) {
                Ok(contents) => contents,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
                Err(error) => panic!("{case}: cannot read fault log: {error}"),
            };
            let reasons: Vec<String> = faults.lines().map(|line| {
                let fault: serde_json::Value = serde_json::from_str(line).unwrap();
                fault["reason"].as_str().unwrap().to_owned()
            }).collect();
            observations.push((answer.stdout, reasons));
        }
        let (json_output, json_faults) = &observations[0];
        let (text_output, text_faults) = &observations[1];
        let value: serde_json::Value = serde_json::from_str(json_output).unwrap();
        if unreadable {
            assert_eq!(
                (value.get("pendingChanges").is_none(),
                 value["notReadInTime"].as_array().is_some_and(|parts| parts.iter().any(|part| part == "pendingChanges")),
                 text_output.lines().any(|line| line.contains("Not read in time: ") && line.contains("changes on disk")),
                 text_output.contains("Index is up to date"),
                 json_faults, text_faults),
                (true, true, true, false, &vec!["status-deadline".to_owned()], &vec!["status-deadline".to_owned()]),
                "{case}: json={value}, text={text_output}"
            );
        } else {
            assert_eq!(value["pendingChanges"]["modified"], 1, "{case}: {value}");
            assert!(value.get("notReadInTime").is_none(), "{case}: {value}");
            assert!(json_faults.is_empty() && text_faults.is_empty(), "{case}: {json_faults:?} {text_faults:?}");
        }
    }
}
