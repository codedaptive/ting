//! Bounded whole-file value-read pass from f2b04c92 tree-sitter.ts:1338-1493.

use extract_base_context::Walker as _;
use crate::context::{NativeWalker, ValueRefScope};
use ::shared_files::is_generated_file;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::references::{binding_names, value_refs_enabled};
use std::collections::{HashMap, HashSet};

impl NativeWalker<'_> {
    pub(crate) fn flush_value_refs(&mut self, root: Node) {
        let mut targets = std::mem::take(&mut self.dependencies.targets);
        let scopes = std::mem::take(&mut self.dependencies.scopes);
        if !value_refs_enabled(self.extractor.language(), self.value_refs)
            || is_generated_file(self.file_path)
            || targets.is_empty()
            || scopes.is_empty()
        {
            return;
        }
        // Bound the declaration census and each reader scan at 20,000 nodes to limit work on large trees.
        let mut stack = vec![root];
        let mut counts = HashMap::new();
        let mut visited = 0;
        while let Some(node) = stack.pop().filter(|_| visited < 20_000) {
            visited += 1;
            for name in binding_names(node, self.walk_source()) {
                if targets.contains_key(name) {
                    *counts.entry(name.to_string()).or_insert(0) += 1;
                }
            }
            let mut cursor = node.walk();
            stack.extend(node.named_children(&mut cursor));
        }
        targets.retain(|name, (_, count)| counts.get(name).is_none_or(|declared| declared <= count));
        for scope in scopes {
            let Some(syntax) = scope_syntax(root, &scope, &self.walk_source()) else {
                continue;
            };
            let mut stack = vec![syntax];
            if syntax.kind() != "defProc" {
                if let Some(sibling) = syntax
                    .next_named_sibling()
                    .filter(|n| matches!(n.kind(), "function_body" | "block"))
                {
                    stack.push(sibling);
                }
            }
            let mut seen = HashSet::new();
            let mut visited = 0;
            while let Some(node) = stack.pop().filter(|_| visited < 20_000) {
                visited += 1;
                if matches!(node.kind(), "identifier" | "constant" | "name" | "simple_identifier") {
                    let name = self.walk_source().node_text(node);
                    if let Some((id, _)) = targets.get(name).filter(|(id, _)| *id != scope.id && name != scope.name) {
                        if seen.insert(id.clone()) {
                            self.result.edges.push(Edge {
                                source: scope.id.clone(),
                                target: id.clone(),
                                kind: EdgeKind::References,
                                metadata: Some(serde_json::Map::from_iter([(
                                    "valueRef".into(),
                                    serde_json::Value::Bool(true),
                                )])),
                                line: None,
                                column: None,
                                provenance: None,
                            });
                        }
                    }
                }
                let mut cursor = node.walk();
                stack.extend(node.named_children(&mut cursor));
            }
        }
    }
}

/// The reader node itself (the fork keeps the node object, tree-sitter.ts:1326). The innermost node over its extent can
/// be a child spanning the same bytes, as Dart's `method_signature` wraps a `function_signature`. Climb to the
/// recorded kind so the sibling-body check (1454-1455) uses the reader's next sibling, not the child's.
fn scope_syntax<'tree>(root: Node<'tree>, scope: &ValueRefScope, source: &WalkSource<'_>) -> Option<Node<'tree>> {
    let mut node = source.descendant_for_byte_range(root, scope.range.start..scope.range.end)?;
    while node.kind() != scope.kind {
        node = node.parent().filter(|parent| source.byte_range(*parent) == scope.range)?;
    }
    Some(node)
}
