use crate::checkpoint_wal_only;
use persistence_kit::maintenance::MaintenanceError;
use persistence_kit::maintenance::MaintenancePhase;
use persistence_kit::maintenance::MaintenanceReport;
use persistence_kit::SqliteStorage;
use persistence_kit::StorageIntrospection;
use persistence_kit::StorageStats;
use std::thread::JoinHandle;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

/// Reconstruct the header plus whole frames; missing statistics or zero frames mean zero bytes.
fn kit_wal_bytes(stats: &StorageStats) -> u64 {
    let (Some(page_size), Some(frames)) = (stats.page_size, stats.wal_frame_count) else {
        return 0;
    };
    if frames == 0 {
        return 0;
    }
    32 + u64::from(frames as u32) * (u64::from(page_size as u32) + 24)
}

/// Only cancellation at the Vacuum boundary proves that TRUNCATE ran; it may still have been busy.
/// Every other result, including an unexpected `Ok`, is a refusal for the checkpoint-only caller.
fn maintenance_outcome(result: &Result<MaintenanceReport, MaintenanceError>) -> TruncateOutcome {
    match result {
        Err(MaintenanceError::Cancelled { at_phase: MaintenancePhase::Vacuum }) => TruncateOutcome::Checkpointed,
        _ => TruncateOutcome::Refused,
    }
}

const DEFAULT_BYTES: u64 = 64 * 1024 * 1024;

/// Parse an override in MiB; invalid, non-finite or non-positive values use 64 MiB.
/// Positive fractions are floored to bytes, saturating at the largest `u64`.
pub fn resolve_wal_heal_bytes(env_value: Option<&str>) -> u64 {
    let Some(number) = env_value.and_then(|value| number(value.trim_matches(js_whitespace))) else {
        return DEFAULT_BYTES;
    };
    if !number.is_finite() || number <= 0.0 {
        return DEFAULT_BYTES;
    }
    // Rust's float-to-integer conversion saturates, including when the multiplication overflows.
    (number * 1_048_576.0).floor() as u64
}

fn number(value: &str) -> Option<f64> {
    let radix = match value.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => return value.parse().ok(),
    };
    let digits = &value[2..];
    if digits.is_empty() {
        return None;
    }
    digits
        .chars()
        .try_fold(0.0, |number, digit| digit.to_digit(radix).map(|digit| number * f64::from(radix) + f64::from(digit)))
}

fn js_whitespace(character: char) -> bool {
    // ECMAScript trims BOM and excludes Unicode NEXT LINE, unlike Rust's default trim.
    matches!(character, '\u{0009}'..='\u{000d}' | ' ' | '\u{00a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}'
        | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// The WAL bytes the Kit reports. A statistics error is zero: a missed heal the next open retries.
pub fn storage_wal_bytes(storage: &SqliteStorage) -> u64 {
    storage
        .stats(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)),
        )
        .map_or(0, |stats| kit_wal_bytes(&stats))
}

/// The outcome of a writer-only `Store::truncate_wal` call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TruncateOutcome {
    /// The Kit's TRUNCATE checkpoint ran, stopping before VACUUM. It may have been busy, so this does not
    /// mean the WAL is empty.
    Checkpointed,
    /// The result did not establish that the checkpoint ran. A reader runs no Kit maintenance; an open write
    /// transaction, insufficient disk capacity or another Kit refusal prevents the checkpoint. An unexpected
    /// successful maintenance result is also classified as `Refused`.
    Refused,
}

/// Checkpoint without VACUUM. A disk-capacity refusal is a no-op the next open retries; the fork's
/// standalone checkpoint needs no such space. NotQuiescent cannot occur on the heal's own idle
/// connection, but is a no-op too. `Ok` is unreachable with the Kit's phase-boundary cancellation;
/// only cancellation at Vacuum proves the checkpoint ran, and its result may still have been busy.
pub fn truncate_wal(storage: &SqliteStorage) -> TruncateOutcome {
    maintenance_outcome(&checkpoint_wal_only(storage))
}

/// File lengths around a heal; busy checkpoints may leave the WAL unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalHealReport {
    pub healed: bool,
    pub before_bytes: u64,
    pub after_bytes: u64,
}

/// A writer's heal worker, joined explicitly or on drop so maintenance never outlives its store.
pub struct WalHealThread {
    pub(crate) thread: Option<JoinHandle<WalHealReport>>,
}

impl Drop for WalHealThread {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
