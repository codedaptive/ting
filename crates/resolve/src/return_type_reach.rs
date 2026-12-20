use crate::name_match::method_on_type::supertype_names;
use crate::swift::type_visibility::SwiftMemo;
use crate::ReturnTypeReach;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::same_language_family;
use ::shared::{Language, Node, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

pub fn return_type_reach(
    ctx: &dyn ResolutionContext,
    _path: &str,
    before: &[Node],
    after: &[Node],
    _before_text: Option<&str>,
) -> ReturnTypeReach {
    use Language::*;
    let mut reach = ReturnTypeReach::default();
    let mut receivers = BTreeMap::<Language, BTreeSet<String>>::new();
    let mut names = BTreeSet::new();
    for ((lang, kind, qualified), (name, [old, new])) in declarations(before, after) {
        if old == new {
            continue;
        }
        match lang {
            C | Cpp | Vbnet | Dart | Pascal => {
                reach.unknown.insert(lang);
            }
            Go if kind == NodeKind::Function && old.is_empty() != new.is_empty() => {
                reach.unknown.insert(Go);
            }
            Rust | Swift | Objc | Java | Kotlin | Scala | Go => {
                let types = receivers.entry(lang).or_default();
                add_types(types, lang, qualified, old.union(&new).copied());
                names.insert((lang, name));
            }
            _ => {}
        }
    }
    for (lang, name) in names {
        for node in ctx.get_nodes_by_name(name) {
            if node.language == lang && callable(&node) {
                add_types(
                    receivers.entry(lang).or_default(),
                    lang,
                    &node.qualified_name,
                    declared(&node),
                );
            }
        }
    }
    let swift = SwiftMemo::default();
    for (lang, mut types) in receivers {
        let mut frontier = types.clone();
        for _ in 0..4 {
            frontier = frontier
                .iter()
                .flat_map(|ty| supertype_names(ty, lang, ctx, &swift))
                .filter(|parent| types.insert(parent.clone()))
                .collect();
        }
        visit_methods(ctx, lang, before, after, |method| {
            if matches_owner(method, &types) {
                reach.target_names.insert(method.name.clone());
            }
        });
    }
    reach.parked_keys.clone_from(&reach.target_names);
    reach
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

fn callable(node: &Node) -> bool {
    matches!(node.kind, NodeKind::Method | NodeKind::Function)
}

fn declared(node: &Node) -> Option<&str> {
    match node.return_type.as_deref() {
        None if node.language == Language::Pascal => node.signature.as_deref(),
        Some("") => None,
        other => other,
    }
}

type Declarations<'a> = BTreeMap<(Language, NodeKind, &'a str), (&'a str, [BTreeSet<&'a str>; 2])>;

fn declarations<'a>(before: &'a [Node], after: &'a [Node]) -> Declarations<'a> {
    let mut groups = Declarations::new();
    for (side, nodes) in [before, after].into_iter().enumerate() {
        for node in nodes.iter().filter(|node| callable(node)) {
            if let Some(ty) = declared(node) {
                let key = (node.language, node.kind, node.qualified_name.as_str());
                let (_, sets) = groups.entry(key).or_insert_with(|| (&node.name, Default::default()));
                sets[side].insert(ty);
            }
        }
    }
    groups
}

fn add_types<'a>(
    types: &mut BTreeSet<String>,
    lang: Language,
    qualified: &str,
    declared: impl IntoIterator<Item = &'a str>,
) {
    let owner = qualified.rsplit("::").nth(1);
    if lang == Language::Objc {
        types.extend(owner.map(str::to_owned));
    }
    for ty in declared {
        if ty == "self" {
            types.extend(owner.map(str::to_owned));
        } else {
            types.insert(ty.to_owned());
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
