//! `GENERATED_STEM`: the cheap pre-filter `has_generated_header` runs first.

use std::sync::LazyLock;

use regex::Regex;

/// Every marker in `GENERATED_CONTENT_PATTERNS` contains this stem, so one scan rejects nearly all hand-written
/// source before any line splitting. A fixed literal; were it not to compile it would match nothing.
pub(super) static GENERATED_STEM: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new("(?i)generat").ok());
