// codechi:test zit

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cli_index::StatusCliCommand;
use cli_support::{GlyphChoice, ASCII_GLYPHS};
use server_core::deadline::{Clock, Deadline};
use server_core::projects::{open_status_project, OpenProjects};
use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use shared::test_support::TempDir;
use store::location::database_path;
use store::{LayeredStore, Store, StoreBatch};
use tool_support::completeness::read_one_state_counted;
use tool_support::project::open_indexed_project_over::open_indexed_project_over;
use tool_support::project::test_project::TestProject;

struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> Instant { Instant::now() }
}

#[test]
fn zit_status_waiting_equals_the_folded_pending_count() {
    for pending in [0, 3] {
        let base = TestProject::new("status-waiting-base", &[], false);
        // Pin the overlay to the revision containing the pending references.
        base.leave_unfinished(pending);
        let base_db = database_path(base.root());
        let overlay = TempDir::new("status-waiting-overlay");
        let layer = LayeredStore::create(&database_path(&overlay.path), Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
        layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        drop(layer);

        let root = overlay.path.canonicalize().unwrap();
        let base_root = base.root().to_path_buf();
        let status_base = base_root.clone();
        let project = open_status_project(&root, &[base_root.clone()], None, None).unwrap();
        let (_, waiting) = read_one_state_counted(&project.store, |_| Ok(())).unwrap();
        drop(project);
        let projects = Arc::new(OpenProjects::new(
            Arc::new(move |root: &Path| open_indexed_project_over(root, &[base_root.clone()])), None,
        ).with_status_opener(Arc::new(move |root, folder| {
            Ok(Arc::new(open_status_project(root, &[status_base.clone()], folder, None)?))
        })));
        let request = CliCommandRequest {
            command: "status".into(), args: vec!["-j".into()], launch_dir: root.clone(),
            start: root.clone(), start_is_root: false, folder: None,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)), env: Default::default(), stdin: None,
        };
        let answer = StatusCliCommand::default().answer(&CliCommandCall {
            status_registry: None, index_built: None, request: &request, index_root: root, projects, layer_state: None, queue_place: None,
            rebuild_in_progress: false, fresh_sync: None, savings: None,
            deadline: Deadline::after(Arc::new(RealClock), Duration::from_secs(2)), not_read_in_time: vec![],
        });
        assert_eq!(answer.exit_code, 0, "pending={pending}: {answer:?}");
        let value: serde_json::Value = serde_json::from_str(&answer.stdout).unwrap();
        let folded = value["index"]["pendingRefs"].as_u64().unwrap_or_else(|| panic!("pending={pending}: {value}"));
        assert_eq!(value["index"]["pendingRefs"], serde_json::json!(waiting), "pending={pending}: {value}");
        if pending == 0 {
            assert_eq!(folded, 0, "{value}");
        } else {
            assert!(folded > 0, "{value}");
        }
        let reason = value["completeness"]["reasons"].as_array().unwrap().iter()
            .find(|reason| reason["kind"] == "incomplete-index").unwrap();
        let detail = reason["detail"].as_str().unwrap();
        let prefix = format!("the index's last build or sync did not finish in {}, and a sync is finishing it", base.root().display());
        let expected = match folded {
            0 => prefix,
            1 => format!("{prefix}: 1 reference waits for resolution"),
            n => format!("{prefix}: {n} references wait for resolution"),
        };
        assert_eq!(detail, expected, "pending={pending}: {value}");
    }
}
