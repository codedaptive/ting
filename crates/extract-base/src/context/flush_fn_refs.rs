//! Whole-file function/import gate and first-use deduplication (f2b04c92 tree-sitter.ts:1182-1287).

use crate::context::NativeWalker;
use ::shared_files::is_generated_file;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::tree_sitter::Node;
use crate::references::{function_ref_spec, go_ref_scope, CaptureMode};
use std::collections::{HashMap, HashSet};

impl NativeWalker<'_> {
    pub(crate) fn flush_fn_refs(&mut self, root: Node) {
        let candidates = std::mem::take(&mut self.dependencies.candidates);
        if is_generated_file(self.file_path) {
            return;
        }
        let Some(spec) = function_ref_spec(self.extractor.language()) else {
            return;
        };
        let mut names: HashSet<String> = self
            .result
            .nodes
            .iter()
            .filter(|n| {
                matches!(n.kind, NodeKind::Function | NodeKind::Method)
                    || (self.extractor.language() == Language::Python && n.kind == NodeKind::Class)
            })
            .map(|n| n.name.clone())
            .collect();
        for reference in &self.result.unresolved_references {
            if reference.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
                continue;
            }
            if let Some(name) = imported_name(&reference.reference_name) {
                names.insert(name.into());
            }
        }
        let mut survivors = Vec::new();
        for candidate in candidates {
            let name = &candidate.reference.reference_name;
            let file_initializer = candidate.reference.from_node_id.starts_with("file:")
                && matches!(candidate.mode, CaptureMode::Value | CaptureMode::List);
            if spec.address_only && !candidate.explicit && !file_initializer {
                continue;
            }
            let skips_gate = candidate.skip_gate
                || name.starts_with("this.")
                || name.contains("::")
                || (spec.ungated_initializers && file_initializer);
            if skips_gate || names.contains(name) {
                survivors.push(candidate);
            }
        }
        let mut counts = HashMap::new();
        for candidate in &survivors {
            *counts
                .entry((&candidate.reference.from_node_id, &candidate.reference.reference_name))
                .or_insert(0) += 1;
        }
        let mut seen = HashSet::new();
        for candidate in &survivors {
            let reference = &candidate.reference;
            let scope = if self.extractor.language() == Language::Go
                && !reference.reference_name.contains('.')
                && counts
                    .get(&(&reference.from_node_id, &reference.reference_name))
                    .is_some_and(|count| *count > 1)
            {
                self.layer
                    .descendant_for_byte_range(root, candidate.container.start..candidate.container.end)
                    .and_then(|node| go_ref_scope(node, &reference.reference_name, &self.walk_source()))
            } else {
                None
            };
            if seen.insert((reference.from_node_id.clone(), reference.reference_name.clone(), scope)) {
                self.result.unresolved_references.push(reference.clone());
            }
        }
    }
}

/// The name an import contributes to the gate (SIMPLE_NAME and QUALIFIED_IMPORT, tree-sitter.ts:1210-1224): a simple
/// name as it is, else the last segment of a dotted or backslashed path. Only the first character and the last segment
/// must start a name; the run between them may hold any name characters and separators (`codec.2.h` gives `h`).
fn imported_name(name: &str) -> Option<&str> {
    let starts_name = |b: &u8| b.is_ascii_alphabetic() || matches!(b, b'_' | b'$');
    let allowed = name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$' | b'.' | b'\\'));
    if !allowed || !name.as_bytes().first().is_some_and(starts_name) {
        return None;
    }
    name.rsplit(['.', '\\'])
        .next()
        .filter(|last| last.as_bytes().first().is_some_and(starts_name))
}

use extract_base_context::Walker as _;
