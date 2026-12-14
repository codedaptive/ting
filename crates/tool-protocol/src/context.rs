//! Repository boundary and session services available to tools.

use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The listing policy the session applies to the registered tools.
pub trait ToolListing: Send + Sync {
    /// Whether the session lists this exact tool name.
    fn is_listed(&self, name: &str) -> bool;
}

/// An open project shared by the calls using it.
pub trait ProjectHandle: Any + Send + Sync {
    /// The canonical root the project was opened for.
    fn root(&self) -> &Path;

    /// The graph opened for this root.
    fn index(&self) -> &dyn graph_api::IndexRead;

    /// Visit the resolver view once and report any graph error it encountered.
    fn with_resolution(&self, visit: &mut dyn FnMut(&dyn resolve_base_model::context::ResolutionContext))
        -> Result<(), String>;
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
