use super::Session;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use ::server_core::focus::session_focus_entries;
use std::sync::Arc;

impl Session {
    pub fn shared(anchor: Option<RepoAnchor>, focus: &[String], engine: Arc<Engine>) -> Session {
        Session {
            anchor,
            focus: session_focus_entries(focus),
            allowlist: ToolAllowlist::default(),
            control_client: false,
            savings_session: String::new(),
            savings_tokens_env: None,
            credited: Default::default(),
            session_state: std::sync::Mutex::new(None),
            engine,
        }
    }
}
