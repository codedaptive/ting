//! The pattern of a Python dotted name.

use std::sync::LazyLock;

use ::regex::Regex;

/// A dotted Python name, `Client` or `models.Client` (the fork's `^[A-Za-z_][\w.]*$`, name-matcher.ts:27922 and
/// :28454), `\w` ASCII as in JavaScript.
pub static PYTHON_DOTTED_NAME: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_.]*$").ok());
