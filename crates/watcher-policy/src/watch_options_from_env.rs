//! `WatchOptions::from_env`: the defaults with the debounce override applied.

use super::WatchOptions;
use crate::parse_debounce_env;

impl WatchOptions {
    /// The default options, with `debounce` from `CCTING_WATCH_DEBOUNCE_MS` when it holds an accepted value
    /// (see `parse_debounce_env`).
    pub fn from_env() -> WatchOptions {
        let mut options = WatchOptions::default();
        if let Some(debounce) = parse_debounce_env(std::env::var("CCTING_WATCH_DEBOUNCE_MS").ok().as_deref()) {
            options.debounce = debounce;
        }
        options
    }
}
