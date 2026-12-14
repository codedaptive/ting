//! Rust impl targets use AST scopes and explicit use bindings (4fdda779 tree-sitter.ts:8419-8582).

use crate::symbols::{rust_file_module_path, rust_scope_binding, rust_type_path, RustTypeBinding};
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// Only extracted struct/union/enum declarations resolve, so later types stay unresolved. A bare head searches
/// outward through lexical and module scopes; module-path tails search only that module's direct items.
/// Explicit uses rewrite from their own scope, declarations win over uses, and wildcards bind nothing.
/// crate/self/super anchor at modules, while leading :: names an external crate and resolves nothing here.
/// crate paths try the file-module-prefix-stripped reading before the as-written reading; the prefix is only
/// a location guess, without Cargo or #[path]. These deliberately preserve the fork's outward over-matching.
pub(crate) fn find_type_in_scope(ctx: &NativeWalker, implementation: Node) -> Option<String> {
    // Each crate path has a stripped-first reading and an as-written fallback. An explicit stack preserves
    // that ordering without recursive scope walks, including when a use rewrite introduces another crate path.
    let mut readings = vec![(
        rust_type_path(implementation.child_by_field_name("type"), &ctx.walk_source()),
        implementation.parent(),
        0,
        false,
    )];
    while let Some((mut parts, mut scope, mut rewrites, mut exact)) = readings.pop() {
        loop {
            let Some(first) = parts.first() else {
                break;
            };
            if first == "::" {
                break;
            }
            if !exact && matches!(first.as_str(), "crate" | "self" | "super") {
                let (anchored, fallback) = anchor(&mut parts, scope, ctx.file_path);
                scope = anchored;
                exact = true;
                if let Some(fallback) = fallback {
                    readings.push((fallback, scope, rewrites, true));
                }
            }
            let Some((found_scope, binding)) = rust_scope_binding(scope, &parts, exact, &ctx.walk_source()) else {
                break;
            };
            match binding {
                RustTypeBinding::Declaration(head) if parts.len() == 1 => {
                    if let Some(id) = ctx.rust_type_ids.get(&ctx.layer.start_byte(head)) {
                        return Some(id.clone());
                    }
                    break;
                }
                RustTypeBinding::Declaration(head) => {
                    scope = head.child_by_field_name("body");
                    parts.remove(0);
                    exact = true;
                }
                RustTypeBinding::Use(mut bound) => {
                    // Eight rewrites is the fork's per-reading limit, bounding cycles of aliases.
                    if rewrites >= 8 {
                        break;
                    }
                    rewrites += 1;
                    bound.extend(parts.into_iter().skip(1));
                    parts = bound;
                    scope = Some(found_scope);
                    exact = false;
                }
            }
        }
    }
    None
}

fn anchor<'tree>(
    parts: &mut Vec<String>,
    mut scope: Option<Node<'tree>>,
    file: &str,
) -> (Option<Node<'tree>>, Option<Vec<String>>) {
    if parts[0] == "crate" {
        while let Some(parent) = scope.and_then(|node| node.parent()) {
            scope = Some(parent);
        }
        parts.remove(0);
        let module = rust_file_module_path(file);
        if !module.is_empty() && parts.starts_with(&module) {
            let fallback = parts.clone();
            parts.drain(..module.len());
            return (scope, Some(fallback));
        }
        return (scope, None);
    }
    scope = module_scope(scope);
    if parts[0] == "self" {
        parts.remove(0);
    }
    while parts.first().is_some_and(|part| part == "super") {
        scope = module_scope(scope.and_then(|node| node.parent()).and_then(|node| node.parent()));
        parts.remove(0);
    }
    (scope, None)
}

fn module_scope(mut scope: Option<Node>) -> Option<Node> {
    while let Some(parent) = scope.and_then(|node| node.parent()) {
        if parent.kind() == "mod_item" {
            break;
        }
        scope = Some(parent);
    }
    scope
}

use extract_base_context::Walker as _;
