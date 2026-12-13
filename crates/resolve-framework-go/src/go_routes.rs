//! Route nodes for `<receiver>.METHOD("/path", handler)` registrations in Go: Gin and Echo verbs, Chi's
//! `Get`/`Post`, and net/http's `Handle`/`HandleFunc` (fork 4fdda779 src/resolution/frameworks/go.ts:103-167).

use crate::match_go122_method_pattern::match_go122_method_pattern;
use resolve_framework_syntax::extract_tail_ident;
use resolve_framework_syntax::route_node;
use resolve_framework_syntax::source_site;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::{EdgeKind, Language};
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;
use std::sync::LazyLock;

// go.ts:115. The receiver is any identifier, since apps route on group variables (`v1.GET`); `\b` and `\w` are
// ASCII, as in JavaScript.
static ROUTE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"(?-u:\b)[A-Za-z0-9_]+\.(GET|POST|PUT|PATCH|DELETE|OPTIONS|HEAD|Get|Post|Put|Patch|Delete|Handle|HandleFunc)\s*\(\s*"([^"]+)"\s*,\s*([^)]+)\)"#,
    )
    .ok()
});

/// One route per registration whose path is URL-shaped ("/..." or a Go 1.22 "METHOD /..." pattern), each with a
/// reference to its handler's last identifier when it has one, each stamped with `updated_at`.
pub(crate) fn go_routes(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Some(route) = ROUTE.as_ref().filter(|_| file.ends_with(".go")) else {
        return result;
    };
    let safe = strip_comments_for_regex(content, CommentLang::Go);
    for caps in route.captures_iter(&safe) {
        let (Some(whole), Some(raw), Some(path), Some(handler)) =
            (caps.get(0), caps.get(1), caps.get(2), caps.get(3))
        else {
            continue;
        };
        let (raw, path) = (raw.as_str(), path.as_str());
        // go.ts:120-126: `cache.Put("key", v)` or `bus.Handle("user.created", h)` share a verb but are no routes.
        let prefix = match_go122_method_pattern(path, raw);
        if !path.starts_with('/') && prefix.is_none() {
            continue;
        }
        let (method, path) = match prefix {
            Some(m) => (m.to_string(), path[m.len()..].trim_start()),
            None if raw == "Handle" || raw == "HandleFunc" => ("ANY".to_string(), path),
            None => (raw.to_uppercase(), path),
        };
        let mut node = route_node(file, content, whole.range(), &method, path, updated_at);
        node.language = Language::Go;
        if let Some(name) = extract_tail_ident(handler.as_str()) {
            result.references.push(source_site(&node, name, EdgeKind::References));
        }
        result.nodes.push(node);
    }
    result
}
