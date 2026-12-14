//! One `imports` ref per binding of a Rust `use` declaration (f2b04c92 tree-sitter.ts:5041-5105).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::positions::WalkSource;

/// Each binding by its full path (`self::sub::Item`, not `Item`), so the resolver can resolve the module prefix
/// and disambiguate common leaf names; an alias links its source path. A wildcard, and a path ending in `self`,
/// `super` or `crate`, binds no leaf.
pub(crate) fn emit_rust_use_binding_refs(ctx: &mut NativeWalker, node: Node) {
    let mut paths = Vec::new();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_use_paths(child, "", &ctx.walk_source(), &mut paths);
    }
    for (path, at) in paths {
        let leaf = path.rsplit("::").next().unwrap_or("");
        if matches!(leaf, "" | "self" | "super" | "crate" | "*") {
            continue;
        }
        ctx.add_ref(path, EdgeKind::Imports, at);
    }
}

fn collect_use_paths<'tree>(node: Node<'tree>, prefix: &str, source: &WalkSource<'_>, paths: &mut Vec<(String, Node<'tree>)>) {
    let join = |segment: &str| match prefix {
        "" => segment.to_string(),
        _ => format!("{prefix}::{segment}"),
    };
    match node.kind() {
        "identifier" => paths.push((join(source.node_text(node)), node)),
        "scoped_identifier" => paths.push((join(source.node_text(node).trim()), node)),
        // `path::{ ... }`: the group's path prefixes each item.
        "scoped_use_list" => {
            let segment = node.child_by_field_name("path").map_or("", |p| source.node_text(p).trim());
            let group_prefix = if segment.is_empty() {
                prefix.to_string()
            } else {
                join(segment)
            };
            let list = node.child_by_field_name("list").or_else(|| {
                let mut cursor = node.walk();
                let found = node.named_children(&mut cursor).find(|c| c.kind() == "use_list");
                found
            });
            if let Some(list) = list {
                collect_use_paths(list, &group_prefix, source, paths);
            }
        }
        "use_list" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                collect_use_paths(child, prefix, source, paths);
            }
        }
        "use_as_clause" => {
            if let Some(path) = node.child_by_field_name("path").or_else(|| node.named_child(0)) {
                collect_use_paths(path, prefix, source, paths);
            }
        }
        _ => {}
    }
}
