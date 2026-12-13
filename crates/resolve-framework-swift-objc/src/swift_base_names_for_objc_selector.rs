//! Candidate Swift names in selector-keyword, initializer, preposition and setter order.

use std::sync::LazyLock;

use regex::Regex;

static PREPOSITION: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"^([a-z][a-zA-Z0-9]*?)(?:With|For|By|In|On|At|From|To|Of|As)[A-Z]")
});

pub(crate) fn swift_base_names_for_objc_selector(selector: &str) -> Vec<String> {
    let trimmed = selector.trim_end_matches(':');
    let first = trimmed.split(':').next().unwrap_or_default();
    if first.is_empty() {
        return Vec::new();
    }
    let mut candidates = vec![first.to_string()];
    if first.starts_with("initWith") {
        candidates.push("init".to_string());
    }
    if let Some(base) = PREPOSITION
        .as_ref()
        .ok()
        .and_then(|pattern| pattern.captures(first))
        .and_then(|captures| captures.get(1))
    {
        if !candidates.iter().any(|candidate| candidate == base.as_str()) {
            candidates.push(base.as_str().to_string());
        }
    }
    if !trimmed.contains(':')
        && first.starts_with("set")
        && first.as_bytes().get(3).is_some_and(u8::is_ascii_uppercase)
        && selector.ends_with(':')
    {
        let property = format!("{}{}", first[3..4].to_ascii_lowercase(), &first[4..]);
        if !candidates.contains(&property) {
            candidates.push(property);
        }
    }
    candidates
}
