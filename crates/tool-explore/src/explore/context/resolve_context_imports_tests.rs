// codechi:test rit
use super::*;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use ::search::search::rank::SearchResult;
#[test]
fn rit_import_nodes_are_replaced_with_their_actual_definitions() {
    let import = node("Alias", NodeKind::Import, "src/a.rs", Language::Rust);
    let def = node("Actual", NodeKind::Function, "src/b.rs", Language::Rust);
    let edge = Edge {
        source: import.id.clone(),
        target: def.id.clone(),
        kind: EdgeKind::Imports,
        line: None,
        column: None,
        metadata: None,
        provenance: None,
    };
    let d = TestProject::with_rows("ctx-imports", &[import.clone(), def], &[edge], &[], false);
    let hits = resolve_context_imports(
        &d.open(),
        vec![SearchResult {
            node: import,
            score: 7.0,
        }],
    );
    assert_eq!(hits[0].node.name, "Actual");
    assert_eq!(hits[0].score, 7.0);
}
