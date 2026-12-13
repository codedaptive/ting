//! Rust HTTP routes are discovered in attribute, Axum, then Actix pass order, each stamped with `updated_at`.

use crate::rust_actix_routes::rust_actix_routes;
use crate::rust_attribute_routes::rust_attribute_routes;
use crate::rust_axum_routes::rust_axum_routes;
use resolve_framework_api::FrameworkExtractionResult;
use ::strip_comments::strip_comments::strip_comments_for_regex;
use ::strip_comments::strip_comments::CommentLang;

pub(crate) fn extract_rust(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    if !file.ends_with(".rs") {
        return FrameworkExtractionResult::default();
    }
    let safe = strip_comments_for_regex(content, CommentLang::Rust);
    let mut result = rust_attribute_routes(file, content, &safe, updated_at);
    for batch in [
        rust_axum_routes(file, content, &safe, updated_at),
        rust_actix_routes(file, content, &safe, updated_at),
    ] {
        result.nodes.extend(batch.nodes);
        result.references.extend(batch.references);
    }
    result
}
