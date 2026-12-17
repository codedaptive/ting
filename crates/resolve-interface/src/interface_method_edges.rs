//! Same-key override pairing and emission (4fdda779, callback-synthesizer.ts:1834-1881).

use std::collections::{HashMap, HashSet};

use crate::override_filter::override_filter;
use resolve_synthesis_graph::MAX_CALLBACKS_PER_CHANNEL;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Language, Node, Provenance};

/// Calls from each of a base's methods to the implementation methods sharing its `key` (the base's `method_key`),
/// at most `MAX_CALLBACKS_PER_CHANNEL`, skipping pairs already in `seen`. Where the name is overloaded on either side,
/// a base pairs only with the methods `override_filter` keeps (4fdda779:1781, :1860-1861): a C# base with the
/// overloads repeating its parameter types.
pub(crate) fn interface_method_edges(
    base_methods: &[Node],
    impl_methods: &[Node],
    key: fn(&Node) -> String,
    ctx: &dyn ResolutionContext,
    seen: &mut HashSet<String>,
) -> Vec<Edge> {
    let impls_by_key = group_methods(impl_methods, key);
    // The overload count is by name, as the fork's declaredNamed (4fdda779:1782-1791).
    let bases_by_name = group_methods(base_methods, |method| method.name.clone());
    let mut edges = Vec::new();
    for base in base_methods {
        if edges.len() >= MAX_CALLBACKS_PER_CHANNEL {
            break;
        }
        let Some(impls) = impls_by_key.get(&key(base)) else {
            continue;
        };
        let candidates = if impls.len() > 1 || bases_by_name[&base.name].len() > 1 {
            override_filter(base, impls, ctx)
        } else {
            impls.clone()
        };
        for method in candidates {
            if edges.len() >= MAX_CALLBACKS_PER_CHANNEL {
                break;
            }
            if unrelated(base, method) || !seen.insert(format!("{}>{}", base.id, method.id)) {
                continue;
            }
            edges.push(Edge {
                source: base.id.clone(),
                target: method.id.clone(),
                kind: EdgeKind::Calls,
                line: Some(base.start_line),
                column: None,
                provenance: Some(Provenance::Heuristic),
                metadata: Some(serde_json::Map::from_iter([
                    ("synthesizedBy".into(), "interface-impl".into()),
                    ("via".into(), method.name.clone().into()),
                    (
                        "registeredAt".into(),
                        format!("{}:{}", method.file_path, method.start_line).into(),
                    ),
                ])),
            });
        }
    }
    edges
}

fn group_methods(methods: &[Node], key: fn(&Node) -> String) -> HashMap<String, Vec<&Node>> {
    let mut by_key = HashMap::<String, Vec<&Node>>::new();
    for method in methods {
        by_key.entry(key(method)).or_default().push(method);
    }
    by_key
}

fn unrelated(base: &Node, method: &Node) -> bool {
    // JS/TS statics override statics only (4fdda779, callback-synthesizer.ts:1864-1868).
    base.id == method.id
        || (matches!(
            method.language,
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
        ) && (base.is_static == Some(true)) != (method.is_static == Some(true)))
}
