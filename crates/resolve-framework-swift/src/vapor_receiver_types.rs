//! The type a file's `let todos = TodoController()` gives a Vapor handler receiver.

use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `let name: Type = Init(`: group 1 the name, group 2 the annotated type if any, group 3 the initialised type.
static RECEIVER: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)(?:let|var)\s+([a-z_][A-Za-z0-9_]*)\s*(?::\s*([A-Z][A-Za-z0-9_]*)\s*)?=\s*([A-Z][A-Za-z0-9_.]*)\s*\(",
    )
});

pub(crate) fn vapor_receiver_types(safe: &str) -> HashMap<String, String> {
    let mut receivers = HashMap::new();
    if let Ok(pattern) = RECEIVER.as_ref() {
        for capture in pattern.captures_iter(safe) {
            receivers.insert(
                capture[1].to_string(),
                capture
                    .get(2)
                    .map_or(&capture[3], |matched| matched.as_str())
                    .to_string(),
            );
        }
    }
    receivers
}
