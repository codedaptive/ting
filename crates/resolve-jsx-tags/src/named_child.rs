//! `named_child`: a tag's component among nodes of its name, once neither the file nor a project import settles
//! it (4fdda779 callback-synthesizer.ts:2199-2219).

use ::shared_model::{Node, NodeKind};

use resolve_jsx_files::ImportsOf;
use resolve_jsx_files::JsxFile;
use resolve_jsx_candidates::is_jsx_child_language;

/// With no candidate, the file's default import of a module whose one component goes by another name
/// (`<RNCSegmentedControlNativeComponent>`, a `requireNativeComponent` module's default export); a named import
/// names an export of its own, which a barrel's one component is not. With one candidate, that one. With several,
/// the one in the file the name is imported from, else the first in a JSX child language, else the first.
pub(crate) fn named_child(
    f: &JsxFile<'_>,
    name: &str,
    candidates: Vec<Node>,
    imports: ImportsOf<'_>,
) -> Option<Node> {
    if candidates.is_empty() {
        let is_default = f.mappings().iter().any(|m| m.local_name == name && m.is_default);
        let from = if is_default { f.imports(imports).get(name) } else { None };
        let mut components = from
            .map(|from| f.ctx.get_nodes_in_file(from))
            .unwrap_or_default()
            .into_iter()
            .filter(|n| n.kind == NodeKind::Component);
        return match (components.next(), components.next()) {
            (Some(only), None) => Some(only),
            _ => None,
        };
    }
    if candidates.len() == 1 {
        return candidates.into_iter().next();
    }
    if let Some(from) = f.imports(imports).get(name) {
        if let Some(imported) = candidates.iter().find(|n| &n.file_path == from) {
            return Some(imported.clone());
        }
    }
    let preferred = candidates.iter().position(|n| is_jsx_child_language(n.language));
    candidates.into_iter().nth(preferred.unwrap_or(0))
}
