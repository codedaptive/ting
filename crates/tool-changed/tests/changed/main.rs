mod changed_repo;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::tool_protocol::{PathsSync, RefusalReason, RefusedPath};
use ::tool_protocol::{FreshSync, FreshSyncError};
use ::shared_model::{FileRecord, Language};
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
struct WritingFreshSync<'a>(&'static str, &'a project_fake::FakeProject);

const ALPHA: &str = "fn alpha() {}\n";

impl FreshSync for WritingFreshSync<'_> {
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
        assert_eq!(root, self.1.root);
        assert!(self.1.finish(&graph_data::StoreBatch { files: &[record], ..Default::default() }));
        Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 })
    }
}

mod outcomes;
mod state;
