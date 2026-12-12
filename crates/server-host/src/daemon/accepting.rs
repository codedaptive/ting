use super::ClientEntry;
use crate::engine::Engine;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

pub struct Accepting {
    pub engine: Arc<Engine>,
    pub hello_line: String,
    pub process_tools: Option<String>,
    pub stopping: Arc<AtomicBool>,
    pub activity: Arc<AtomicU64>,
    pub clients: Arc<Mutex<HashMap<u64, ClientEntry>>>,
}
