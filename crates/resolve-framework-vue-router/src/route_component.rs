//! `route_component`: the component a route's reference names (fork frameworks/vue-router.ts:356-381).

use crate::file_by_suffix::file_by_suffix;
use crate::vue_component_named::vue_component_named;
use crate::vue_file_language::vue_file_language;
use resolve_import_scope::import_mappings_of;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_paths_import::resolve_import_path;
use ::resolve_base_config::ProjectConfig;
use ::shared_model::{Language, Node, NodeKind};

/// The component `encoded` names from the routes file `from_file`. A lazy `import:<spec>#<Name>` names a file; an
/// identifier's file is the one the routes file imports it from. The specifier is resolved as the routes file would
/// import it, the project's tsconfig or jsconfig aliases loaded on first use through `ProjectConfig::default()` (as
/// the fork's `resolveImportPath` with its context), or else as the one file of the app whose path ends like the
/// specifier, and that file's component is the answer. Failing that, a component by name, unless the name is
/// `index` (which fits every `…/index.vue`).
pub fn route_component(encoded: &str, from_file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let lazy = encoded.strip_prefix("import:").and_then(|rest| rest.rsplit_once('#'));
    let (spec, name) = match lazy {
        Some((spec, name)) if !spec.is_empty() && !name.is_empty() => (Some(spec.to_string()), name),
        _ => {
            let imports = import_mappings_of(from_file, vue_file_language(from_file), ctx);
            (imports.into_iter().find(|m| m.local_name == encoded).map(|m| m.source), encoded)
        }
    };
    let file = spec.and_then(|spec| {
        resolve_import_path(&spec, from_file, Language::Vue, ctx, &ProjectConfig::default())
            .or_else(|| file_by_suffix(&spec, from_file, ctx))
    });
    if let Some(component) = file.and_then(|file| component_in_file(&file, ctx)) {
        return Some(component);
    }
    if name == "index" {
        return None;
    }
    vue_component_named(name, from_file, ctx)
}

/// :378-381: the file's first component node, else its first function named with a capital; the lazy import's name
/// plays no part in the choice.
fn component_in_file(file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let nodes = ctx.get_nodes_in_file(file);
    let capitalised = |n: &&Node| n.kind == NodeKind::Function && n.name.starts_with(|c: char| c.is_ascii_uppercase());
    nodes.iter().find(|n| n.kind == NodeKind::Component).or_else(|| nodes.iter().find(capitalised)).cloned()
}
