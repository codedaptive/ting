//! `exported_member`: the last answer for a named import, a member of something the file exports.

use super::export_want::ExportWant;
use super::exported_nodes::is_js_family_file;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

/// The first node of `file` (index order) flagged exported whose qualified name differs from its name, named the
/// member a namespace want reads or else the exported name: `export const { f } = d` exports `d::f` (#2945). Only a
/// JS-family file has such members; a default want names none (fork `exportedMember`, import-resolver.ts:4426-4434
/// at 4fdda779).
pub fn exported_member(file: &str, want: &ExportWant, ctx: &dyn ResolutionContext) -> Option<Node> {
    let name = match (want.is_default, want.is_namespace) {
        (true, _) => return None,
        (false, true) => want.member_name.as_deref().filter(|m| !m.is_empty())?,
        (false, false) => want.exported_name.as_str(),
    };
    if !is_js_family_file(file) {
        return None;
    }
    ctx.get_nodes_in_file(file)
        .into_iter()
        .find(|n| n.is_exported == Some(true) && n.qualified_name != n.name && n.name == name)
}
