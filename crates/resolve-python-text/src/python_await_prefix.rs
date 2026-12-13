//! The pattern of a leading Python `await`.

use std::sync::LazyLock;

use ::regex::Regex;

/// A leading `await` and the whitespace after it (the fork's `^await\s+`, name-matcher.ts:28013 and :28063).
pub static PYTHON_AWAIT_PREFIX: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^await\s+").ok());
