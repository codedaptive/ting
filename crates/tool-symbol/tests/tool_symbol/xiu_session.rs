use tool_protocol::{FreshSync, FreshSyncError, ProjectHandle, ToolResult};
use tool_symbol::handlers::xiu_symbol::{answer_symbol, answer_symbols_in};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::Value;

use crate::indexed_repo::IndexedRepo;

pub const ALPHA: &str = "fn alpha() {}\n";
pub const SHIFTED: &str = "\n\nfn alpha() {}\n";
pub const ALPHA_HASH: &str = "960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a";
pub const SHIFTED_HASH: &str = "bdbb1a320aa47c4cc9fcf49b4f3fc5b954362381069ddaf9219ef9ecc4eeaf3c";

pub fn call(repo: &IndexedRepo, args: Value, sync: Option<&dyn FreshSync>) -> ToolResult {
    let args = args.as_object().unwrap();
    let result = if args.contains_key("file") {
        answer_symbols_in(&repo.project, args, sync)
    } else {
        answer_symbol(&repo.project, args, sync)
    };
    assert_eq!(result.content.len(), 1);
    result
}

pub fn text(repo: &IndexedRepo, args: Value, sync: Option<&dyn FreshSync>) -> String {
    let result = call(repo, args, sync);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

pub struct SyncingFreshSync<'a>(pub Mutex<Vec<PathBuf>>, pub &'a IndexedRepo);

impl FreshSync for SyncingFreshSync<'_> {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        assert_eq!(root, self.1.root());
        let (files, nodes) = crate::indexed_repo::rows(root);
        let old = self.1.project.graph().all_files().unwrap();
        if files == old { return Ok(0); }
        Ok(self.1.project.finish(&graph_api::StoreBatch {
            nodes: &nodes, files: &files, ..Default::default()
        }) as usize)
    }
}

pub struct MissedFreshSync {
    pub result: Result<usize, FreshSyncError>,
    pub roots: Mutex<Vec<PathBuf>>,
}

impl MissedFreshSync {
    pub fn new(result: Result<usize, FreshSyncError>) -> Self {
        Self {
            result,
            roots: Mutex::new(Vec::new()),
        }
    }
}

impl FreshSync for MissedFreshSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.result.clone()
    }
}
