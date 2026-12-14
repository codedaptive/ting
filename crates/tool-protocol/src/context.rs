//! Repository boundary and session services available to tools.

use graph_api::{GraphError, LayerId, LayerState};
use store_types::StateRead;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The listing policy the session applies to the registered tools.
pub trait ToolListing: Send + Sync {
    /// Whether the session lists this exact tool name.
    fn is_listed(&self, name: &str) -> bool;
}

/// An open project shared by the calls using it.
pub trait ProjectHandle: graph_lookup::SymbolLookupHost + Send + Sync {
    /// The canonical root the project was opened for.
    fn root(&self) -> &Path;

    /// The graph reads for this open project.
    fn graph(&self) -> &dyn graph_api::ProjectGraph;

    /// The source reads for this open project.
    fn sources(&self) -> &dyn source_api::SourceAccess;

    /// The search reads for this open project.
    fn search(&self) -> &dyn search_api::SearchRead;

    /// Node ids held above the bottom layer, or an empty list for a plain index.
    fn layer_ids(&self) -> Result<Arc<Vec<String>>, String>;

    /// The ordered reads used by graph algorithms.
    fn reader(&self) -> &dyn graph_reader::GraphReader;
    /// The index file whose size and modification time describe this project.
    fn db_path(&self) -> &Path;
    /// Whether this index overlays a base.
    fn has_base(&self) -> bool;
    /// Current size of the project database, or zero if unavailable.
    fn db_size_bytes(&self) -> u64;
    /// Current byte size of the index write-ahead log.
    fn wal_size_bytes(&self) -> u64;
    /// Completion mark of the latest index job.
    fn completion(&self) -> Result<graph_api::IndexCompletion, GraphError>;
    /// Whether the index was copied in and still needs catch-up.
    fn copied_in(&self) -> Result<bool, GraphError>;
    /// Take the first failure recorded by an algorithm and clear the slot.
    fn take_error(&self) -> Option<GraphError>;
    /// Keep the first algorithm failure until it is taken.
    fn record_error(&self, error: GraphError);
    /// Repeat the operation if the index moves and report the observed layer states.
    fn snapshot(&self, read: &mut dyn FnMut()) -> Result<StateRead<()>, GraphError>;
    /// Identify the stale layer and current stack, if a pin no longer matches.
    fn stale_layer_states(&self) -> Option<(LayerId, Vec<LayerState>)>;
    /// Pair failed references with their source definitions by full name.
    fn failed_references_with_full_name(&self, names: &[&str])
        -> Result<Vec<(shared_model::UnresolvedReference, shared_model::Node)>, GraphError>;
}

impl dyn ProjectHandle + '_ {
    /// Finish a tool call without leaving a graph failure for the next user of a shared project.
    pub fn answer<T>(&self, read: impl FnOnce(&dyn ProjectHandle) -> T) -> T {
        let result = read(self);
        let _ = self.take_error();
        result
    }

    /// Keep only the settled attempt, giving its first graph error priority over the answer.
    pub fn read_state<T>(&self, mut read: impl FnMut(&dyn ProjectHandle) -> Result<T, GraphError>)
        -> Result<StateRead<T>, GraphError>
    {
        let mut last = None;
        let state = self.snapshot(&mut || {
            let result = read(self);
            last = Some(self.take_error().map_or(result, Err));
        })?;
        match state {
            StateRead::Read { states, .. } => {
                let value = last.ok_or_else(|| GraphError::Backend("snapshot skipped its read".into()))??;
                Ok(StateRead::Read { value, states })
            }
            StateRead::Unsettled { states } => Ok(StateRead::Unsettled { states }),
        }
    }

}

/// Opens projects without exposing the server's cache or its lifecycle controls.
pub trait Projects: Send + Sync {
    /// Opens the root in the serving process's data folder or returns the opener's message.
    fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String>;

    /// Opens the root in the request's folder, using the root's default when unset.
    fn open_in(&self, root: &Path, folder: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String>;
}

/// The repository a session answers for (spec item 4), resolved from its launch directory by
/// `resolve_repo_anchor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoAnchor {
    /// Realpath of the launch directory; a relative `projectPath` resolves against it.
    pub launch_dir: PathBuf,
    /// Git worktree root of `launch_dir` (realpath), or `launch_dir` itself when it is not in git.
    pub root: PathBuf,
    /// Canonical git common dir, shared by every worktree of the repository; None outside git.
    pub common_dir: Option<PathBuf>,
}
