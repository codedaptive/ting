//! Read TypeScript declarations and handle calls in the ArkUI build language.
use super::{arkui_call::arkui_call, ArktsExtractor};
use extract_base_context::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use extract_base_positions::WalkSource;
use extract_base::typescript::{classify_ts_class_member, extract_tsjs_import, is_ambient_function_signature, resolve_field_body};
use shared_model::NodeKind;
use tree_sitter::Node;

impl LanguageHooks for ArktsExtractor {
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        arkui_call(node, ctx)
    }
    fn is_ambient_function(&self, node: Node, file_path: &str) -> bool {
        is_ambient_function_signature(node, file_path)
    }
    fn classify_method(&self, node: Node) -> Option<NodeKind> {
        Some(classify_ts_class_member(node))
    }
    fn resolve_body<'a>(&self, node: Node<'a>, field: &str) -> Option<Node<'a>> {
        resolve_field_body(node, field)
    }
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        extract_tsjs_import(node, source)
    }
}
