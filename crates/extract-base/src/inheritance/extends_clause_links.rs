//! The supertypes of an `extends_clause`, `superclass`, PHP `base_clause` or Java `extends_interfaces`
//! (f2b04c92 tree-sitter.ts:7816-7898).

use crate::inheritance::supertype_name;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::syntax::scala_base_type_name;

/// Each supertype as `(name, kind, position)`. Scala packs every `with` supertype into the one clause, each unwrapped
/// to its base type name; Dart's `superclass` holds the base as `extends` and its `with` mixins as `implements`; any
/// other clause names its `type_list` entries, or its first named child, by base name (`Store<T>` is `Store`).
pub(crate) fn extends_clause_links<'tree>(
    clause: Node<'tree>,
    source: &WalkSource<'_>,
    language: Language,
) -> Vec<(String, EdgeKind, Node<'tree>)> {
    let mut cursor = clause.walk();
    let children: Vec<Node> = clause.named_children(&mut cursor).collect();
    if language == Language::Scala {
        return children
            .into_iter()
            .filter_map(|target| Some((scala_base_type_name(Some(target), source)?, EdgeKind::Extends, target)))
            .collect();
    }
    if language == Language::Dart && clause.kind() == "superclass" {
        let mut links = Vec::new();
        for child in children {
            if child.kind() == "type_identifier" {
                links.push((source.node_text(child).to_string(), EdgeKind::Extends, child));
            } else if child.kind() == "mixins" {
                let mut inner = child.walk();
                links.extend(
                    child
                        .named_children(&mut inner)
                        .filter(|m| m.kind() == "type_identifier")
                        .map(|m| (source.node_text(m).to_string(), EdgeKind::Implements, m)),
                );
            }
        }
        return links;
    }
    let targets: Vec<Node> = match children.iter().find(|c| c.kind() == "type_list") {
        Some(list) => {
            let mut inner = list.walk();
            list.named_children(&mut inner).collect()
        }
        None => children.into_iter().take(1).collect(),
    };
    targets
        .into_iter()
        .map(|target| (supertype_name(target, source), EdgeKind::Extends, target))
        .collect()
}
