use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct HostSavings {
    pub state_dir: Option<PathBuf>,
    pub session: String,
    pub line: bool,
    pub memory: Arc<Mutex<HashSet<(String, String)>>>,
}
