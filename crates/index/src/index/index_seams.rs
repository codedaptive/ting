use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::{FileBundle, PoolClock};
use ::extract_base::ExtractCancel;
use ::resolve::frameworks::FrameworkResolver;
use ::shared::Language;

pub(crate) struct IndexSeams {
    pub(crate) extract: Arc<
        dyn Fn(&Path, &str, &HashMap<String, Language>, i64, &[Arc<dyn FrameworkResolver>], &ExtractCancel) -> FileBundle
            + Send
            + Sync,
    >,
    pub(crate) budget: Arc<dyn Fn(&Path, &str) -> Option<Duration> + Send + Sync>,
    pub(crate) memory: Arc<dyn Fn() -> u64 + Send + Sync>,
    pub(crate) clock: Arc<dyn PoolClock>,
}
