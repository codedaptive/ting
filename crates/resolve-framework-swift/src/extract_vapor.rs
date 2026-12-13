//! Vapor extraction runs use-routes, on-routes and closure-routes in fork discovery order, stamping every route
//! with `updated_at`.

use crate::vapor_closure_routes::vapor_closure_routes;
use crate::vapor_group_prefixes::vapor_group_prefixes;
use crate::vapor_on_routes::vapor_on_routes;
use crate::vapor_receiver_types::vapor_receiver_types;
use crate::vapor_use_routes::vapor_use_routes;
use resolve_framework_api::FrameworkExtractionResult;
use ::strip_comments::strip_comments::strip_comments_for_regex;
use ::strip_comments::strip_comments::CommentLang;
use std::collections::HashMap;

pub(crate) fn extract_vapor(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    if !file.ends_with(".swift") {
        return FrameworkExtractionResult::default();
    }
    let safe = strip_comments_for_regex(content, CommentLang::Swift);
    let groups = vapor_group_prefixes(&safe);
    let receivers = vapor_receiver_types(&safe);
    // Keep pass order rather than globally sorting by source location: it also determines reference discovery order.
    let mut result = vapor_use_routes(file, content, &safe, &groups, &receivers, updated_at);
    for batch in [
        vapor_on_routes(file, content, &safe, &groups, &receivers, updated_at),
        vapor_closure_routes(file, content, &safe, &groups, updated_at),
    ] {
        result.nodes.extend(batch.nodes);
        result.references.extend(batch.references);
    }
    result
}

/// Encode explicit type owners and known receiver types; otherwise use a bare Vapor handler name.
pub(crate) fn vapor_handler_ref(
    expr: &str,
    receiver_types: &HashMap<String, String>,
) -> Option<String> {
    let mut segments: Vec<&str> = expr.split('.').filter(|part| !part.is_empty()).collect();
    let method = segments.pop()?;
    if matches!(segments.first(), Some(&"self" | &"Self")) {
        segments.remove(0);
    }
    let Some(first) = segments.first() else {
        return Some(format!("@{method}"));
    };
    if first.starts_with(|ch: char| ch.is_ascii_uppercase()) {
        return Some(format!("{}@{method}", segments.join(".")));
    }
    if segments.len() == 1 {
        if let Some(owner) = receiver_types.get(*first) {
            return Some(format!("{owner}@{method}"));
        }
    }
    Some(format!("@{method}"))
}
