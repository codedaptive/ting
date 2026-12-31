use ::tool_support::checkpoint::resolve_fresh_timeout_ms;
use std::time::Duration;

pub(super) fn fresh_call_bound() -> Duration {
    Duration::from_millis(resolve_fresh_timeout_ms(
        std::env::var("CCTING_FRESH_TIMEOUT_MS").ok().as_deref(),
    ))
}
