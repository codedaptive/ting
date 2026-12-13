//! `is_sink_warning`: whether a result's warning is a failed search sidecar call's.

use crate::sink_warning::SINK_WARNING_PREFIX;

/// Whether `warning` was made by `sink_warning`: the builder discards a sidecar a failed call left behind the store
/// (`settle_search`), and tells that failure from the result's other warnings (a file that could not be read) by it.
pub fn is_sink_warning(warning: &str) -> bool {
    warning.starts_with(SINK_WARNING_PREFIX)
}
