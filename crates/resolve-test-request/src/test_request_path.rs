//! `test_request_path`: a test URL as route segments (fork 4fdda779, tier-synthesizer.ts:1043-1056).

use std::sync::OnceLock;
use regex::Regex;
use crate::read_request_path::RequestPath;
use crate::read_request_path::HOLE;

/// `raw` app-relative, its query and fragment cut and an absolute URL's origin dropped; `None` when every segment
/// is a hole (4fdda779 :1043-1056).
pub(crate) fn test_request_path(raw: &str) -> Option<RequestPath> {
    let path = raw.find(['?', '#']).map_or(raw, |cut| &raw[..cut]);
    let path = absolute_url()
        .captures(path)
        .map_or(path, |caps| caps.get(1).map_or("/", |tail| tail.as_str()));
    let segs: Vec<String> = path
        .split('/')
        .filter(|seg| !seg.is_empty())
        .map(|seg| {
            if seg.contains(HOLE) {
                "*".to_string()
            } else {
                seg.to_string()
            }
        })
        .collect();
    if !segs.is_empty() && segs.iter().all(|seg| seg == "*") {
        return None;
    }
    let shown: Vec<&str> = segs
        .iter()
        .map(|seg| if seg == "*" { "${…}" } else { seg })
        .collect();
    Some(RequestPath {
        display: format!("/{}", shown.join("/")),
        segs,
    })
}

/// `scheme://host/tail` or `//host/tail`; JavaScript's `.` stops at any line terminator.
fn absolute_url() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(?:[a-z][a-z0-9+.-]*:)?//[^/]*(/[^\n\r\x{2028}\x{2029}]*)?$")
            .expect("literal regex")
    })
}

/// The lower-case verbs as a regex alternation, spliced into the request patterns (4fdda779 tier-synthesizer.ts:921).
pub(crate) const TEST_VERBS: &str = "get|post|put|patch|delete|head|options";
