//! Python's walker hooks, fork 4fdda779 languages/python.ts:29-52 (getBodyDocstring) and 76-86 (extractImport).

use super::python_body_docstring::python_body_docstring;
use super::python_import::python_import;
use super::PythonExtractor;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use extract_base_positions::WalkSource;

impl LanguageHooks for PythonExtractor {
    fn body_docstring(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        python_body_docstring(node, source)
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        python_import(node, statement_source)
    }
}
