//! Copy a sibling worktree’s index under the writer locks and clean up interrupted copies.

mod abandoned;
mod cleanup;
mod discard;
mod error;
mod install_seed;
mod locks;
mod nonce;
mod ownership;
mod seed;
mod seed_from_sibling;
mod snapshot;
mod source;
mod staging;
pub use abandoned::{is_abandoned_index, is_unfinished_index};
pub use cleanup::{cleanup_plan, SeedCleanup};
pub use discard::{discard_abandoned_index, discard_index_files, discard_replaced_index};
pub use error::SeedError;
pub use locks::{retry_lock, wal_verdict};
pub use nonce::{nonce_hex, read_seed_nonce, stamp_seed_nonce, SEED_NONCE_KEY};
pub use ownership::{still_own, OwnFile};
pub use seed::{SeedMethod, SeedResult};
pub use seed_from_sibling::seed_from_sibling;
pub use source::{is_seed_source, sibling_indexes};
pub use staging::{is_dead_staging, staging_name, staging_pid};

/// Run the install step on an already staged database, without taking a source snapshot.
#[cfg(feature = "test-support")]
pub fn install_staged(target: &std::path::Path, staged: std::path::PathBuf) -> Result<String, SeedError> {
    let mut files = seed::SeedFiles {
        target: target.to_path_buf(),
        dir: store::location::index_dir(target),
        db: store::location::database_path(target),
        staged,
        gitignore: None,
        wal: None,
        staged_search: Vec::new(),
        installed_search: Vec::new(),
        cleaned: false,
    };
    install_seed::install_seed(&mut files, None)
}
