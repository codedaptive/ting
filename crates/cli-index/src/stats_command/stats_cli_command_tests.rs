// codechi:test zit
use super::StatsCliCommand;
use serde_json::{json, Value};
use server_core::projects::OpenProjects;
use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use server_core::savings::HostSavings;
use shared::test_support::TempDir;
use std::fs;
use std::sync::Arc;
use tool_support::project::open_indexed_project;

#[test]
fn stats_reads_both_logs_without_an_index() {
    let tmp = TempDir::new("stats");
    let run = |words: &str| {
        let request = CliCommandRequest {
            command: "stats".into(),
            args: words.split_whitespace().map(String::from).collect(),
            launch_dir: tmp.path.clone(),
            start: tmp.path.clone(),
            start_is_root: false,
            folder: None,
            glyphs: Value::Null,
            env: Default::default(),
            stdin: None,
        };
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        assert!(StatsCliCommand.picks_its_own_index());
        assert_eq!(StatsCliCommand.own_index_root(&request, &projects), None);
        StatsCliCommand.answer(&CliCommandCall {
            status_registry: None,
            deadline: server_core::deadline::Deadline::unbounded(),
            not_read_in_time: Vec::new(),
            request: &request,
            index_root: tmp.path.clone(),
            layer_state: None,
            queue_place: None,
            index_built: None,
            rebuild_in_progress: false,
            projects,
            fresh_sync: None,
            savings: Some(HostSavings {
                state_dir: Some(tmp.path.clone()),
                session: String::new(),
                line: false,
                memory: Default::default(),
            }),
        })
    };
    let bad = run("--since 1w");
    assert_eq!(bad.exit_code, 1);
    assert_eq!(bad.stderr, "invalid --since value '1w': use <n>d or <n>h\n");
    for (file, record, answers, saved) in [
        ("", "", 0, 0),
        ("savings.jsonl.1", r#"{"time":"2000-01-01T00:00:00Z","folder":"/a","baseline_tokens":1000,"output_tokens":2}"#, 1, 998),
        ("savings.jsonl", r#"{"time":"2001-01-01T00:00:00Z","folder":"/b","baseline_tokens":9,"output_tokens":3}"#, 2, 1004),
    ] {
        if !file.is_empty() {
            fs::write(tmp.join(file), record).unwrap();
        }
        let reply = run("--since 100000d --json");
        assert_eq!(reply.exit_code, 0, "{file}");
        assert!(reply.stdout.ends_with("\n}\n"));
        let report: Value = serde_json::from_str(&reply.stdout).unwrap();
        assert_eq!(report["total"], json!({"answers":answers,"tokens_saved":saved}), "{file}");
    }
    let text = run("--since 100000d");
    assert_eq!(text.exit_code, 0);
    assert!(text.stdout.contains("  /a  1 answers  ≈ 998 tokens\n  /b  1 answers  ≈ 6 tokens\n"));
    assert!(text.stdout.contains("  total  2 answers  ≈ 1,004 tokens\n"));
    assert!(text.stdout.contains("characters / 4"));
}
