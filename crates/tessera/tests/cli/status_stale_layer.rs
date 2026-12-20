// codechi:test zit

use ::builder::registry::{register_project, ProjectKind, RegisterOptions};
use cli_index::StatusCliCommand;
use cli_support::{GlyphChoice, ASCII_GLYPHS};
use server_core::deadline::{Clock, Deadline};
use server_core::projects::OpenProjects;
use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
use shared::test_support::TempDir;
use shared::{Language, NodeKind};
use std::sync::Arc;
use std::time::{Duration, Instant};
use store::location::database_path;
use store::{LayeredStore, Store, StoreBatch};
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
    let root = overlay.path.canonicalize().unwrap();
    let state = TempDir::new("status-stale-state");
    register_project(&state.path, &root, &RegisterOptions {
        base: Some(base.root().canonicalize().unwrap().display().to_string()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    }).unwrap();
    let layer = LayeredStore::create(
        &database_path(&root),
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

    let projects = Arc::new(
        OpenProjects::new(Arc::new(|_| Err("status must use its own opener".into())), None)
            .with_status_opener(cli_host::status_opener(&state.path)),
    );
    let guidance = format!("The index layer for {} is being brought up to date over its base's new revision, so it has no answer yet: call again shortly.", root.display());
    for json in [false, true] {
        let request = CliCommandRequest {
            command: "status".into(),
            args: if json { vec!["-j".into()] } else { vec![] },
            launch_dir: root.clone(), start: root.clone(), start_is_root: false, folder: None,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)), env: Default::default(), stdin: None,
        };
        let answer = StatusCliCommand::default().answer(&CliCommandCall {
            request: &request, index_root: root.clone(), projects: projects.clone(), layer_state: None,
            queue_place: None, rebuild_in_progress: false, fresh_sync: None, savings: None,
            deadline: Deadline::after(Arc::new(RealClock), Duration::from_secs(2)), not_read_in_time: vec![],
        });
        assert_eq!(answer.exit_code, 0, "json={json}: {answer:?}");
        if json {
            let value: serde_json::Value = serde_json::from_str(&answer.stdout).unwrap();
            assert_eq!(value["message"], guidance);
            assert_eq!(value["projectPath"], root.to_str().unwrap());
        } else {
            assert!(answer.stdout.lines().any(|line| line == guidance), "{answer:?}");
        }
    }
}
