//! Extract trailing HTTP/WebSocket route closures using line-prefix, receiver and URL guards.

use crate::closing_brace::closing_brace;
use crate::closure_call_names::closure_call_names;
use crate::vapor_route_arguments::vapor_route_arguments;
use resolve_framework_syntax::route_node;
use resolve_framework_syntax::source_site;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::EdgeKind;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Arguments that bind a handler with `use:` or open with an `http(s):` URL literal.
static NOT_A_CLOSURE_ROUTE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"(?-u:\b)use:|^\s*"https?:"#));

/// A line prefix of only whitespace and `try` / `await` keywords.
static PLAIN_PREFIX: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:(?:try|await)\s+)*$"));

/// `.on` arguments `.METHOD, rest`: group 1 the method, group 2 the rest, across lines.
static ON_METHOD: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?s)^\s*\.([A-Z]+)\s*,?(.*)$"));

/// `receiver.verb(args) {`: group 1 the receiver, group 2 the verb, group 3 the arguments.
static ROUTE_CALL: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)([A-Za-z0-9_]+)\.(get|post|put|patch|delete|head|options|webSocket|on)\s*\(([^()]*)\)\s*\{",
    )
});

fn registration(safe: &str, start: usize, receiver: &str, args: &str) -> bool {
    if receiver == "client" {
        return false;
    }
    if NOT_A_CLOSURE_ROUTE
        .as_ref()
        .is_ok_and(|pattern| pattern.is_match(args))
    {
        return false;
    }
    let line_start = safe[..start].rfind('\n').map_or(0, |at| at + 1);
    PLAIN_PREFIX
        .as_ref()
        .is_ok_and(|pattern| pattern.is_match(&safe[line_start..start]))
}

fn method_and_args(verb: &str, args: &str) -> Option<(String, String)> {
    match verb {
        "webSocket" => Some(("WS".to_string(), args.to_string())),
        "on" => {
            let capture = ON_METHOD.as_ref().ok()?.captures(args)?;
            Some((capture[1].to_string(), capture[2].to_string()))
        }
        _ => Some((verb.to_uppercase(), args.to_string())),
    }
}

pub(crate) fn vapor_closure_routes(
    file: &str,
    original: &str,
    safe: &str,
    groups: &HashMap<String, String>,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(pattern) = ROUTE_CALL.as_ref() else {
        return result;
    };
    for capture in pattern.captures_iter(safe) {
        let Some(matched) = capture.get(0) else {
            continue;
        };
        if !registration(safe, matched.start(), &capture[1], &capture[3]) {
            continue;
        }
        let Some((verb, args)) = method_and_args(&capture[2], &capture[3]) else {
            continue;
        };
        let path = vapor_route_arguments(
            groups.get(&capture[1]).map_or("", String::as_str),
            &args,
            false,
        );
        let node = route_node(file, original, matched.range(), &verb, &path, updated_at);
        let open = matched.end() - 1;
        if let Some(close) = closing_brace(safe, open) {
            for name in closure_call_names(&safe[open + 1..close]) {
                result
                    .references
                    .push(source_site(&node, name, EdgeKind::Calls));
            }
        }
        result.nodes.push(node);
    }
    result
}
