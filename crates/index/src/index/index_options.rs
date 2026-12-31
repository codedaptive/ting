use std::time::Duration;

use ::shared::FileSource;
use ::source_files::ScanConfig;
use ::repo_state::{RequiredChain, Vcs};
use ::store::identity::IdentityRecord;
use ::store::StoreError;

use super::{parallel_resolve_from_env, resolve_workers_from_env, ColdReservations};

#[derive(Clone)]
pub struct IndexOptions<'a> {
    pub files: Option<&'a dyn FileSource>,
    pub scan: Option<ScanConfig>,
    pub threads: usize,
    pub window: usize,
    pub files_per_batch: usize,
    pub indexed_at: Option<i64>,
    pub resolve: bool,
    pub resolve_batch: usize,
    pub git: Option<&'a dyn Vcs>,
    pub parallel_resolve: bool,
    pub resolve_workers: Option<usize>,
    pub job_step: bool,
    pub step_begin: Option<&'a dyn Fn() -> Result<(), StoreError>>,
    pub scope_digest: Option<String>,
    pub cold_reservations: Option<&'a dyn ColdReservations>,
    pub time_left: Option<&'a dyn Fn() -> Duration>,
    pub identity: Option<IdentityRecord>,
    pub required_chain: Option<RequiredChain>,
    pub commit_tree: bool,
}

impl Default for IndexOptions<'_> {
    fn default() -> Self {
        IndexOptions {
            files: None,
            scan: None,
            threads: 0,
            window: 0,
            files_per_batch: 0,
            indexed_at: None,
            resolve: true,
            resolve_batch: 0,
            git: None,
            parallel_resolve: parallel_resolve_from_env(&|name| std::env::var(name).ok()),
            resolve_workers: resolve_workers_from_env(&|name| std::env::var(name).ok()),
            job_step: false,
            step_begin: None,
            scope_digest: None,
            cold_reservations: None,
            time_left: None,
            identity: None,
            required_chain: None,
            commit_tree: false,
        }
    }
}
