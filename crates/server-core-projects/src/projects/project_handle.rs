use std::path::Path;
use std::sync::Arc;
use tool_protocol::ProjectHandle;

/// Opens the project at a canonical root, or says why it cannot (the message is the caller's answer). Shared
/// by every session of a server, so it is `Send + Sync`.
pub type ProjectOpener = Arc<dyn Fn(&Path) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;

/// Opens the project at a canonical root from the data folder named by the second argument (a plain folder name,
/// as `CCTING_DIR` carries it), or says why it cannot (the message is the caller's answer). Shared by every
/// session of a server, so it is `Send + Sync`.
pub type ProjectOpenerIn =
    Arc<dyn Fn(&Path, &str) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;
