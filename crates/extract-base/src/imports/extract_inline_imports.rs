//! Statements that import several modules, one node each (f2b04c92 tree-sitter.ts:4841-4948).

use extract_base_context::Walker as _;
use crate::imports::push_php_use_ref;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};

/// Python `import os, sys`, Go single and grouped imports, and PHP grouped `use X\{A, B}`: one import node and one
/// `imports` ref per module. True when the statement was one of these shapes, so no fallback node is made.
pub(crate) fn extract_inline_imports(ctx: &mut NativeWalker, node: Node, statement: &str) -> bool {
    match ctx.extractor.language() {
        Language::Python if node.kind() == "import_statement" => {
            // `import a.b.c` of an internal module links the module file (Django's `ready(): import app.signals`).
            let modules: Vec<Node> = named_children(node)
                .into_iter()
                .filter_map(|child| match child.kind() {
                    "dotted_name" => Some(child),
                    "aliased_import" => named_children(child).into_iter().find(|c| c.kind() == "dotted_name"),
                    _ => None,
                })
                .collect();
            for module in modules {
                let name = ctx.walk_source().node_text(module).to_string();
                create_import(ctx, &name, node, statement.to_string());
                ctx.add_ref(name, EdgeKind::Imports, module);
            }
            true
        }
        Language::Go => {
            let children = named_children(node);
            let specs = match children.iter().find(|c| c.kind() == "import_spec_list") {
                Some(list) => named_children(*list)
                    .into_iter()
                    .filter(|c| c.kind() == "import_spec")
                    .collect(),
                None => children
                    .into_iter()
                    .filter(|c| c.kind() == "import_spec")
                    .take(1)
                    .collect::<Vec<_>>(),
            };
            for spec in specs {
                let literal = named_children(spec)
                    .into_iter()
                    .find(|c| c.kind() == "interpreted_string_literal");
                let path = literal.map_or_else(String::new, |l| ctx.walk_source().node_text(l).replace(['\'', '"'], ""));
                if !path.is_empty() {
                    create_import(ctx, &path, spec, ctx.walk_source().node_text(spec).trim().to_string());
                    ctx.add_ref(path, EdgeKind::Imports, spec);
                }
            }
            true
        }
        Language::Php => extract_php_use_group(ctx, node, statement),
        _ => false,
    }
}

fn extract_php_use_group(ctx: &mut NativeWalker, node: Node, statement: &str) -> bool {
    let children = named_children(node);
    let prefix = children.iter().find(|c| c.kind() == "namespace_name");
    let group = children.iter().find(|c| c.kind() == "namespace_use_group");
    let (Some(prefix), Some(group)) = (prefix, group) else {
        return false;
    };
    let prefix = ctx.walk_source().node_text(*prefix).to_string();
    let clauses = named_children(*group)
        .into_iter()
        .filter(|c| matches!(c.kind(), "namespace_use_group_clause" | "namespace_use_clause"));
    for clause in clauses {
        let inner = named_children(clause);
        let name = match inner.iter().find(|c| c.kind() == "namespace_name") {
            Some(namespace) => named_children(*namespace).into_iter().find(|c| c.kind() == "name"),
            None => inner.into_iter().find(|c| c.kind() == "name"),
        };
        if let Some(name) = name {
            let full_path = format!("{prefix}\\{}", ctx.walk_source().node_text(name));
            create_import(ctx, &full_path, node, statement.to_string());
            push_php_use_ref(ctx, &full_path, node);
        }
    }
    true
}

fn create_import(ctx: &mut NativeWalker, name: &str, syntax: Node, signature: String) {
    ctx.create_node(
        NodeKind::Import,
        name,
        syntax,
        NodeExtra {
            signature: Some(signature),
            ..NodeExtra::default()
        },
    );
}

fn named_children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}
