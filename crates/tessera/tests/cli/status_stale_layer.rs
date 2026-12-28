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
use store::{LayeredStore, Store, StoreBatch};
use tool_support::project::open_indexed_project_over::open_indexed_project_over;
use tool_support::project::test_project::{file_record, node, TestProject};

struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

#[test]
fn zit_status_on_a_stale_layer_answers_the_catch_up_line() {
    let nodes = [node("target", NodeKind::Function, "base.rs", Language::Rust)];
    let base = TestProject::with_rows("status-stale-base", &nodes, &[], &[file_record("base.rs", Language::Rust, 1)], false);
    let overlay = TempDir::new("status-stale-layer");
    let layer = LayeredStore::create(
        &database_path(&overlay.path),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
    drop(layer);
    let writer = Store::open_writer(&database_path(base.root())).unwrap();
    let nodes = [node("later", NodeKind::Function, "later.rs", Language::Rust)];
    writer.finish_index_job(&StoreBatch {
        nodes: &nodes, files: &[file_record("later.rs", Language::Rust, 1)], ..StoreBatch::default()
    }, &[], 0).unwrap();
    writer.close().unwrap();

    let root = overlay.path.canonicalize().unwrap();
    let base_root = base.root().to_path_buf();
    let status_base = base_root.clone();
    let projects = Arc::new(OpenProjects::new(
        Arc::new(move |root: &Path| open_indexed_project_over(root, &[base_root.clone()])), None,
    ).with_status_opener(Arc::new(move |root, folder| {
        Ok(Arc::new(open_status_project(root, &[status_base.clone()], folder, None)?))
    })));
    let guidance = format!("The index layer for {} is being brought up to date over its base's new revision, so it has no answer yet: call again shortly.", root.display());
    for json in [false, true] {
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
            assert_eq!(value["message"], guidance);
            assert_eq!(value["projectPath"], root.to_str().unwrap());
            assert!(value["index"].is_object(), "{value}");
            assert_eq!(value["index"]["storeFormat"], store::schema::STORE_SCHEMA_VERSION, "{value}");
            assert_eq!(value.get("lineage"), Some(&serde_json::Value::Null), "{value}");
            if let Some(unread) = value.get("notReadInTime").and_then(|v| v.as_array()) {
                for part in ["lineage", "index", "storeFormat"] {
                    assert!(!unread.iter().any(|v| v == part), "{value}");
                }
            }
            for key in ["fileCount", "pendingChanges", "notReadInTime"] {
                assert!(value.get(key).is_none(), "{key}: {value}");
            }
        } else {
            assert!(answer.stdout.lines().any(|line| line == guidance), "{answer:?}");
            assert!(answer.stdout.lines().any(|line| line == "**Lineage:** not read (no registry, another format, or busy)"), "{answer:?}");
            assert!(answer.stdout.lines().any(|line| line == format!("Format:  {}", store::schema::STORE_SCHEMA_VERSION)), "{answer:?}");
            assert!(!answer.stdout.contains("Not read in time"), "{answer:?}");
        }
    }
}
