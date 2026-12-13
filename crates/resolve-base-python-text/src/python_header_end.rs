//! The pattern of the end of a Python `def` header.

use std::sync::LazyLock;

use ::regex::Regex;

/// The text a `def` header ends with, `):` or `) -> T:` (the fork's `\)\s*(?:->[^:]*)?:\s*$`, name-matcher.ts:28137
/// and :28297).
pub static PYTHON_HEADER_END: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\)\s*(?:->[^:]*)?:\s*$").ok());
