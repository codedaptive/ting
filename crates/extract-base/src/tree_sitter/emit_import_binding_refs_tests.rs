// codechi:test rit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, ExtractorContext,
    ImportHookOutcome, ImportInfo, LanguageHooks,
};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct ClaimedModule;
impl LanguageHooks for ClaimedModule {
    fn extract_import(
        &self,
        _node: Node,
        _statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "./x".into(),
            signature: String::new(),
            handled_refs: true,
        })
    }
}

fn imports(source: &str) -> ExtractionResult {
    extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            imports: &["import_statement"],
            hooks: Box::new(ClaimedModule),
            ..Default::default()
        },
    )
}

#[test]
fn a_default_and_namespace_clause_binds_both_names_from_the_file_scope() {
    let result = imports("import Foo, * as NS from './x';");
    let found: Vec<_> = result
        .unresolved_references
        .iter()
        .map(|r| {
            (
                r.from_node_id.as_str(),
                r.reference_name.as_str(),
                r.reference_kind,
                r.column,
            )
        })
        .collect();
    let imports = ReferenceKind::Edge(EdgeKind::Imports);
    assert_eq!(
        found,
        [
            ("file:src/test.ts", "Foo", imports, 7),
            ("file:src/test.ts", "NS", imports, 17),
        ]
    );
}

#[test]
fn a_named_specifier_binds_its_alias_and_a_type_only_clause_still_binds() {
    let result = imports("import type { A as B, C } from './x';");
    let names: Vec<&str> = result
        .unresolved_references
        .iter()
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(names, ["B", "C"]);
}
