use std::time::Duration;

use super::WatchOptions;
use crate::WatchProbe;

const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(2000);

impl Default for WatchOptions {
    fn default() -> WatchOptions {
        WatchOptions {
            debounce: DEFAULT_DEBOUNCE,
            scan_config: None,
            on_degraded: None,
            on_seen: None,
            is_unchanged: None,
            is_recorded: None,
            probe: WatchProbe::default(),
        }
    }
}
