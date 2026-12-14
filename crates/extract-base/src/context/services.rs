//! Operations offered to language hooks by the native walker.
use super::{NativeWalker, ImportHookOutcome, NodeExtra};
use crate::declarations::{dispatch_node, visit_in_cpp_brace_scope};
use crate::imports::{extract_hooked_import, extract_inline_imports, import_source};
use crate::markup::bare_ref;
use extract_base_context::Walker;
use extract_base_positions::WalkSource;
use shared_model::{EdgeKind, NodeKind};
use source_model::js::js_trim_units;
use tree_sitter::Node;

impl<'a> Walker<'a> for NativeWalker<'a> {
    /// Returns the index of the stored node so hooks can extend it without holding a mutable borrow across a walk.
    fn create_node(&mut self, kind: NodeKind, name: &str, syntax: Node, extra: NodeExtra) -> Option<usize> {
        self.create_node_with_target(kind, name, syntax, extra, true)
    }

    /// A reference from the current semantic scope, positioned on its syntax rather than its target.
    fn add_ref(&mut self, name: String, kind: EdgeKind, syntax: Node) {
        let Some(from) = self.state.node_stack.last() else {
            return;
        };
        let (line, column) = self.position(self.state.layer.start_position(syntax).row, self.state.layer.start_byte(syntax));
        self.state.result
            .unresolved_references
            .push(bare_ref(from, name, kind, line, column));
    }

    /// Convert a zero-based native row and absolute UTF-8 byte offset of the source to a one-based line and zero-based UTF-16 column.
    fn position(&self, row: usize, byte: usize) -> (u32, u32) {
        (
            u32::try_from(row + 1).unwrap_or(u32::MAX),
            ::kernel::textutil::col16(self.source, &self.line_starts, row, byte),
        )
    }
    /// Nothing is visited once the context's cancel token is set. An error-recovered C++ file with a successful
    /// brace scan is walked in brace scopes; others dispatch directly.
    fn visit_node(&mut self, node: Node) {
        if self.cancel.is_set() {
            return;
        }
        stack_guard!();
        visit_in_cpp_brace_scope(self, node, |scope| dispatch_node(scope, node));
    }

    /// Records the root in the innermost hook frame, so that hook's fallback capture scan skips what was executed
    /// here, then always walks it: an explicit second walk records its calls again. Outside a hook frame the walk
    /// still runs but no root is recorded for the fallback scan.
    fn walk_initializer(&mut self, node: Node, function_id: &str) {
        if let Some(frame) = self.hook_frames.last_mut() {
            frame.walked.insert(node.id());
        }
        self.visit_function_body(node, function_id);
    }

    /// Walks `body` under the caller-selected scope; `_function_id` documents the owner and pushes nothing. This is
    /// not the declaration dispatcher: it never calls the custom `visit_node` hook, and plain locals, aliases and
    /// fields mint no node.
    fn visit_function_body(&mut self, body: Node, _function_id: &str) {
        crate::body::visit_body_node(self, body, None);
    }

    /// Apply the import hook, then the language’s fallback for an unhandled statement.
    fn extract_import(&mut self, node: Node) {
        let statement_source = import_source(self, node);
        let units: Vec<u16> = statement_source[self.state.layer.byte_range(node)].encode_utf16().collect();
        let statement = String::from_utf16_lossy(js_trim_units(&units));
        // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
        let statement_source = WalkSource {
            text: statement_source,
            layer: self.state.layer,
        };
        let outcome = self.extractor.hooks().extract_import(node, &statement_source, self);
        let absent = match outcome {
            ImportHookOutcome::Handled(info) => {
                extract_hooked_import(self, node, info);
                return;
            }
            ImportHookOutcome::Declined => false,
            ImportHookOutcome::Absent => true,
        };
        if extract_inline_imports(self, node, &statement) || !absent {
            return;
        }
        self.create_node(
            NodeKind::Import,
            &statement,
            node,
            NodeExtra {
                signature: Some(statement.clone()),
                ..NodeExtra::default()
            },
        );
    }
}
