use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use std::any::Any;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

pub struct Session {
    pub(super) anchor: Option<RepoAnchor>,
    pub(super) focus: Vec<String>,
    pub(super) allowlist: ToolAllowlist,
    pub(super) control_client: bool,
    pub(super) session_state: Mutex<Option<Box<dyn Any + Send + Sync>>>,
    pub(super) savings_session: String,
    pub(super) savings_tokens_env: Option<String>,
    pub(super) credited: Arc<Mutex<HashSet<(String, String)>>>,
    pub(super) engine: Arc<Engine>,
}
