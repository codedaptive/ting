//! `IndexSeams`: the parts of a cold build a test can replace.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use index_extract::FileBundle;
use index_workers::PoolClock;
use ::extract_base::ExtractCancel;
use ::resolve::frameworks::FrameworkResolver;
use ::shared::Language;

/// What `index_repo_with` extracts each file with, the budget it gives each file, and the clock its pool runs on.
/// `IndexSeams::default()` is `index_repo`'s own.
pub(crate) struct IndexSeams {
    /// Extracts one file, with `extract_one_with`'s parameters (the last is the run's cancel token);
    /// `extract_one_with` by default.
    pub(crate) extract: Arc<
        dyn Fn(&Path, &str, &HashMap<String, Language>, i64, &[Arc<dyn FrameworkResolver>], &ExtractCancel) -> FileBundle
            + Send
            + Sync,
    >,
    /// A file's budget from the root and its root-relative path; by default `parse_budget` of its size on disk, or
    /// of 0 bytes when the stat fails.
    pub(crate) budget: Arc<dyn Fn(&Path, &str) -> Option<Duration> + Send + Sync>,
    /// The extraction pool's clock; `SystemClock` by default.
    pub(crate) clock: Arc<dyn PoolClock>,
}
