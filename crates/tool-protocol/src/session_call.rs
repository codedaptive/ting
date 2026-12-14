//! Trusted session context supplied separately from a tool's wire arguments.

use super::FreshSync;
use crate::{SavingsSession, ToolListing};
use std::any::Any;
use std::path::Path;
use std::sync::Mutex;

/// Context borrowed for one tool invocation. The session owns the slot, so neither this context nor its
/// slot reference can outlive that session. The server does not inspect or persist the stored value.
pub struct SessionCall<'a> {
    /// One initially empty slot per session. Tools lock it and store/downcast their own `Send + Sync` type;
    /// sharing the engine or project table does not share this slot with another session.
    pub session_state: &'a Mutex<Option<Box<dyn Any + Send + Sync>>>,
    /// Whether this session's engine has a builder, independent of any client-supplied argument.
    pub has_builder: bool,
    /// This session's listing and call policy, independent of wire arguments and the shared registry.
    pub allowlist: &'a dyn ToolListing,
    /// A handle that syncs a root on demand, when this session's engine has a builder to do it; `None` otherwise.
    pub fresh_sync: Option<&'a dyn FreshSync>,
    /// The index root picked for a CLI command's tool call (server spec rule 39, fourth bullet): the nearest
    /// initialized index at or above its start; `blast` and `orphans` also apply their nested-repo check.
    /// `Some` only on the CLI's control connection, set by the server's control handler; never on an MCP session and
    /// never taken from a tool's wire arguments. A tool that finds it `Some` answers from that root in place of its
    /// own selection. The type does not enforce this: `with_cli_index_root` is public, so the server keeps the field
    /// off MCP sessions by convention.
    pub cli_index_root: Option<&'a Path>,
    /// The data folder the CLI's raw `CCTING_DIR` names for a CLI command's tool call (server spec rule 39):
    /// `None` when the CLI had it unset, which resolves per root (as `Projects::open_in(root, None)` does),
    /// never as the server's own setting. Always `None` on an MCP session. The tools that open an index
    /// (`answer_call`, grep) read it through `project_roots::call_data_folder` and open `cli_index_root` with
    /// `open_in(root, cli_folder)`.
    pub cli_folder: Option<&'a str>,
    /// This session's tokens-saved state (`with_savings` lends it); `None`: no session state is reachable.
    pub savings: Option<&'a dyn SavingsSession>,
}

impl<'a> SessionCall<'a> {
    /// A session context carrying the given session slot, builder flag and allowlist as they are, no fresh-sync
    /// handle (`with_fresh_sync` lends one), no CLI index root (`with_cli_index_root` lends one), no CLI data
    /// folder (`with_cli_folder` lends one) and no savings session (`with_savings` lends one).
    pub fn new(
        session_state: &'a Mutex<Option<Box<dyn Any + Send + Sync>>>,
        has_builder: bool,
        allowlist: &'a dyn ToolListing,
    ) -> Self {
        Self {
            session_state,
            has_builder,
            allowlist,
            fresh_sync: None,
            cli_index_root: None,
            cli_folder: None,
            savings: None,
        }
    }

    /// The same session context, now carrying the data folder the CLI's raw `CCTING_DIR` names (`None` when the
    /// CLI had it unset).
    pub fn with_cli_folder(self, folder: Option<&'a str>) -> Self {
        Self {
            cli_folder: folder,
            ..self
        }
    }

    /// The same session context, now carrying the index root picked for the CLI command.
    pub fn with_cli_index_root(self, root: &'a Path) -> Self {
        Self {
            cli_index_root: Some(root),
            ..self
        }
    }

    /// The same session context, now lending `fresh_sync` to the tool.
    pub fn with_fresh_sync(self, fresh_sync: &'a dyn FreshSync) -> Self {
        Self {
            fresh_sync: Some(fresh_sync),
            ..self
        }
    }

    /// The same session context, now lending `savings` to the tool.
    pub fn with_savings(self, savings: &'a dyn SavingsSession) -> Self {
        Self {
            savings: Some(savings),
            ..self
        }
    }
}
