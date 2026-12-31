use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

pub(crate) fn qualified_prefix_names(
    ctx: &dyn ResolutionContext,
    language: Language,
    prefix: &str,
) -> BTreeSet<String> {
    let kinds = [
        NodeKind::Class,
        NodeKind::Struct,
        NodeKind::Interface,
        NodeKind::Trait,
        NodeKind::Enum,
        NodeKind::Union,
        NodeKind::Function,
        NodeKind::TypeAlias,
        NodeKind::Namespace,
    ];
    let files = ctx
        .get_nodes_by_qualified_name(prefix.trim_end_matches("::"))
        .into_iter()
        .filter(|node| node.language == language && node.kind == NodeKind::Namespace)
        .map(|node| node.file_path)
        .collect::<BTreeSet<_>>();
    let mut names = BTreeSet::new();
    for file in files {
        for node in ctx.shared_nodes_in_file(&file).iter() {
            if node.language == language
                && kinds.contains(&node.kind)
                && node.qualified_name.starts_with(prefix)
            {
                names.insert(node.name.clone());
            }
        }
    }
    names
}
