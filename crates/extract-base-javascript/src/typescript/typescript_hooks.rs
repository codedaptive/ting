//! TypeScript's walker hooks, fork 4fdda779 languages/typescript.ts:189, 199, 213-241, 297-306. Its preParse
//! and reExportAsWritten (typescript.ts:186-187) are not ported here: both stay at the trait defaults.

use super::classify_ts_class_member::classify_ts_class_member;
use super::extract_tsjs_import::extract_tsjs_import;
use super::is_ambient_function_signature::is_ambient_function_signature;
use super::resolve_field_body::resolve_field_body;
use super::TypeScriptExtractor;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use extract_base_positions::WalkSource;

impl LanguageHooks for TypeScriptExtractor {
    fn is_ambient_function(&self, node: Node, file_path: &str) -> bool {
        is_ambient_function_signature(node, file_path)
    }
    fn classify_method(&self, node: Node) -> Option<NodeKind> {
        Some(classify_ts_class_member(node))
    }
    fn resolve_body<'a>(&self, node: Node<'a>, field: &str) -> Option<Node<'a>> {
        resolve_field_body(node, field)
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        extract_tsjs_import(node, statement_source)
    }
}
