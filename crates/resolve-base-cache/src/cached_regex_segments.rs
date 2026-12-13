//! `Segments`: the two segments of one thread's `cached_regex` cache.

use crate::lru_memo::LruMemo;
use regex::Regex;
use std::sync::Arc;

/// The two segments of one thread's pattern cache (see `cached_regex`'s `CAPACITY`): new patterns
/// wait in `probation`, and patterns seen again there move to `protected`.
pub(crate) struct Segments {
    pub(crate) probation: LruMemo<Arc<Regex>>,
    pub(crate) protected: LruMemo<Arc<Regex>>,
}
