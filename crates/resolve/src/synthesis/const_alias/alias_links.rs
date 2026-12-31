use super::alias_target::alias_target;
use super::aliased_paths::aliased_paths;
use super::initializer_of::initializer_of;
use super::is_fn_kind::is_fn_kind;
use super::is_value::is_value;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::{is_generated_file, Node};

pub(super) fn alias_links(
    alias: &Node,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Vec<(Node, String)> {
    let paths = initializer_of(alias, ctx).map(|i| aliased_paths(&i)).unwrap_or_default();
    if paths.is_empty() || is_generated_file(&alias.file_path) {
        return Vec::new();
    }
    paths
        .into_iter()
        .filter_map(|via| {
            alias_target(&via, alias, ctx, imports)
                .filter(|t| t.id != alias.id && (is_fn_kind(t) || is_value(t)))
                .map(|t| (t, via))
        })
        .collect()
}
