// codechi:test rit
mod support;

use extract_base::tree_sitter::extract_tree_sitter;
use extract_cfml::{cfquery::CfqueryExtractor, cfscript::CfscriptExtractor};
use shared::{EdgeKind, NodeKind, ReferenceKind};
use support::reference;

#[test]
fn zit_cfscript_extractor_emits_import_for_function_form_include() {
    let result = extract_tree_sitter("page.cfs", "cfinclude(template=\"upper.cfm\");\n", &CfscriptExtractor::default());
    reference(&result, EdgeKind::Imports, "upper.cfm", 1, "page.cfs");
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name.eq_ignore_ascii_case("cfinclude")));
}

#[test]
fn zit_cfquery_extractor_emits_only_calls_from_hash_expressions() {
    let result = extract_tree_sitter("query.sql", "SELECT * FROM pages WHERE id = #getSiteId()#", &CfqueryExtractor::default());
    reference(&result, EdgeKind::Calls, "getSiteId", 1, "query.sql");
    assert!(result.nodes.iter().all(|n| n.kind == NodeKind::File));
    assert!(result.unresolved_references.iter().all(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)));
}
