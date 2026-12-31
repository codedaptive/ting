// codechi:test rit
//! The language entry keeps kernel and markup results and routes deferrals to available walkers.

use super::extract_language_source::extract_language_source;
use super::{extract_file, extract_markup_file};
use ::extract_base::KernelError;
use ::shared::{ExtractionResult, Language, Node, NodeKind};

type NodeKey = (String, NodeKind, String, u32, u32);

fn keys(nodes: &[Node]) -> Vec<NodeKey> {
    nodes.iter().map(|n| (n.id.clone(), n.kind, n.name.clone(), n.start_line, n.end_line)).collect()
}

fn assert_same(actual: &ExtractionResult, expected: &ExtractionResult) {
    assert_eq!(keys(&actual.nodes), keys(&expected.nodes));
    assert_eq!(actual.unresolved_references, expected.unresolved_references);
    assert_eq!(actual.edges, expected.edges);
    assert_eq!(actual.errors, expected.errors);
}

#[test]
fn deferred_swift_runs_the_walker() {
    let file = "Sources/App/routes.swift";
    let broken = "app.get(\"todos\", use: index)\nfunc f( {\n";
    assert!(matches!(extract_file(file, broken, Language::Swift), Err(KernelError::Defer(_))));
    let result = extract_language_source(file, broken, Language::Swift);
    assert!(result.is_ok(), "deferred Swift must use the walker: {result:?}");
}

#[test]
fn deferred_go_without_a_walker_returns_the_original_error() {
    let file = "broken.go";
    let broken = "package broken\nfunc f( {\n";
    let expected = extract_file(file, broken, Language::Go);
    assert!(matches!(expected, Err(KernelError::Defer(_))), "{expected:?}");
    assert_eq!(extract_language_source(file, broken, Language::Go), expected);
}

#[test]
fn clean_swift_keeps_the_kernel_result() {
    let file = "Sources/App/Clean.swift";
    let source = "struct A { func f() -> Int { 1 } }\n";
    let expected = extract_file(file, source, Language::Swift).unwrap();
    let actual = extract_language_source(file, source, Language::Swift).unwrap();
    assert_same(&actual, &expected);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn xml_keeps_the_markup_result() {
    let file = "UserDAOMapper.xml";
    let source = include_str!("../tests/extract/fixtures/markup/UserDAOMapper.xml");
    let expected = extract_markup_file(file, source, Language::Xml).unwrap();
    let actual = extract_language_source(file, source, Language::Xml).unwrap();
    assert_same(&actual, &expected);
}
