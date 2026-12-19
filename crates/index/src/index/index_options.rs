//! `IndexOptions`: how `index_repo` runs a cold build.

use std::time::Duration;

use ::source_files::ScanConfig;
use ::repo_state::Vcs;
use ::store::StoreError;

use super::{parallel_resolve_from_env, resolve_workers_from_env};

/// The settings of one cold build. Defaults use every core but one for extraction (at least one), a
/// `files_per_batch` of 0 (one file per transaction in `index_repo` and syncs, `COLD_BUILD_FILES_PER_BATCH` in
/// `build_project_index`), the clock read once at the start, stored references resolved over the store, no git
/// state or scope digest recorded, and the resolution knobs read from `CCTING_NO_PARALLEL_RESOLVE` and
/// `CCTING_RESOLVE_WORKERS`. A sync (`sync_repo`, `sync_paths`) takes the same settings.
#[derive(Clone)]
pub struct IndexOptions<'a> {
    /// Explicit discovery settings, authoritative even when empty. `None` loads `ccting.json` at the project
    /// entry points; low-level `index_repo`, `sync_repo` and `sync_paths` use zero-config settings without loading.
    pub scan: Option<ScanConfig>,
    /// Extraction threads; 0 is the machine's parallelism less one (the calling thread writes), at least one.
    pub threads: usize,
    /// How many files may be extracted ahead of the writer; 0 is four per thread plus one write batch
    /// (`files_per_batch`, at least one). Results wait in discovery order for the writer, so this bounds what a
    /// build holds in memory however slow one file is.
    pub window: usize,
    /// File bundles per store transaction. In `index_repo` and syncs 0 is 1, to keep write transactions short for
    /// concurrent readers; `build_project_index` takes 0 as `COLD_BUILD_FILES_PER_BATCH`.
    /// `Store::write_batch` accepts several files in one transaction; a larger value trades transaction size
    /// and lock duration for fewer commits.
    pub files_per_batch: usize,
    /// The `indexed_at` every record gets, in milliseconds since the epoch; `None` reads the clock once at the
    /// start. Fixed, two builds of the same tree store the same rows.
    pub indexed_at: Option<i64>,
    /// Whether the stored references are resolved after the writes (`resolve_step`: a `StoreContext` over the store
    /// and the root, with a `JsImportResolver`); `false` leaves them pending, and the result says resolution did
    /// not run. A cold build runs callback synthesis only when resolution ran.
    pub resolve: bool,
    /// Pending references read per resolution batch; 0 is `DEFAULT_RESOLVE_BATCH` (5,000).
    pub resolve_batch: usize,
    /// The version-control system HEAD and the dirty paths are read through (`begin_git_index_state`,
    /// `finish_git_index_state`); `None` records no git state.
    pub git: Option<&'a dyn Vcs>,
    /// The kill switch for parallel resolution; `false` when `CCTING_NO_PARALLEL_RESOLVE` is `"1"`.
    pub parallel_resolve: bool,
    /// `CCTING_RESOLVE_WORKERS`: `None` is automatic, `Some(0)` sequential, `Some(n)` asks for n workers, at most 16
    /// (an up-front pool start takes it as given, a mid-run start caps it by the remaining work, at least 2, and below
    /// 2 there is no pool; `automatic_pool_size` caps an automatic count at 4). The effective count is
    /// `effective_resolve_workers(parallel_resolve, resolve_workers, ..)`.
    pub resolve_workers: Option<usize>,
    /// Whether a sync (`sync_repo`, `sync_paths`) is one step of a job its caller begins and finishes (a fold, an
    /// overlay build): `true` sets no incomplete mark of its own (it calls `step_begin`, when given, right before its
    /// first row write), never finishes the job (`Store::finish_index_job_removing`) and writes its closing metadata
    /// with `Store::set_metadata`. `false`, the default, makes the sync the whole job: it finishes the job exactly when
    /// it set its incomplete mark (server spec rules 52 and 56). A cold build (`index_repo`) is always a whole job and
    /// ignores it.
    pub job_step: bool,
    /// With `job_step`, the caller's hook a sync calls once, right before its first row write, so the caller begins
    /// its job only when a row is written (a fold, `fold_in`); its error is returned and a later row write calls it
    /// again. `None`, the default, keeps a job step from marking at all. A sync that owns its job ignores it.
    pub step_begin: Option<&'a dyn Fn() -> Result<(), StoreError>>,
    /// The scope digest (`scope_digest`, server spec rule 11) read at the job's start, before its scan reads scope.
    /// A cold build and a whole-tree sync that owns its job record it in their finish. With `None` and `git`, a cold
    /// build (`index_repo`) and an owned whole-tree sync (`sync_repo`, and `sync_paths` when it routes there) read it
    /// themselves; an owned whole-tree sync without `git` empties a non-empty stored digest, so the next catch-up
    /// reconciles the whole tree. `build_project_index` and `sync_project_with_store` read it before they load the scan
    /// config.
    pub scope_digest: Option<String>,
    pub time_left: Option<&'a dyn Fn() -> Duration>,
}

impl Default for IndexOptions<'_> {
    fn default() -> Self {
        IndexOptions {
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
            time_left: None,
        }
    }
}
