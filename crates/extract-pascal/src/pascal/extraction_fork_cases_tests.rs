// codechi:test rit
use super::{fork_case_tests_support::{compare, compare_path}, PascalExtractor};
use extract_base::tree_sitter::extract_tree_sitter;
use shared::Visibility;

// extraction.test.ts:5596-5603
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_remaining_unnamed_program_uses_filename() {
    let source = include_str!("../../fixtures/fork_cases/extraction/unnamed_program.pas");
    let graph = extract_tree_sitter("Console.dpr", source, &PascalExtractor);
    assert_eq!(graph.nodes.iter().find(|n| n.kind == shared::NodeKind::Module).unwrap().name, "Console");
    compare_path("Console.dpr", source, include_str!("../../fixtures/fork_cases/extraction/unnamed_program.pas.fork.rows"));
}

// extraction.test.ts:5694-5710
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_metadata_visibility() {
    let graph = extract_tree_sitter("Test.pas", include_str!("../../fixtures/fork_cases/extraction/visibility.pas"), &PascalExtractor);
    for (name, visibility) in [("Create", Visibility::Public), ("GetValue", Visibility::Public), ("FValue", Visibility::Private)] {
        assert_eq!(graph.nodes.iter().find(|n| n.name == name).unwrap().visibility, Some(visibility));
    }
}

// extraction.test.ts:5712-5718
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_metadata_static_method() {
    let graph = extract_tree_sitter("Test.pas", include_str!("../../fixtures/fork_cases/extraction/static_method.pas"), &PascalExtractor);
    assert_eq!(graph.nodes.iter().find(|n| n.name == "Create").unwrap().is_static, Some(true));
}

// extraction.test.ts:5738-5745
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_metadata_property_visibility() {
    let graph = extract_tree_sitter("Test.pas", include_str!("../../fixtures/fork_cases/extraction/property.pas"), &PascalExtractor);
    assert_eq!(graph.nodes.iter().find(|n| n.name == "Name").unwrap().visibility, Some(Visibility::Public));
}

// extraction.test.ts:5877-5939
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_full_uauth_fixture() {
    compare(include_str!("../../fixtures/fork_cases/extraction/uauth.pas"),
        include_str!("../../fixtures/fork_cases/extraction/uauth.pas.fork.rows"));
}

// extraction.test.ts:6008-6061
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_full_utypes_fixture() {
    compare(include_str!("../../fixtures/fork_cases/extraction/utypes.pas"),
        include_str!("../../fixtures/fork_cases/extraction/utypes.pas.fork.rows"));
}

// extraction.test.ts:6047-6053
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_metadata_full_fixture_static_method() {
    let graph = extract_tree_sitter("UTypes.pas", include_str!("../../fixtures/fork_cases/extraction/utypes.pas"), &PascalExtractor);
    assert_eq!(graph.nodes.iter().find(|n| n.name == "CreateAdmin").unwrap().is_static, Some(true));
}
