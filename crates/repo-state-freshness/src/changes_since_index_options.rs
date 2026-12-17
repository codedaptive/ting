//! `ChangesSinceIndexOptions`: how `changes_since_index` counts, and for how long.

use std::time::{Duration, Instant};

use super::default_measurement_timeout::default_timeout;
use ::shared_model::ScanConfig;
use ::source_files::env_index_folder;

/// Settings used when `changes_since_index` starts a new pending measurement. Calls joining the same lexically
/// resolved root inherit the first pending call's scan, index path, timeout and clock; their own options are ignored.
/// `ChangesSinceIndexOptions::default()` uses zero-config discovery, the process-wide bound set by
/// `set_default_measurement_timeout` (initially eight seconds) and the system clock.
pub struct ChangesSinceIndexOptions<'a> {
    /// The project's discovery settings, as the build and sync of the same index use them. Status uses these
    /// full-scan candidates. A missing tracked file counts as removed. Other read errors are skipped.
    pub scan: ScanConfig,
    /// The first pending caller's wait budget (the fork's `MEASURE_TIMEOUT_MS`), measured by the greater of elapsed
    /// `clock` time and wall time. Once expiry is observed, sharers receive unknown; the worker stops at a checkpoint.
    /// The budget excludes the wait for the registry lock. A join is looked up before zero-budget or worker-cap
    /// rejection, so a joiner's budget does not bound its wait.
    pub timeout: Duration,
    /// An injectable deadline clock, sampled after admission releases the registry lock on every non-join,
    /// non-ending path with a resolved root and again while an owner waits; joiners' clocks are not sampled.
    /// Re-entry on another root is allowed, but re-entry on the same pending root deadlocks and is unsupported.
    /// Wall time also measures the wait.
    pub clock: &'a (dyn Fn() -> Instant + Sync),
}

impl Default for ChangesSinceIndexOptions<'_> {
    fn default() -> Self {
        ChangesSinceIndexOptions {
            scan: ScanConfig { index_folder: env_index_folder(), ..Default::default() },
            timeout: default_timeout(),
            clock: &Instant::now,
        }
    }
}
