//! The grammar, language hooks and services shared by extractors.

mod extract_cancel;
mod extract_cancel_is_set;
mod extract_cancel_new;
mod extract_cancel_set;
mod language_extractor;
mod language_hooks;
mod metadata_hooks;
mod options;
mod state;

pub use extract_cancel::ExtractCancel;
pub use language_extractor::LanguageExtractor;
pub use language_hooks::LanguageHooks;
pub use metadata_hooks::MetadataHooks;
pub use options::{ImportHookOutcome, ImportInfo, WalkerOptions};
pub use state::{NodeExtra, WalkState};

use extract_base_positions::WalkSource;
use shared_model::{EdgeKind, NodeKind};
use std::ops::DerefMut;
use tree_sitter::Node;

/// A hook sees the current file and the operations the walker supplies for that file.
pub type ExtractorContext<'a> = dyn Walker<'a> + 'a;

/// Operations a language hook may request while visiting a declaration.
pub trait Walker<'a>: DerefMut<Target = WalkState<'a>> {
    /// Store a named declaration and return its row. An empty name creates no row.
    fn create_node(&mut self, kind: NodeKind, name: &str, syntax: Node, extra: NodeExtra) -> Option<usize>;
    /// Add a reference at the given syntax under the current owner.
    fn add_ref(&mut self, name: String, kind: EdgeKind, syntax: Node);
    /// Convert a row and byte offset into a line and UTF-16 column.
    fn position(&self, row: usize, byte: usize) -> (u32, u32);
    /// Dispatch a declaration using the current grammar.
    fn visit_node(&mut self, node: Node);
    /// Dispatch a child selected by a language hook.
    fn visit_from_hook(&mut self, node: Node) {
        self.visit_node(node)
    }
    /// Walk an initializer and exclude it from the enclosing capture scan.
    fn walk_initializer(&mut self, node: Node, function_id: &str);
    /// Walk executable syntax in the current scope.
    fn visit_function_body(&mut self, body: Node, function_id: &str);
    /// Read an import with the current grammar.
    fn extract_import(&mut self, node: Node);
    /// Use this declaration as owner until its scope closes.
    fn push_scope(&mut self, node_id: String) {
        self.node_stack.push(node_id);
    }
    /// Restore the previous owner.
    fn pop_scope(&mut self) {
        self.node_stack.pop();
    }
    /// Pair the parsed text with the mapping from tree positions.
    fn walk_source(&self) -> WalkSource<'a> {
        WalkSource { text: self.source, layer: self.layer }
    }
}

/// Run the same contract against native and test language configurations.
#[cfg(feature = "contracts")]
pub mod contracts;
