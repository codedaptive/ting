//! One MCP client's session.

use crate::engine::Engine;
use ::server_core::allowlist::ToolAllowlist;
use ::tool_protocol::RepoAnchor;
use ::server_core::focus::session_focus_entries;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core_tools::protocol::ToolRegistry;
use std::any::Any;
use std::sync::{Arc, Mutex};

/// One MCP client's view of the server: its launch repo anchor, focus, tool allowlist, whether it is the CLI's
/// control connection, and opaque tool state, plus the engine it is served from. It holds no project: every
/// tool call names its `projectPath`, and the handshake opens nothing. The engine (tools, open projects) is
/// behind an `Arc`, so several sessions can serve from one.
pub struct Session {
    /// The repository the session answers for; None when the client reported no launch directory, in which
    /// case every tool call is answered with guidance to restart the session.
    pub(super) anchor: Option<RepoAnchor>,
    /// Normalised repo-relative focus entries (`server::focus::session_focus_entries`), empty for none.
    pub(super) focus: Vec<String>,
    /// What `tools/list` shows this session and which tools it may call.
    pub(super) allowlist: ToolAllowlist,
    /// True on the ccting CLI's control connection (its hello's `control: 1` and no `launchDir`), the only
    /// session `ccting/indexWrite`, `ccting/cliToolCall` and `ccting/cliCommand` are answered on.
    pub(super) control_client: bool,
    /// Tools own the stored type; the session owns its lifetime, independently of the shared engine.
    pub(super) session_state: Mutex<Option<Box<dyn Any + Send + Sync>>>,
    pub(super) engine: Arc<Engine>,
}

impl Session {
    /// A session for `anchor` with `focus` serving the tools in `registry` from an engine of its own, whose
    /// projects are the stand-in `FakeProject` and never idle out (a session that should share or idle-close
    /// them is made with `Session::shared`). Its allowlist is the default (none: the default surface is
    /// listed); `with_allowlist` sets another.
    pub fn new(anchor: Option<RepoAnchor>, focus: &[String], registry: impl Into<Arc<ToolRegistry>>) -> Session {
        let projects = OpenProjects::new(open_fake_project(), None);
        Session::shared(anchor, focus, Arc::new(Engine::new(registry, projects)))
    }

    /// A session for `anchor` with `focus` (the `--focus` values; kept as `session_focus_entries` reads them:
    /// normalised, deduplicated, empty when one is `.`) served from `engine`, which other sessions may share.
    /// Its opaque tool-state slot starts empty and belongs only to this session, not the shared engine.
    /// Its allowlist is the default (none: the default surface is listed); `with_allowlist` sets another.
    /// It is not a control session, so `ccting/indexWrite`, `ccting/cliToolCall` and `ccting/cliCommand`
    /// are refused; `with_control_client` makes it one.
    pub fn shared(anchor: Option<RepoAnchor>, focus: &[String], engine: Arc<Engine>) -> Session {
        Session {
            anchor,
            focus: session_focus_entries(focus),
            allowlist: ToolAllowlist::default(),
            control_client: false,
            session_state: std::sync::Mutex::new(None),
            engine,
        }
    }

    /// The session with `allowlist` deciding what `tools/list` shows and which tools it may call
    /// (`ToolAllowlist::told` for a list the client named, `ToolAllowlist::untold` for this process's own).
    pub fn with_allowlist(mut self, allowlist: ToolAllowlist) -> Session {
        self.allowlist = allowlist;
        self
    }

    /// The session marked as the ccting CLI's control connection (`control` true) or not; only a control
    /// session is answered `ccting/indexWrite`, `ccting/cliToolCall` and `ccting/cliCommand`.
    pub fn with_control_client(mut self, control: bool) -> Session {
        self.control_client = control;
        self
    }
}
