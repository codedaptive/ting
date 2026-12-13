//! `normalize_span`: the fork's `normalizeSpan` (query-paths.ts).

/// `span` in the repo-relative shape the file table stores: backslashes as `/`, leading `./` runs dropped, repeated
/// slashes collapsed, trailing slashes dropped, in that order.
pub(super) fn normalize_span(span: &str) -> String {
    let forward = span.replace('\\', "/");
    let mut rest = forward.as_str();
    while let Some(after) = rest.strip_prefix("./") {
        rest = after;
    }
    let mut collapsed = String::with_capacity(rest.len());
    for c in rest.chars() {
        if c == '/' && collapsed.ends_with('/') {
            continue;
        }
        collapsed.push(c);
    }
    collapsed.trim_end_matches('/').to_string()
}
