use ::tool_protocol::PathsSync;
use index_data::SyncResult;
use tool_protocol::FreshSync;
use ::watch_sync::WatchSyncError;
use server_host_builder::builder::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Records each folder-form call as `<method> <root> <folder>`, the folder `-` for None.
#[derive(Default)]
struct FolderBuilder(Mutex<Vec<String>>);

impl FolderBuilder {
    fn record(&self, method: &str, root: &Path, folder: Option<&str>) {
        self.0.lock().unwrap().push(format!("{method} {} {}", root.display(), folder.unwrap_or("-")));
    }
}

impl ProjectBuilder for FolderBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        panic!("a new_in handle asks ensure_in")
    }

    fn ensure_in(&self, project_path: &Path, _: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        self.record("ensure_in", project_path, folder);
        ProjectEnsureOutcome::default()
    }

    fn sync_in(&self, root: &Path, folder: Option<&str>) -> Option<Result<Option<SyncResult>, WatchSyncError>> {
        self.record("sync_in", root, folder);
        Some(Ok(None))
    }

    fn sync_paths_in(
        &self,
        root: &Path,
        _: &[String],
        folder: Option<&str>,
    ) -> Option<Result<PathsSync, WatchSyncError>> {
        self.record("sync_paths_in", root, folder);
        Some(Ok(PathsSync { accepted: vec![], refused: vec![], changed: 0 }))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

mod integration {
    use super::*;

    #[test]
    fn new_in_asks_every_builder_call_in_its_folder() {
        let rows: [(&str, Option<String>, [&str; 3]); 2] = [
            (
                "a named folder",
                Some(".custom".into()),
                ["ensure_in /r .custom", "sync_in /r .custom", "sync_paths_in /r .custom"],
            ),
            ("the server's own folder", None, ["ensure_in /r -", "sync_in /r -", "sync_paths_in /r -"]),
        ];
        for (case, folder, expected) in rows {
            let builder = Arc::new(FolderBuilder::default());
            let handle = BuilderFreshSync::new_in(builder.clone(), folder);
            handle.hold(Path::new("/r"));
            assert_eq!(handle.sync_now(Path::new("/r")), Ok(0), "{case}");
            assert!(handle.sync_paths(Path::new("/r"), &["a.rs".to_string()]).is_ok(), "{case}");
            assert_eq!(*builder.0.lock().unwrap(), expected, "{case}");
        }
    }
}
