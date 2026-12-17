//! `exported_local`: the component behind a module's own export of a local name (4fdda779
//! frameworks/react.ts:554-590).

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_exports::default_export_binding;
use ::shared_model::{Node, NodeKind};

use resolve_react_scopes::is_exported_component_kind;
use crate::max_reexport_hops::MAX_REEXPORT_HOPS;
use resolve_react_loaders::handed_component;
use resolve_react_bindings::held_binding;
use resolve_import_scope::import_mappings_of;
use resolve_react_bindings::script_language;
use resolve_react_loaders::wrapped_component;

/// The node id `file` exports as `name` through its own export of `local` (`code` is the file's comment-stripped
/// text). The node declaring the binding, followed through constants that hold another binding (outline's `const
/// Avatar = AvatarWithHoverCard; export { Avatar }`), then through what a value wraps (`observer(function Page_()
/// {…})`, `memo(Blurhash)`). Else the import the binding names, read through `forward(source, exported name)`: `import
/// { Page } from './page'; export { Page }`. `export default withAuth(Page)` hands over no binding of its own, so
/// `None`. A held binding that leads nowhere leaves the value itself the export.
pub(crate) fn exported_local(
    file: &str,
    name: &str,
    local: &str,
    code: &str,
    ctx: &dyn ResolutionContext,
    forward: &mut dyn FnMut(&str, &str) -> Option<String>,
) -> Option<String> {
    let nodes = ctx.get_nodes_in_file(file);
    let declared_as = |binding: &str| -> Option<&Node> {
        let mut named = nodes
            .iter()
            .filter(|n| n.name == binding && is_exported_component_kind(n.kind));
        let first = named.clone().next();
        named.find(|n| n.qualified_name == binding).or(first)
    };
    let exported = declared_as(local);
    let mut binding = local.to_string();
    let mut declared = exported;
    for _ in 0..MAX_REEXPORT_HOPS {
        let Some(held) = declared
            .filter(|d| d.kind == NodeKind::Constant)
            .and_then(|d| held_binding(d, ctx))
        else {
            break;
        };
        declared = declared_as(&held);
        binding = held;
    }
    if let Some(declared) = declared {
        let wrapped = match declared.kind {
            NodeKind::Constant | NodeKind::Variable => wrapped_component(declared, ctx),
            NodeKind::Component => handed_component(declared, ctx, &nodes),
            _ => None,
        };
        return Some(wrapped.map_or_else(|| declared.id.clone(), |w| w.id));
    }
    if binding == local
        && name == "default"
        && default_export_binding(code).as_deref() != Some(local)
    {
        return None;
    }
    let imported = import_mappings_of(file, script_language(file), ctx)
        .into_iter()
        .find(|m| m.local_name == binding);
    let id = imported.filter(|m| !m.is_namespace).and_then(|m| {
        let exported_name = if m.is_default {
            "default"
        } else {
            m.exported_name.as_str()
        };
        forward(&m.source, exported_name)
    });
    id.or_else(|| exported.map(|n| n.id.clone()))
}
