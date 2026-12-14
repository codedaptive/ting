//! The fork's cfscript `extractImport` (cfscript.ts).

use super::{cf_include_call_template, is_cf_include_call, literal_string, template_argument};
use extract_base_positions::WalkSource;
use extract_base::tree_sitter::strip_quotes;
use extract_base_context::ImportInfo;
use ::tree_sitter::Node;

/// The module an import-like statement names, with the statement's trimmed text as its signature:
/// - `include "path/x.cfm";` or `include template="path/x.cfm";` (#2651): the template;
/// - `cfinclude(template="x.cfm")` or `cfinclude("x.cfm")` (#2651): the template;
/// - `import com.foo.Bar;` (its dotted path) or `import "java:java.util.ArrayList";` (the string, quotes off).
///
/// `None` when no module is written out: an include path built at runtime (`include "#view#";`) is no import.
pub(crate) fn cfscript_import(node: Node, source: &WalkSource<'_>) -> Option<ImportInfo> {
    let module_name = match node.kind() {
        "include_statement" => {
            let mut cursor = node.walk();
            let named: Vec<Node> = node.named_children(&mut cursor).collect();
            match named.iter().find(|c| c.kind() == "string") {
                Some(path) => literal_string(Some(*path), source),
                None => named
                    .iter()
                    .find(|c| c.kind() == "assignment_expression")
                    .and_then(|attr| template_argument(*attr, source)),
            }
        }
        "call_expression" => is_cf_include_call(node, source).then(|| cf_include_call_template(node, source)).flatten(),
        _ => import_source(node, source),
    }?;
    Some(ImportInfo { module_name, signature: source.node_text(node).trim().to_string(), handled_refs: false })
}

/// An `import` statement's `source`: an `import_path`'s segments joined by `.`, or the written string without its
/// quotes; `None` when absent or empty.
fn import_source(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let path = node.child_by_field_name("source")?;
    let name = match path.kind() {
        "import_path" => {
            let mut cursor = path.walk();
            let segments: Vec<&str> = path.named_children(&mut cursor).map(|c| source.node_text(c)).collect();
            segments.join(".")
        }
        _ => strip_quotes(source.node_text(path)).to_string(),
    };
    (!name.is_empty()).then_some(name)
}
