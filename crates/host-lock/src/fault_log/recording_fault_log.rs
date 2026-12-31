use super::Fault;
use std::sync::Mutex;

#[derive(Default)]
pub struct RecordingFaultLog(pub Mutex<Vec<Fault>>);
