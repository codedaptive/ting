//! `LockRepair`: what `repair_lock` did (the fork's `LockRepair`, lock-repair.ts at `4fdda779`).

use std::path::PathBuf;

/// The outcome of repairing `.ccting/ccting.lock`: `None` (no lock, or it was released before the removal),
/// `Removed` (a stale lock was taken out), `Held` (a live process `pid` holds it) or `Contended` (another process
/// changed or is taking over the lock meanwhile). `message` is the text `unlock` prints for a refusal (exit 1).
/// `unlock` prints only `message`; `lock_path` and `pid` are kept, as the fork's type keeps them, so the outcome
/// says which lock was judged and who holds it without parsing the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockRepair {
    None { lock_path: PathBuf },
    Removed { lock_path: PathBuf },
    Held { lock_path: PathBuf, pid: u32, message: String },
    Contended { lock_path: PathBuf, message: String },
}
