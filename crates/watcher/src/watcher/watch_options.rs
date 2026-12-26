use std::sync::Arc;
use std::time::Duration;

use ::source_files::ScanConfig;
use crate::WatchProbe;

#[derive(Clone)]
pub struct WatchOptions {
    pub debounce: Duration,
    pub scan_config: Option<Arc<dyn Fn() -> ScanConfig + Send + Sync>>,
    pub on_degraded: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    pub on_seen: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    pub is_unchanged: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub is_recorded: Option<Arc<dyn Fn(&str) -> bool + Send + Sync>>,
    pub probe: WatchProbe,
}
