use super::writer::reply;
use ::builder::SeedOutcome;
use index_data::SyncResult;
use project_fake::open_fake_project;
use server_core::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::watch_sync::WatchSyncError;
use serde_json::json;
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// A builder that answers `NotHeld` for a root until `ensure` has been asked for it; then, when `holds`, `sync`.
struct HoldingBuilder {
    holds: bool,
    sync: SyncResult,
    ensured: Mutex<Vec<(PathBuf, PathBuf)>>,
}

impl ProjectBuilder for HoldingBuilder {
    fn ensure(&self, root: &Path, anchor: &Path) -> ProjectEnsureOutcome {
        self.ensured.lock().unwrap().push((root.to_owned(), anchor.to_owned()));
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn sync(&self, root: &Path) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        let ensured = self.ensured.lock().unwrap().iter().any(|(held, _)| held == root);
        Some(if self.holds && ensured {
            Ok(Some(self.sync.clone()))
        } else {
            Err(WatchSyncError::NotHeld("not held".into()))
        })
    }
    fn seed(&self, _: &Path) -> Option<SeedOutcome> {
        None
    }
}

#[test]
fn sync_of_a_root_not_held_asks_the_builder_to_hold_it_then_syncs_again() {
    let sync = json!({
        "success": true, "cancelled": false, "filesChecked": 2, "added": ["a.rs"], "modified": [], "removed": [],
        "unchanged": 1, "failed": [], "nodesRemoved": 0, "edgesReattached": 0, "referencesResurrected": 0,
        "extraction": {
            "success": true, "cancelled": false, "filesDiscovered": 1, "filesIndexed": 1, "filesUnsupported": 0,
            "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 2, "edgesCreated": 1, "referencesStored": 0,
            "errors": [], "resolutionError": null, "totalMs": 1.5, "warnings": []
        },
        "warnings": []
    });
    let rows = [
        ("held once asked", true, json!({"routed":true,"result":{"filesChanged":1,"sync":sync.clone()}})),
        ("never held", false, json!({"routed":false,"reason":"the index builder does not hold the root"})),
    ];
    for (case, holds, expected) in rows {
        let builder = Arc::new(HoldingBuilder {
            holds,
            sync: serde_json::from_value(sync.clone()).unwrap(),
            ensured: Mutex::new(Vec::new()),
        });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        assert_eq!(reply(&session, json!({"root":"/r","op":"sync"}))["result"], expected, "{case}");
        assert_eq!(*builder.ensured.lock().unwrap(), vec![(PathBuf::from("/r"), PathBuf::from("/r"))], "{case}");
    }
}
