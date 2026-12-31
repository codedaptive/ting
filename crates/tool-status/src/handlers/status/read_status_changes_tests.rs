// codechi:test rit
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ::server_core::projects::ProjectHandle;
use ::store::location::database_path;
use ::store::StoreBatch;
use ::store::StoreError;
use ::repo_state::ChangesSinceIndexOptions;
use ::repo_state::PendingChangeCounts;
use ::tool_support::project::test_project::TestProject;

use super::change_counts::ChangeCounts;
use super::read_status_changes::read_status_changes;
use super::render_status::render_status;
use super::status_facts::StatusFacts;

const UNKNOWN_LINE: &str = "**Changes since index:** unknown (measurement timed out or failed; do not assume the index is current)";

fn measured(added: usize, modified: usize, removed: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        modified,
        removed,
    }
}

fn unreadable() -> StoreError {
    StoreError::Unreadable {
        path: PathBuf::from("index.db"),
        reason: "the test's failed measurement".into(),
    }
}

fn status_text(changes: Option<ChangeCounts>) -> String {
    render_status(
        &StatusFacts {
            changes,
            ..StatusFacts::default()
        },
        None,
    )
}

#[test]
fn rit_tools_status_changes_seam_hands_the_measurement_the_trusted_root_reader_and_no_config_defaults() {
    let project = TestProject::new("status-changes-seam-inputs", &[], false);
    let opened = project.open();
    let changes = read_status_changes(&opened, |root, store, options| {
        let defaults = ChangesSinceIndexOptions::default();
        assert_eq!(root, ProjectHandle::root(&opened));
        assert_eq!(store.path(), opened.graph().store().path());
        assert_eq!(store.path(), database_path(root).as_path());
        let batch = StoreBatch {
            nodes: &[],
            edges: &[],
            references: &[],
            files: &[],
        };
        assert!(
            matches!(store.write_batch(&batch), Err(StoreError::ReadOnly)),
            "the measurement's store must be a reader"
        );
        assert_eq!(options.scan, defaults.scan);
        assert_eq!(options.timeout, defaults.timeout);
        let sampled = (options.clock)();
        assert!(
            sampled <= Instant::now()
                && Instant::now().duration_since(sampled) < Duration::from_secs(60)
        );
        Ok(Some(PendingChangeCounts::default()))
    });
    assert_eq!(changes, Some(ChangeCounts::default()));
}

#[test]
fn rit_tools_status_changes_seam_maps_each_measured_count_to_its_own_field() {
    let project = TestProject::new("status-changes-seam-fields", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Ok(Some(measured(2, 1, 3))));
    assert_eq!(
        changes,
        Some(ChangeCounts {
            added: 2,
            modified: 1,
            removed: 3
        })
    );
}

#[test]
fn rit_tools_status_changes_seam_keeps_a_measured_zero_as_counts_not_unknown() {
    let project = TestProject::new("status-changes-seam-zero", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Ok(Some(measured(0, 0, 0))));
    assert_eq!(changes, Some(ChangeCounts::default()));
}

#[test]
fn rit_tools_status_changes_seam_maps_no_answer_to_unknown() {
    let project = TestProject::new("status-changes-seam-none", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Ok(None));
    assert_eq!(changes, None);
}

#[test]
fn rit_tools_status_changes_seam_maps_a_failed_measurement_to_unknown() {
    let project = TestProject::new("status-changes-seam-err", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Err(unreadable()));
    assert_eq!(changes, None);
}

#[test]
fn rit_tools_status_changes_seam_renders_the_counts_or_the_unknown_line() {
    let project = TestProject::new("status-changes-seam-render", &[], false);
    let opened = project.open();
    let counted = read_status_changes(&opened, |_, _, _| Ok(Some(measured(2, 1, 3))));
    assert!(status_text(counted)
        .contains("\n**Changes since index:** 2 added, 1 modified, 3 removed\n"));
    let none = read_status_changes(&opened, |_, _, _| Ok(None));
    assert!(status_text(none).contains(&format!("\n{UNKNOWN_LINE}\n")));
    let failed = read_status_changes(&opened, |_, _, _| Err(unreadable()));
    assert!(status_text(failed).contains(&format!("\n{UNKNOWN_LINE}\n")));
}

// Real project and real measurement: integration.
mod integration {
    use super::*;

    #[test]
    fn rit_tools_status_changes_excludes_configured_folder_from_added_count() {
        let project = TestProject::new("status-changes-scan-config", &[], false);
        std::fs::write(project.root().join(::source_files::PROJECT_CONFIG_FILENAME), r#"{"exclude":["generated/"]}"#).unwrap();
        std::fs::create_dir_all(project.root().join("generated")).unwrap();
        std::fs::write(project.root().join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(project.root().join("generated/output.rs"), "fn output() {}\n").unwrap();

        let opened = project.open();
        let changes = read_status_changes(&opened, |root, store, options| {
            ::repo_state::changes_since_index(root, store, options)
        })
        .expect("measurement returns counts");
        assert_eq!(changes.added, 1);
    }
}
