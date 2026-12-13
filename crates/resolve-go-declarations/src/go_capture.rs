//! `go_capture`: the first group of a pattern's match.

use regex::Regex;

/// The text of group 1 where `pattern` matches `text`; `None` when it does not match or did not compile.
pub(crate) fn go_capture<'t>(pattern: &Option<Regex>, text: &'t str) -> Option<&'t str> {
    Some(pattern.as_ref()?.captures(text)?.get(1)?.as_str())
}
