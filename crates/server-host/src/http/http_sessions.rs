use super::ting_http::TingHttp;
use ccsrv_daemon::Drain;
use std::sync::{Arc, OnceLock};

#[derive(Default)]
pub struct HttpSessions {
    pub(super) drain: Drain,
    pub(super) transport: OnceLock<Arc<ccsrv_mcp::HttpShared<TingHttp>>>,
}
