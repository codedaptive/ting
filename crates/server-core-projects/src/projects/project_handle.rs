//! What the open-project table holds for one project.

use std::any::Any;
use std::path::Path;
use std::sync::Arc;

/// One open project: the tools lane's `IndexedProject`, or the stand-in `FakeProject`. Closing is
/// dropping: the table drops its reference when it lets go, and the handle closes when the last call using it
/// has finished with it, so a close never pulls a project from under a running call.
///
/// `Any` is a supertrait so a caller can reach the concrete handle through `project_as_any` and a downcast,
/// without each implementation writing an `as_any` method; it requires every implementation to be `'static`.
pub trait ProjectHandle: Any + Send + Sync {
    /// The canonical root the project was opened for.
    fn root(&self) -> &Path;
}

/// Opens the project at a canonical root, or says why it cannot (the message is the caller's answer). Shared
/// by every session of a server, so it is `Send + Sync`.
pub type ProjectOpener = Arc<dyn Fn(&Path) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;

/// Opens the project at a canonical root from the data folder named by the second argument (a plain folder name,
/// as `CCTING_DIR` carries it), or says why it cannot (the message is the caller's answer). Shared by every
/// session of a server, so it is `Send + Sync`.
pub type ProjectOpenerIn =
    Arc<dyn Fn(&Path, &str) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;
