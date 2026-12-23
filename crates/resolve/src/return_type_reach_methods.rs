use crate::name_match::method_on_type::{supertype_names, MAX_SUPERTYPE_DEPTH};
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::same_language_family;
use ::shared::{Language, Node, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn return_type_reach_methods(
    ctx: &dyn ResolutionContext,
    before: &[Node],
    after: &[Node],
    receivers: BTreeMap<Language, BTreeSet<String>>,
    targets: &mut BTreeSet<String>,
) {
    let swift = SwiftMemo::default();
    for (lang, mut types) in receivers {
        let mut frontier = types.clone();
        for _ in 0..MAX_SUPERTYPE_DEPTH {
            frontier = frontier
                .iter()
                .flat_map(|ty| supertype_names(ty, lang, ctx, &swift))
                .filter(|parent| types.insert(parent.clone()))
                .collect();
        }
        visit_methods(ctx, lang, before, after, |method| {
            if matches_owner(method, &types) {
                targets.insert(method.name.clone());
            }
        });
    }
}

fn visit_methods(
    ctx: &dyn ResolutionContext,
    lang: Language,
    before: &[Node],
    after: &[Node],
    mut visit: impl FnMut(&Node),
) {
    for &candidate in Language::ALL {
        if same_language_family(candidate, lang) {
            for method in ctx.get_nodes_by_language_and_kind(candidate, NodeKind::Method) {
                visit(&method);
            }
        }
    }
    for node in before.iter().chain(after) {
        if node.kind == NodeKind::Method && same_language_family(node.language, lang) {
            visit(node);
        }
    }
}

fn matches_owner(method: &Node, types: &BTreeSet<String>) -> bool {
    let Some(mut owner) = method
        .qualified_name
        .strip_suffix(method.name.as_str())
        .and_then(|prefix| prefix.strip_suffix("::"))
    else {
        return false;
    };
    while !types.contains(owner) {
        let Some((_, tail)) = owner.split_once("::") else {
            return false;
        };
        owner = tail;
    }
    true
}
