//! `has_esm_default_export`: whether a module has an ES default export at all.

use std::sync::OnceLock;

use regex::Regex;

use super::exported_nodes::exported_nodes;
use super::exported_nodes::is_js_family_file;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::NodeKind;

fn statement_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^[ \t]*export\s+default\b").expect("static pattern"))
}

/// Whether the module is a single-file component, or a JS-family file with an `export default` statement. A CommonJS
/// module has none, though its `exports.x = function` declarations are exported and would feed the
/// first-exported-function guess.
pub fn has_esm_default_export(file: &str, ctx: &dyn ResolutionContext) -> bool {
    if exported_nodes(file, ctx)
        .iter()
        .any(|n| n.kind == NodeKind::Component)
    {
        return true;
    }
    is_js_family_file(file)
        && ctx
            .read_file(file)
            .is_some_and(|source| source.contains("default") && statement_re().is_match(&source))
}
