//! The pattern of an expression shape that is one whole call.

use std::sync::LazyLock;

use ::regex::Regex;

/// An expression shape that is one call of a dotted name, `Client()` or `pkg.make ()`, capturing the callee (the
/// fork's `^([A-Za-z_][\w.]*) ?\(\)$`, name-matcher.ts:28017 and :28064), `\w` ASCII as in JavaScript.
pub static PYTHON_WHOLE_CALL: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z_][A-Za-z0-9_.]*) ?\(\)$").ok());
