use crate::daemon::TING;
use std::path::PathBuf;

pub fn pipe_name(state_id: &str) -> PathBuf {
    ccsrv_ipc::pipe_name(TING.name, state_id)
}
