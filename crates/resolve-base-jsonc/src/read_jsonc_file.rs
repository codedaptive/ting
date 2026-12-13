//! `read_jsonc_file`: a JSON-with-comments file as an ordered JSON object.

use super::ordered_json::OrderedJson;
use super::strip_jsonc::strip_jsonc;
use resolve_base_model::context::ResolutionContext;

/// Reads `path` through the context and parses it as JSONC. `None` when the file is missing, unparsable, or not an
/// object (a tsconfig, a package.json, an oh-package.json5 are all objects).
pub fn read_jsonc_file(ctx: &dyn ResolutionContext, path: &str) -> Option<OrderedJson> {
    let text = ctx.read_file(path)?;
    let parsed: OrderedJson = serde_json::from_str(&strip_jsonc(&text)).ok()?;
    parsed.is_object().then_some(parsed)
}
