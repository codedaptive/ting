//! Run index maintenance actions after argument and admission checks.

mod offer_index_ignored_repos;
mod request_index_build;
mod run_index;
mod run_init;
mod run_sync;
mod run_uninit;

pub use run_index::run_index;
pub use run_init::run_init;
pub use run_sync::run_sync;
pub use run_uninit::run_uninit;
