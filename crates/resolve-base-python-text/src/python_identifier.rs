//! The pattern of a bare Python name.

use std::sync::LazyLock;

use ::regex::Regex;

/// A bare Python name, `cap` (the fork's `^[A-Za-z_]\w*$`, name-matcher.ts:28026 and :28330), `\w` ASCII as in
/// JavaScript.
pub static PYTHON_IDENTIFIER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").ok());
