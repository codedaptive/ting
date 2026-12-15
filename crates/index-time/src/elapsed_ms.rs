//! `elapsed_ms`: a duration in the milliseconds `IndexTimings` holds.

use std::time::Duration;

/// `elapsed` in milliseconds, with the fraction kept.
pub fn elapsed_ms(elapsed: Duration) -> f64 {
    elapsed.as_secs_f64() * 1000.0
}
