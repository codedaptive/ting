use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::index::{sync_repo, IndexOptions, NoSearchSink};
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::{FreshSync, FreshSyncError, SessionCall, Tool, ToolCall, ToolResult};
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::registry::ProjectTool;
use ::tool_symbol::handlers::xiu_symbol::{
    handle_symbol, handle_symbols_in, symbol_definition, symbols_in_definition, SymbolTool, SymbolsInTool,
};
use serde_json::Value;

use crate::indexed_repo::IndexedRepo;

pub const ALPHA: &str = "fn alpha() {}\n";
pub const SHIFTED: &str = "\n\nfn alpha() {}\n";
pub const ALPHA_HASH: &str = "960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a";
pub const SHIFTED_HASH: &str = "bdbb1a320aa47c4cc9fcf49b4f3fc5b954362381069ddaf9219ef9ecc4eeaf3c";

pub fn symbol_tool() -> SymbolTool {
    SymbolTool {
        project: ProjectTool {
            name: "symbol",
            definition: symbol_definition,
            answer: handle_symbol,
            worktree_notice: false,
        },
    }
}

pub fn symbols_in_tool() -> SymbolsInTool {
    SymbolsInTool {
        project: ProjectTool {
            name: "symbols_in",
            definition: symbols_in_definition,
            answer: handle_symbols_in,
            worktree_notice: false,
        },
    }
}

pub fn call(repo: &IndexedRepo, tool: &dyn Tool, args: Value, sync: Option<&dyn FreshSync>) -> ToolResult {
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: Vec::new(),
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    let result = match sync {
        Some(sync) => {
            let slot = Mutex::new(None);
            let allowlist = ToolAllowlist::default();
            let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(sync);
            tool.call_in_session(&call, &session).unwrap()
        }
        None => tool.call(&call).unwrap(),
    };
    assert_eq!(result.content.len(), 1);
    result
}

pub fn text(repo: &IndexedRepo, tool: &dyn Tool, args: Value, sync: Option<&dyn FreshSync>) -> String {
    let result = call(repo, tool, args, sync);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[derive(Default)]
pub struct SyncingFreshSync(pub Mutex<Vec<PathBuf>>);

impl FreshSync for SyncingFreshSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        let store = Store::open_writer(&database_path(root)).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        let options = IndexOptions {
            threads: 1,
            ..IndexOptions::default()
        };
        let synced = sync_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        store.close().map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        Ok(synced.added.len() + synced.modified.len() + synced.removed.len())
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
