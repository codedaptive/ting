//! Go 1.22 net/http mux patterns such as `mux.HandleFunc("GET /users/{id}", h)` (fork 4fdda779
//! src/resolution/frameworks/go.ts:170-179).

use regex::Regex;
use std::sync::LazyLock;

static METHOD_PREFIX: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(GET|POST|PUT|PATCH|DELETE|OPTIONS|HEAD|CONNECT|TRACE)\s+\S").ok()
});

/// The HTTP method `route_path` starts with, for `Handle` and `HandleFunc` only: Gin and Chi verb methods take a
/// bare path.
pub(crate) fn match_go122_method_pattern<'a>(route_path: &'a str, raw_method: &str) -> Option<&'a str> {
    if raw_method != "Handle" && raw_method != "HandleFunc" {
        return None;
    }
    Some(METHOD_PREFIX.as_ref()?.captures(route_path)?.get(1)?.as_str())
}
