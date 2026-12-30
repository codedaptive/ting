use super::{FreshSync, StatusReads};
use crate::allowlist::ToolAllowlist;
use crate::savings::SavingsSession;
use std::any::Any;
use std::path::Path;
use std::sync::Mutex;

pub struct SessionCall<'a> {
    pub session_state: &'a Mutex<Option<Box<dyn Any + Send + Sync>>>,
    pub has_builder: bool,
    pub allowlist: &'a ToolAllowlist,
    pub fresh_sync: Option<&'a dyn FreshSync>,
    pub cli_index_root: Option<&'a Path>,
    pub cli_folder: Option<&'a str>,
    pub savings: Option<&'a dyn SavingsSession>,
    pub status_reads: Option<&'a StatusReads>,
}
