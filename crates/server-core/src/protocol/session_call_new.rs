use super::SessionCall;
use crate::allowlist::ToolAllowlist;
use std::any::Any;
use std::sync::Mutex;

impl<'a> SessionCall<'a> {
    pub fn new(
        session_state: &'a Mutex<Option<Box<dyn Any + Send + Sync>>>,
        has_builder: bool,
        allowlist: &'a ToolAllowlist,
    ) -> SessionCall<'a> {
        SessionCall {
            session_state,
            has_builder,
            allowlist,
            fresh_sync: None,
            cli_index_root: None,
            cli_folder: None,
            savings: None,
            status_reads: None,
        }
    }
}
