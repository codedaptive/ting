mod changed_repo;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::builder::{PathsSync, RefusalReason, RefusedPath};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::{FileRecord, Language};
use ::store::location::database_path;
use ::store::{Store, StoreBatch};
use ::tool_changed::handlers::xiu_changed::{changed_definition, handle_changed, ChangedTool};
use ::tool_support::registry::ProjectTool;
use serde_json::{json, Value};

use crate::changed_repo::IndexedRepo;

struct PathsFreshSync {
    result: Result<PathsSync, FreshSyncError>,
    asked: Mutex<Vec<Vec<String>>>,
    roots: Mutex<Vec<PathBuf>>,
}

impl FreshSync for PathsFreshSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.asked.lock().unwrap().push(paths.to_vec());
        self.result.clone()
    }
}

/// A builder that finishes an index job writing a record for `src/a.rs` with the supplied hash.
struct WritingFreshSync(&'static str);

const ALPHA: &str = "fn alpha() {}\n";

impl FreshSync for WritingFreshSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn sync_paths(&self, root: &Path, _paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        let record = FileRecord {
            path: "src/a.rs".into(),
            content_hash: self.0.into(),
            language: Language::Rust,
            size: ALPHA.len() as u64,
            modified_at: 1_700_000_000_000,
            indexed_at: 1_700_000_000_000,
            node_count: 0,
            errors: None,
            generated: Some(false),
        };
        let store = Store::open_writer(&database_path(root)).unwrap();
        store
            .finish_index_job(&StoreBatch { files: &[record], ..StoreBatch::default() }, &[], 1_700_000_000_000)
            .unwrap();
        store.close().unwrap();
        Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 })
    }
}

fn changed_tool() -> ChangedTool {
    ChangedTool {
        project: ProjectTool {
            name: "changed",
            definition: changed_definition,
            answer: handle_changed,
            worktree_notice: false,
        },
    }
}

mod outcomes;
mod state;
