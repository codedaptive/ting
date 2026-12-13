//! Read `routes.on(.POST, path, body: …, use: handler)` with one parenthesis level.

use crate::extract_vapor::vapor_handler_ref;
use crate::vapor_route_arguments::vapor_route_arguments;
use resolve_framework_syntax::route_node;
use resolve_framework_syntax::source_site;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::EdgeKind;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `receiver.on(.METHOD, args…, use: handler)`: group 1 the receiver, 2 the method, 3 the arguments, 4 the handler.
static ON_ROUTE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)([A-Za-z0-9_]+)\.on\s*\(\s*\.([A-Z]+)\s*,\s*((?:(?:[^,()]|\([^()]*\))+,)*\s*)use:\s*([A-Za-z_][A-Za-z0-9_.]*)",
    )
});

pub(crate) fn vapor_on_routes(
    file: &str,
    original: &str,
    safe: &str,
    groups: &HashMap<String, String>,
    receivers: &HashMap<String, String>,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(pattern) = ON_ROUTE.as_ref() else {
        return result;
    };
    for capture in pattern.captures_iter(safe) {
        let Some(matched) = capture.get(0) else {
            continue;
        };
        let path = vapor_route_arguments(
            groups.get(&capture[1]).map_or("", String::as_str),
            &capture[3],
            true,
        );
        let node = route_node(file, original, matched.range(), &capture[2], &path, updated_at);
        if let Some(handler) = vapor_handler_ref(&capture[4], receivers) {
            result
                .references
                .push(source_site(&node, handler, EdgeKind::References));
        }
        result.nodes.push(node);
    }
    result
}
