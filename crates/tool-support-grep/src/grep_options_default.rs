use crate::{GrepOptions, DEFAULT_MAX_HITS};

impl Default for GrepOptions {
    /// Port of grep-core.ts `GrepOptions`'s defaults.
    fn default() -> Self {
        Self {
            in_prefix: None,
            fixed: false,
            ignore_case: false,
            max_hits: DEFAULT_MAX_HITS,
            strict: false,
            focus: None,
        }
    }
}
