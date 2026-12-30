// codechi:test zit
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use ::server_core::allowlist::ToolAllowlist;
use ::server_core::protocol::{FreshSync, FreshSyncError, SessionCall, ToolResult};
use ::tool_support::project::test_project::TestProject;
use ::tool_support::registry::index_root_fixture_tests::{open_table, wire_call};
use ::tool_support::registry::ProjectTool;
use serde_json::json;

#[derive(Default)]
struct RecordingSync(Mutex<Option<(PathBuf, Instant)>>);

impl FreshSync for RecordingSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        panic!("fresh sync must use sync_within")
    }

    fn sync_within(&self, root: &Path, _within: Duration) -> Result<usize, FreshSyncError> {
        *self.0.lock().unwrap() = Some((root.to_path_buf(), Instant::now()));
        std::thread::sleep(Duration::from_millis(100));
        std::fs::remove_file(root.join("pending.rs")).unwrap();
        Ok(1)
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_answer_call_shares_fresh_budget() {
        const CHILD: &str = "CCTING_TEST_FRESH_BUDGET_CHILD";
        const NAME: &str = "project_tool_answer_call::integration::zit_answer_call_shares_fresh_budget";
        const MARKER: &str = "fresh budget child completed";
        if std::env::var_os(CHILD).is_none() {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME, "--nocapture"])
                .env(CHILD, "1")
                .env("CCTING_FRESH_TIMEOUT_MS", "17000")
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{stdout}\n{stderr}");
            assert!(stdout.contains("1 passed"), "{stdout}\n{stderr}");
            assert!(stdout.contains(MARKER), "{stdout}\n{stderr}");
            return;
        }

        let fixture = TestProject::new("answer-call-fresh-budget", &[], false);
        std::fs::write(fixture.root().join("pending.rs"), "fn pending() {}\n").unwrap();
        let call = wire_call(fixture.root(), fixture.root(), json!({"fresh": true}), &open_table());
        let sync = RecordingSync::default();
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
        let tool = ProjectTool {
            name: "fresh-budget-test",
            definition: || json!({}),
            answer: |_, _, _| ToolResult::text("unused"),
            worktree_notice: false,
        };
        let mut answered = false;
        let result = tool.call_with_budgeted_answer(&call, &session, |_, _, _, budgeted| {
            answered = true;
            let budget = budgeted.unwrap().budget;
            let recorded = sync.0.lock().unwrap();
            let (root, sync_started) = recorded.as_ref().unwrap();
            assert_eq!(root, fixture.root());
            assert_eq!(budget.total_ms, 17_000);
            assert!(budget.started <= *sync_started);
            assert!(budget.started.elapsed() >= Duration::from_millis(100));
            let maximum = Duration::from_millis(17_000).saturating_sub(sync_started.elapsed());
            assert!(budget.left() <= maximum);
            ToolResult::text("handler ran")
        }).unwrap();
        assert!(answered);
        assert!(!result.is_error);
        assert!(result.content[0].text.starts_with("handler ran"));
        println!("{MARKER}");
    }
}
