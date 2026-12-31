use crate::return_type_reach_go::return_type_reach_go;
use crate::return_type_reach_methods::return_type_reach_methods;
use crate::return_type_reach_python::return_type_reach_python;
use crate::ReturnTypeReach;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

pub fn return_type_reach(
    ctx: &dyn ResolutionContext,
    path: &str,
    before: &[Node],
    after: &[Node],
    before_text: Option<&str>,
) -> ReturnTypeReach {
    use Language::*;
    let mut reach = ReturnTypeReach::default();
    let mut receivers = BTreeMap::<Language, BTreeSet<String>>::new();
    let mut names = BTreeSet::new();
    for ((lang, kind, qualified), sides) in declarations(before, after) {
        if lang == Python {
            return_type_reach_python(ctx, path, before_text, sides, &mut reach);
            continue;
        }
        let [old, new] = sides.each_ref().map(|nodes| {
            nodes.iter().filter_map(|node| declared(node)).collect::<BTreeSet<_>>()
        });
        if lang == Go && return_type_reach_go(kind, &sides, old.is_empty(), new.is_empty()) {
            reach.unknown.insert(Go);
            continue;
        }
        if old == new {
            continue;
        }
        match lang {
            C | Cpp | Vbnet | Dart | Pascal => {
                reach.unknown.insert(lang);
            }
            Rust | Swift | Objc | Java | Kotlin | Scala | Go => {
                let types = receivers.entry(lang).or_default();
                add_types(types, lang, qualified, old.union(&new).copied());
                names.extend(sides.into_iter().flatten().map(|node| (lang, node.name.as_str())));
            }
            _ => {}
        }
    }
    add_namesakes(ctx, names, &mut receivers);
    return_type_reach_methods(ctx, before, after, receivers, &mut reach.target_names);
    reach.parked_keys.clone_from(&reach.target_names);
    reach
}

fn add_namesakes(
    ctx: &dyn ResolutionContext,
    names: BTreeSet<(Language, &str)>,
    receivers: &mut BTreeMap<Language, BTreeSet<String>>,
) {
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

type Declarations<'a> = BTreeMap<(Language, NodeKind, &'a str), [Vec<&'a Node>; 2]>;

fn declarations<'a>(before: &'a [Node], after: &'a [Node]) -> Declarations<'a> {
    let mut groups = Declarations::new();
    for (side, nodes) in [before, after].into_iter().enumerate() {
        for node in nodes.iter().filter(|node| callable(node)) {
            let key = (node.language, node.kind, node.qualified_name.as_str());
            groups.entry(key).or_default()[side].push(node);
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
