use super::{LayerState, QueuePlace};
use crate::deadline::Deadline;
use std::path::PathBuf;

pub struct StatusReads {
    pub deadline: Deadline,
    pub layer_state: Option<LayerState>,
    pub queue_place: Option<QueuePlace>,
    pub not_read_in_time: Vec<&'static str>,
    pub rebuilding_or_removing: bool,
    pub index_root: PathBuf,
}
