use builder_holds::ServiceShared;
use std::time::{Duration, Instant};

/// Node's `TIMEOUT_MAX`: `setTimeout` replaces a larger delay with 1 ms.
const TIMEOUT_MAX_MS: f64 = 2_147_483_647.0;

/// How long a cold build waits after taking `rebuild.pid` for the knob's value `raw`, as the fork's `Number(env)`
/// then `setTimeout` would: unset, blank, not a number, not finite or not positive is no wait. A value above
/// `TIMEOUT_MAX` or below 1 fires after 1 ms, as Node's `Timeout` makes it; any other is truncated to whole
/// milliseconds, as Node's timer list files it (`insert`: `MathTrunc(msecs)`).
pub(crate) fn cold_build_delay(raw: Option<&str>) -> Option<Duration> {
    let ms = js_number(raw?.trim())?;
    if !ms.is_finite() || ms <= 0.0 {
        return None;
    }
    if !(1.0..=TIMEOUT_MAX_MS).contains(&ms) {
        return Some(Duration::from_millis(1));
    }
    Some(Duration::from_millis(ms.trunc() as u64))
}

/// JS `Number` of a trimmed string, for the values that can wait: blank is none (Number reads it as 0, no wait
/// either); the `0x`, `0o` and `0b` unsigned integer prefixes are read as JS reads them; anything else as a decimal
/// float.
fn js_number(text: &str) -> Option<f64> {
    if text.is_empty() {
        return None;
    }
    let radix = match text.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => return text.parse().ok(),
    };
    let digits = &text[2..];
    if digits.is_empty() {
        return None;
    }
    digits
        .chars()
        .try_fold(0.0, |value: f64, c| c.to_digit(radix).map(|digit| value * f64::from(radix) + f64::from(digit)))
}

/// Waits `delay` on the service's condition, returning at once if the service is stopping or as soon as it starts
/// to, so a knob set to hours never holds up `stop`. The lock is released while waiting and dropped on return.
/// `parking` runs with the lock held immediately before each condition wait. Production passes a no-op; a test uses
/// it to know the waiter is parked: the lock is released only inside the condition wait, so a lock taken after
/// `parking` ran can only be had once the waiter is parked. Returns true when it returned because the service is
/// stopping, false when the delay ran out.
pub(crate) fn wait_cold_build_delay(shared: &ServiceShared, delay: Duration, mut parking: impl FnMut()) -> bool {
    let deadline = Instant::now() + delay;
    let mut state = shared.lock();
    while !state.stopping {
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        parking();
        state = shared.wait(state, deadline - now);
    }
    true
}

/// Test knob, read here only as in the fork (4fdda779 cold-build.ts:145-157): milliseconds a cold build waits with
/// `rebuild.pid` taken, before it builds, so gates can sample its locks or queue work behind it. Production never
/// sets it.
const COLD_BUILD_DELAY_ENV: &str = "CCTING_BUILDER_COLD_BUILD_DELAY_MS";

/// The knob's delay: `lookup`'s value for its name (the job's via `cold_build_knob_wait`), read by `cold_build_delay`.
/// `None` when the knob gives no wait (unset, or not a finite positive number).
pub(crate) fn cold_build_knob_delay(lookup: impl FnOnce(&str) -> Option<String>) -> Option<Duration> {
    cold_build_delay(lookup(COLD_BUILD_DELAY_ENV).as_deref())
}

/// Asks `lookup` for the knob (the job passes the service's `env`; tests a fake), and calls `wait` once with its
/// delay when the knob gives one, never otherwise.
pub(crate) fn cold_build_knob_wait(lookup: impl FnOnce(&str) -> Option<String>, wait: impl FnOnce(Duration)) {
    if let Some(delay) = cold_build_knob_delay(lookup) {
        wait(delay);
    }
}
