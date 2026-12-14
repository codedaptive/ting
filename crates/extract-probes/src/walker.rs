//! A small in-memory walker for testing hooks without linking the indexing walker.
use extract_base_context::{ExtractorContext, LanguageHooks, NodeExtra, WalkState, Walker};
use shared_model::{EdgeKind, Language, NodeKind, ReferenceKind, UnresolvedReference};
use std::ops::{Deref, DerefMut};
use tree_sitter::Node;

struct MemoryWalk<'a> {
    state: WalkState<'a>,
    language: Language,
}

/// Start a walk with the caller's source, scope stack and cancellation token.
pub fn memory_walk(state: WalkState<'_>, language: Language) -> Box<ExtractorContext<'_>> {
    Box::new(MemoryWalk { state, language })
}

impl<'a> Deref for MemoryWalk<'a> {
    type Target = WalkState<'a>;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for MemoryWalk<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

impl<'a> Walker<'a> for MemoryWalk<'a> {
    fn create_node(&mut self, kind: NodeKind, name: &str, syntax: Node, extra: NodeExtra) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        let index = self.result.nodes.len();
        let start = self.layer.start_position(syntax);
        let end = self.layer.end_position(syntax);
        let (start_line, start_column) = self.position(start.row, self.layer.start_byte(syntax));
        let (end_line, end_column) = self.position(end.row, self.layer.end_byte(syntax));
        let node = shared_model::Node {
            id: format!("{}#{index}", self.file_path),
            kind,
            name: name.into(),
            qualified_name: extra.qualified_name.unwrap_or_else(|| name.into()),
            file_path: self.file_path.into(),
            language: self.language,
            start_line, start_column, end_line, end_column,
            docstring: extra.docstring,
            signature: extra.signature,
            visibility: extra.visibility,
            is_exported: extra.is_exported,
            is_async: extra.is_async,
            is_static: extra.is_static,
            is_abstract: extra.is_abstract,
            decorators: extra.decorators,
            type_parameters: extra.type_parameters,
            return_type: extra.return_type,
            updated_at: 0,
        };
        self.result.nodes.push(node);
        Some(index)
    }

    fn add_ref(&mut self, name: String, kind: EdgeKind, syntax: Node) {
        let Some(owner) = self.node_stack.last().cloned() else { return };
        let (line, column) = self.position(self.layer.start_position(syntax).row, self.layer.start_byte(syntax));
        self.result.unresolved_references.push(UnresolvedReference {
            from_node_id: owner,
            reference_name: name,
            reference_kind: ReferenceKind::Edge(kind),
            line, column,
            ..Default::default()
        });
    }

    fn position(&self, row: usize, byte: usize) -> (u32, u32) {
        let prefix = &self.source[..byte];
        let line = prefix.rsplit('\n').next().unwrap_or_default();
        (row as u32 + 1, line.encode_utf16().count() as u32)
    }

    fn visit_node(&mut self, node: Node) {
        if self.cancel.is_set() {
            return;
        }
        if let Some(name) = node.child_by_field_name("name") {
            self.create_node(NodeKind::Function, self.walk_source().node_text(name), node, NodeExtra::default());
        }
    }

    fn walk_initializer(&mut self, node: Node, owner: &str) {
        self.visit_function_body(node, owner);
    }

    fn visit_function_body(&mut self, body: Node, _owner: &str) {
        if let Some(call) = body.child_by_field_name("function") {
            self.add_ref(self.walk_source().node_text(call).into(), EdgeKind::Calls, call);
        }
        for child in body.named_children(&mut body.walk()) {
            self.visit_function_body(child, _owner);
        }
    }

    fn extract_import(&mut self, node: Node) {
        if let Some(module) = node.child_by_field_name("source") {
            let name = self.walk_source().node_text(module).trim_matches(['\'', '"']);
            self.create_node(NodeKind::Import, name, node, NodeExtra::default());
        }
    }
}

/// Exercise a walk at file entry before any declaration has been dispatched.
pub struct OnFile(pub fn(&mut ExtractorContext, Node));

impl LanguageHooks for OnFile {
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        (self.0)(ctx, root);
    }
}
