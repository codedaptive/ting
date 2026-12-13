//! Every route an href names (fork frameworks/nextjs.ts:153-202).

use crate::match_route::match_route;
use crate::href_destination::HrefDestination;
use crate::route_table::RouteTable;
use resolve_framework_href::{HOLE, HrefLiteral, href_arms};
use regex::Regex;
use std::sync::LazyLock;

/// nextjs.ts:156: an absolute URL (`https://host/path`, `//host/path`), capturing its path.
static ABSOLUTE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:[a-z][a-z0-9+.-]*:)?//[^/]*(/.*)?$"));

/// One destination per arm of `href` that names a route in `table`, in arm order, each route once (the first arm
/// naming it keeps it). An arm naming no route drops out.
pub fn destinations_for_href(href: &HrefLiteral, table: &RouteTable) -> Vec<HrefDestination> {
    let mut out: Vec<HrefDestination> = Vec::new();
    for arm in href_arms(href) {
        let Some(node) = href_segments(&arm.path).and_then(|segs| match_route(&segs, table)) else {
            continue;
        };
        if out.iter().all(|d| d.node.id != node.id) {
            out.push(HrefDestination { node: node.clone(), href: arm.clone() });
        }
    }
    out
}

/// `/users/<HOLE>` is `["users", "*"]`: segments after the leading `/`, empty ones dropped, a segment holding a hole
/// is `*`, the rest percent-decoded. An absolute URL keeps its path; a relative path is `None` (nextjs.ts:153-164).
fn href_segments(path: &str) -> Option<Vec<String>> {
    let path = match ABSOLUTE.as_ref().ok().and_then(|re| re.captures(path)) {
        Some(url) => url.get(1).map_or("/", |p| p.as_str()),
        None => path,
    };
    let rest = path.strip_prefix('/')?;
    Some(
        rest.split('/')
            .filter(|s| !s.is_empty())
            .map(|s| if s.contains(HOLE) { "*".to_string() } else { decode(s) })
            .collect(),
    )
}

/// `decodeURIComponent`, keeping the segment as written when it is malformed (nextjs.ts:166-172): a `%` not followed
/// by two hex digits, or bytes that are not UTF-8.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'%' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let Some(byte) = s
            .get(i + 1..i + 3)
            .filter(|hex| hex.bytes().all(|h| h.is_ascii_hexdigit()))
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        else {
            return s.to_string();
        };
        out.push(byte);
        i += 3;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}
