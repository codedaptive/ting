//! Ting's host locks: the per-index writer locks (`writer`) and the outcome of releasing one (`control`). The pid
//! lock files and owner-only security they are built on are ccsrvlib's (`lockfile`, `owner_only`).

pub use ccsrv_lock::lockfile;
#[cfg(windows)]
pub use ccsrv_lock::owner_only;
pub use host_lock_rebuild::control;
pub mod writer;
