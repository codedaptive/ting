//! `WatchProbe`: the inputs of the watch decision a test can fix.

use std::collections::HashMap;

/// The fork's `WatchProbe`, so `watch_disabled_reason` is deterministic without touching the real environment or
/// `/proc/version`. `None` fields read the process: its environment, and `detect_wsl`.
#[derive(Debug, Clone, Default)]
pub struct WatchProbe {
    pub env: Option<HashMap<String, String>>,
    pub is_wsl: Option<bool>,
}
