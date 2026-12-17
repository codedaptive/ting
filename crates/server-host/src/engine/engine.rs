//! The state one server shares between its sessions.

use super::BuilderGuidance;
use crate::builder::ProjectBuilder;
use crate::maintenance::LastCall;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::sync::{Arc, Mutex};

/// The heavyweight, shared part of a server (the fork's `MCPEngine`): the tool registry, the open-project
/// table, the latest client activity, and the index builder when it has one. The machine server makes one and
/// every connection's session serves from it; the proxy's handshake session has one of its own that opens
/// nothing. A session keeps only what is its client's: its anchor, focus, allowlist and opaque tool state.
pub struct Engine {
    pub(crate) state_dir: Option<std::path::PathBuf>,
    pub registry: Arc<ToolRegistry>,
    pub projects: Arc<OpenProjects>,
    /// Shared client activity for the machine server's maintenance quiet deadline.
    pub last_call: Arc<LastCall>,
    /// Asked to `ensure` when a call's index is not already open and held, or may need a seed or rebuild.
    /// None: no builder, every call is answered from whatever index exists.
    pub builder: Option<Arc<dyn ProjectBuilder>>,
    /// Shared across sessions; the protocol bounds each map before inserting a new lifecycle note.
    pub(crate) builder_guidance: Mutex<BuilderGuidance>,
}
