use crate::storage_wal_bytes;
use crate::truncate_wal;
use crate::WalHealReport;
use persistence_kit::maintenance::MaintenanceError;
use persistence_kit::maintenance::MaintenancePhase;
use persistence_kit::maintenance::MaintenanceProgress;
use persistence_kit::maintenance::MaintenanceReport;
use persistence_kit::Storage;
use std::collections::HashMap;
use std::panic::catch_unwind;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::LazyLock;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::Duration;
use store_kit::kit_storage;

/// Runs the Kit's maintenance on `storage` and cancels it at the first phase boundary after WalCheckpoint, so VACUUM
/// never runs. Returns the Kit's raw result: `Err(Cancelled { at_phase: Vacuum })` is the only answer that proves the
/// checkpoint ran (busy or not); a refusal before it (an open transaction, disk capacity) comes back as the Kit gave it.
pub fn checkpoint_wal_only(storage: &dyn Storage) -> Result<MaintenanceReport, MaintenanceError> {
    let checkpoint_started = AtomicBool::new(false);
    storage.perform_maintenance(
        Some(&|progress: MaintenanceProgress| {
            if progress.phase == MaintenancePhase::WalCheckpoint {
                checkpoint_started.store(true, Ordering::Relaxed);
            }
        }),
        Some(&|| checkpoint_started.load(Ordering::Relaxed)),
    )
}

struct Flight {
    report: Mutex<Option<WalHealReport>>,
    done: Condvar,
}

static FLIGHTS: LazyLock<Mutex<HashMap<PathBuf, Arc<Flight>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

const NO_HEAL: WalHealReport = WalHealReport { healed: false, before_bytes: 0, after_bytes: 0 };

/// Heal only an oversized WAL. Concurrent callers for this path wait for the same report;
/// busy or refused checkpoints leave the next writer open to retry instead of failing the open.
pub(crate) fn heal_oversized_wal(path: &Path, threshold: u64) -> WalHealReport {
    let mut flights = FLIGHTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(flight) = flights.get(path).cloned() {
        drop(flights);
        let mut report = flight.report.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(report) = *report {
                return report;
            }
            report = flight.done.wait(report).unwrap_or_else(PoisonError::into_inner);
        }
    }
    // This is the store's NoIndex path check, not a read of the Kit's files. The Kit creates missing files.
    if !path.is_file() {
        return NO_HEAL;
    }
    let flight = Arc::new(Flight { report: Mutex::new(None), done: Condvar::new() });
    flights.insert(path.to_path_buf(), Arc::clone(&flight));
    drop(flights);

    // Even an unexpected Kit panic must publish a result and release the other callers.
    let report = catch_unwind(|| run_heal(path, threshold)).unwrap_or(NO_HEAL);
    let mut flights = FLIGHTS.lock().unwrap_or_else(PoisonError::into_inner);
    *flight.report.lock().unwrap_or_else(PoisonError::into_inner) = Some(report);
    flights.remove(path);
    drop(flights);
    flight.done.notify_all();
    report
}
fn run_heal(path: &Path, threshold: u64) -> WalHealReport {
    // The worker's connection uses the fork's 2 s TRUNCATE busy timeout, independent of the writer's timeout.
    let Ok(storage) = kit_storage(path, 2.0) else {
        return NO_HEAL;
    };
    let before_bytes = storage_wal_bytes(&storage);
    if before_bytes <= threshold {
        return WalHealReport { healed: false, before_bytes, after_bytes: before_bytes };
    }
    for attempt in 0..3 {
        if attempt > 0 {
            // Brief contention may clear between passes; the next open retries if all three stay busy.
            std::thread::sleep(Duration::from_millis(300));
        }
        let _ = truncate_wal(&storage);
        if storage_wal_bytes(&storage) <= threshold {
            break;
        }
    }
    let after_bytes = storage_wal_bytes(&storage);
    if std::env::var_os("CCTING_WAL_VALVE_DEBUG").is_some() {
        eprintln!(
            "[wal-heal] oversized WAL at open: {}MB -> {}MB",
            (before_bytes as f64 / 1_048_576.0).round(),
            (after_bytes as f64 / 1_048_576.0).round()
        );
    }
    WalHealReport { healed: after_bytes < before_bytes, before_bytes, after_bytes }
}
