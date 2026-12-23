use std::sync::LazyLock;

use ::regex::Regex;

static RETURNS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"->\s*(.+)$").ok());

pub(crate) fn python_return_annotation(signature: &str) -> Option<&str> {
    Some(RETURNS.as_ref()?.captures(signature)?.get(1)?.as_str())
}
