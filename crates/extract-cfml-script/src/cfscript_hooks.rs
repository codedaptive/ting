//! CFScript's walker hooks: interface classification, imports and includes, and the calls it names its own way. A
//! component's `extends` and `implements` attributes are read by the walker's inheritance pass.

use super::{cfscript_call, cfscript_import, CfscriptExtractor};
use ::extract_base::tree_sitter::WalkSource;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl LanguageHooks for CfscriptExtractor {
    /// `component` is reused for both `component { … }` and `interface { … }`: only the first token, an unnamed
    /// `component` or `interface`, differs.
    fn classify_class(&self, node: Node) -> NodeKind {
        match node.child(0).map(|c| c.kind()) {
            Some("interface") => NodeKind::Interface,
            _ => NodeKind::Class,
        }
    }
    fn extract_import(
        &self,
        node: Node,
        statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        cfscript_import(node, statement_source).map_or(ImportHookOutcome::Declined, ImportHookOutcome::Handled)
    }
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        cfscript_call(node, ctx)
    }
}
