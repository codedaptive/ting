// codechi:test zit

use cli_index::StatusCliCommand;
use cli_support::{GlyphChoice, ASCII_GLYPHS};
use server_core::deadline::{Clock, Deadline};
use server_core::projects::{open_status_project, OpenProjects};
use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use shared::test_support::TempDir;
use shared::{Language, NodeKind};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use store::location::database_path;
use store::{IndexCompletion, LayeredStore, MetadataWrites, Store, StoreBatch};
use tool_support::project::open_indexed_project_over::open_indexed_project_over;
use tool_support::project::test_project::{file_record, node, TestProject};

struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

#[test]
fn zit_status_over_an_incomplete_base_never_says_complete() {
    let nodes = [node("target", NodeKind::Function, "base.rs", Language::Rust)];
    let base = TestProject::with_rows("status-incomplete-base", &nodes, &[], &[file_record("base.rs", Language::Rust, 1)], false);
    let base_db = database_path(base.root());
    let writer = Store::open_writer(&base_db).unwrap();
    writer.set_metadata(::index::INDEX_STATE_KEY, "complete", 1_000).unwrap();
    writer.close().unwrap();

    let overlay = TempDir::new("status-incomplete-layer");
    let layer = LayeredStore::create(&database_path(&overlay.path), Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
    layer.set_metadata(::index::INDEX_STATE_KEY, "complete", 1_000).unwrap();
    layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
    drop(layer);
    let writer = Store::open_writer(&base_db).unwrap();
    writer.begin_index_job(2_000).unwrap();
    assert_eq!(writer.own_completion().unwrap(), IndexCompletion::Incomplete);
    writer.close().unwrap();

    let layer = LayeredStore::open_reader(&database_path(&overlay.path), Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(::index::read_index_build_facts(&layer).unwrap().state, Some(::index::IndexState::Complete));
    drop(layer);

    let root = overlay.path.canonicalize().unwrap();
    let base_folder = base.root().to_path_buf();
    let base_root = base_folder.clone();
    let status_base = base_root.clone();
    let projects = Arc::new(OpenProjects::new(
        Arc::new(move |root: &Path| open_indexed_project_over(root, &[base_root.clone()])), None,
    ).with_status_opener(Arc::new(move |root, folder| {
        Ok(Arc::new(open_status_project(root, &[status_base.clone()], folder, None)?))
    })));
    for json in [true, false] {
        let request = CliCommandRequest {
            command: "status".into(),
            args: if json { vec!["-j".into()] } else { vec![] },
            launch_dir: root.clone(), start: root.clone(), start_is_root: false, folder: None,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)), env: Default::default(), stdin: None,
        };
        let answer = StatusCliCommand::default().answer(&CliCommandCall {
            status_registry: None,
            request: &request, index_root: root.clone(), projects: projects.clone(), layer_state: None,
            queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None, savings: None,
            deadline: Deadline::after(Arc::new(RealClock), Duration::from_secs(2)), not_read_in_time: vec![],
        });
        assert_eq!(answer.exit_code, 0, "json={json}: {answer:?}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&answer.stdout).unwrap();
            assert_eq!(value.get("lineage"), Some(&serde_json::Value::Null), "{value}");
            if let Some(unread) = value.get("notReadInTime").and_then(|v| v.as_array()) {
                assert!(!unread.iter().any(|v| v == "lineage"), "{value}");
            }
            assert_eq!(value["index"]["state"], serde_json::Value::Null, "{value}");
            assert!(value["completeness"]["reasons"].as_array().unwrap().iter()
                .any(|reason| reason["kind"] == "incomplete-index"), "{value}");
            assert!(value["completeness"]["reasons"].as_array().unwrap().iter().any(|reason| {
                reason["kind"] == "incomplete-index"
                    && reason["detail"].as_str().unwrap().contains(&format!(" in {}", base_folder.display()))
            }), "{value}");
        } else {
            assert!(answer.stdout.lines().any(|line| line == "**Lineage:** not read (no registry, another format, or busy)"), "{answer:?}");
            assert!(answer.stdout.lines().any(|line| {
                line.contains("May be missing edges:") && line.contains(&format!(" in {}", base_folder.display()))
            }), "{answer:?}");
            assert!(!answer.stdout.lines().any(|line| line.contains("complete, built with")), "{answer:?}");
            assert!(!answer.stdout.lines().filter_map(|line| line.strip_prefix("Index:"))
                .any(|state| state.trim_start().split([',', ' ']).next() == Some("complete")), "{answer:?}");
        }
    }
}
