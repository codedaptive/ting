use crate::context::NativeWalker;
use ::shared_model::{Language, NodeKind, UnresolvedReference};
use ::tree_sitter::Node;
use crate::references::{value_refs_enabled, CaptureMode};
use std::collections::{HashMap, HashSet};

/// File-local dependency candidates, same-file value targets and C++ local function-pointer bindings.
#[derive(Default)]
pub struct DependencyState {
    pub(crate) candidates: Vec<FnRefCandidate>,
    pub(crate) captured: HashSet<(usize, String)>,
    pub(crate) targets: HashMap<String, (String, usize)>,
    pub(crate) scopes: Vec<ValueRefScope>,
    /// Enclosing symbol id, then local name, then the `&fn` targets bound to it in first-bound order
    /// (f2b04c92 tree-sitter.ts:876 `cppLocalFnPtrs`).
    pub cpp_fn_ptrs: HashMap<String, HashMap<String, Vec<String>>>,
}

/// Captured values retain source positions and gate policy until the whole file is known.
pub(crate) struct FnRefCandidate {
    pub reference: UnresolvedReference,
    pub mode: CaptureMode,
    pub explicit: bool,
    pub skip_gate: bool,
    pub container: std::ops::Range<usize>,
}

/// Reader syntax is retained by extent and kind, so the context does not borrow the parser's tree; the kind can
/// distinguish the reader from a differently typed child spanning the same bytes.
pub(crate) struct ValueRefScope {
    pub id: String,
    pub name: String,
    pub range: std::ops::Range<usize>,
    pub kind: &'static str,
}

impl NativeWalker<'_> {
    /// Distinctive file/type-scope values are targets.
    /// Variables, constants, functions, methods and components retain reader extents.
    pub(crate) fn capture_value_scope(&mut self, kind: NodeKind, name: &str, id: &str, syntax: Node) {
        if !value_refs_enabled(self.extractor.language(), self.value_refs) {
            return;
        }
        let variable = matches!(kind, NodeKind::Constant | NodeKind::Variable);
        let target_kind = variable && (self.extractor.language() != Language::Pascal || kind == NodeKind::Constant);
        if target_kind
            && name.encode_utf16().count() >= 3
            && name.bytes().any(|b| b.is_ascii_uppercase() || b == b'_')
            && self.node_stack.last().is_some_and(|parent| {
                ["file:", "class:", "module:", "struct:", "enum:"]
                    .iter()
                    .any(|prefix| parent.starts_with(prefix))
            })
        {
            let target = self.dependencies.targets.entry(name.into()).or_insert_with(|| (id.into(), 0));
            target.0 = id.into();
            target.1 += 1;
        }
        if variable || matches!(kind, NodeKind::Function | NodeKind::Method | NodeKind::Component) {
            // Capture the exact node passed to createNode (4fdda779 tree-sitter.ts:1348-1349).
            // Generic Rust variables pass an identifier, not its initializer's enclosing declaration (4412).
            self.dependencies.scopes.push(ValueRefScope {
                id: id.into(),
                name: name.into(),
                range: self.layer.byte_range(syntax),
                kind: syntax.kind(),
            });
        }
    }
}
