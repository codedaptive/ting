//! Axum's balanced `.route` calls expose only the top-level method-router chain.

use crate::push_rust_route::push_rust_route;
use resolve_framework_api::FrameworkExtractionResult;
use regex::Regex;
use std::sync::LazyLock;

/// The opening of a `.route(` call.
static ROUTES: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"\.route\s*\("));

/// A route's leading `"path",` argument: group 1 the path.
static PATHS: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\s*"([^"]+)"\s*,"#));

/// `verb(handler)` in a method-router chain: group 1 the verb, group 2 the handler path.
static METHODS: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)(get|post|put|patch|delete|head|options|trace)\s*\(\s*([A-Za-z_][A-Za-z0-9_:]*)")
});

fn matching_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, byte) in text.bytes().enumerate().skip(open) {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 { return Some(i); }
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn rust_axum_routes(
    file: &str,
    original: &str,
    safe: &str,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(routes) = ROUTES.as_ref() else { return result; };
    let Ok(paths) = PATHS.as_ref() else { return result; };
    let Ok(methods) = METHODS.as_ref() else { return result; };
    for route in routes.find_iter(safe) {
        let open = route.end() - 1;
        let Some(close) = matching_paren(safe, open) else { continue; };
        let args = &safe[open + 1..close];
        let Some(path) = paths.captures(args) else { continue; };
        let Some(prefix) = path.get(0) else { continue; };
        let body_at = open + 1 + prefix.end();
        let body = &safe[body_at..close];
        let mut depth = 0i64;
        let mut scanned = 0;
        for method in methods.captures_iter(body) {
            let (Some(matched), Some(handler)) = (method.get(0), method.get(2)) else { continue; };
            for byte in body[scanned..matched.start()].bytes() {
                match byte { b'(' => depth += 1, b')' => depth -= 1, _ => {} }
            }
            scanned = matched.start();
            if depth > 0 { continue; }
            push_rust_route(&mut result, file, original, route.start(), &method[1], &path[1],
                body_at + handler.start()..body_at + handler.end(), updated_at);
        }
    }
    result
}
