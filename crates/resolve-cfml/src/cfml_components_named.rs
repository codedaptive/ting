//! `cfml_components_named`: the CFML components with a name.

use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The CFML or CFScript classes and interfaces named exactly `name`, in index order (the candidate filter of fork
/// `resolveCfmlComponentPath`, index.ts:3988-3995).
pub(crate) fn cfml_components_named(name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    ctx.get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Class | NodeKind::Interface)
                && matches!(n.language, Language::Cfml | Language::Cfscript)
        })
        .collect()
}
