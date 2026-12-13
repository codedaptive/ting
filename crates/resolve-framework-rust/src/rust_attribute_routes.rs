//! Actix and Rocket HTTP attributes, with the next newline-prefixed function as their handler.

use resolve_framework_syntax::route_node;
use resolve_framework_syntax::source_site;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use regex::Regex;
use std::sync::LazyLock;

/// `#[verb("path" …)]`: group 1 the verb, group 2 the quoted path.
static ATTRIBUTES: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r##"#\[(get|post|put|patch|delete|head|options)\s*\(\s*["']([^"']+)["'][^\]]*\)\]"##)
});

/// The next `fn` declared at the start of a line: group 1 its name.
static FUNCTION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\n\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)"));

pub(crate) fn rust_attribute_routes(
    file: &str,
    original: &str,
    safe: &str,
    updated_at: i64,
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    let Ok(attributes) = ATTRIBUTES.as_ref() else {
        return result;
    };
    let Ok(function) = FUNCTION.as_ref() else {
        return result;
    };
    for capture in attributes.captures_iter(safe) {
        let Some(matched) = capture.get(0) else { continue; };
        let mut node = route_node(file, original, matched.range(), &capture[1].to_uppercase(), &capture[2], updated_at);
        node.language = Language::Rust;
        if let Some(handler) = function.captures(&safe[matched.end()..]) {
            result.references.push(source_site(&node, handler[1].to_string(), EdgeKind::References));
        }
        result.nodes.push(node);
    }
    result
}
