use crate::local_ipc::LocalStream;
use serde_json::Value;
use std::sync::mpsc::Sender;

pub(super) enum LinkStatus {
    Connecting,
    Ready(LocalStream, Sender<String>),
    Failed,
}

pub(super) struct LinkState {
    pub(super) status: LinkStatus,
    pub(super) pending: Vec<String>,
    pub(super) init_id: Option<Value>,
    pub(super) inflight: Vec<(Value, String)>,
    pub(super) init_line: Option<String>,
    pub(super) offline: Sender<String>,
    pub(super) why: String,
    pub(super) closed: bool,
}
