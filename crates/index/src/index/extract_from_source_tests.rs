// codechi:test rit
use std::sync::Arc;

use super::extract_from_source::extract_from_source;
use super::index_test_support::Fake;
use ::extract_base::{ExtractCancel, KernelError};
use ::resolve::frameworks::FrameworkResolver;
use ::shared::Language;

#[test]
fn cancelled_source_returns_cancelled_without_running_frameworks() {
    let fake = Fake::new("framework", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(
        extract_from_source("App.swift", "func app() {}\n", Language::Swift, &frameworks, &cancel),
        Err(KernelError::Cancelled)
    );
    assert!(fake.seen.lock().unwrap().is_empty());
}

#[test]
fn rit_language_output_precedes_framework_output() {
    let fake = Fake::new("framework", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let file = "App.swift";
    let source = "func app() { work() }\n";
    let language = ::extract::extract_language_source(file, source, Language::Swift).unwrap();
    let result = extract_from_source(file, source, Language::Swift, &frameworks, &ExtractCancel::new()).unwrap();
    assert_eq!(result.nodes[..language.nodes.len()].iter().map(|n| &n.id).collect::<Vec<_>>(), language.nodes.iter().map(|n| &n.id).collect::<Vec<_>>());
    assert_eq!(result.nodes.last().unwrap().name, "framework");
    assert_eq!(&result.unresolved_references[..language.unresolved_references.len()], language.unresolved_references);
    assert_eq!(result.unresolved_references.last().unwrap().reference_name, "framework");
    assert_eq!(result.edges, language.edges);
    assert_eq!(result.errors, language.errors);
    assert_eq!(*fake.seen.lock().unwrap(), [(file.into(), source.into())]);
}

#[test]
fn rit_language_error_is_returned_unchanged_without_running_frameworks() {
    let fake = Fake::new("framework", false);
    let frameworks: Vec<Arc<dyn FrameworkResolver>> = vec![fake.clone()];
    let expected = ::extract::extract_language_source("broken.go", "func broken( {\n", Language::Go);
    assert!(expected.is_err());
    assert_eq!(extract_from_source("broken.go", "func broken( {\n", Language::Go, &frameworks, &ExtractCancel::new()), expected);
    assert!(fake.seen.lock().unwrap().is_empty());
}

#[test]
fn rit_empty_framework_list_keeps_language_results() {
    let source = "func app() {}\n";
    let expected = ::extract::extract_language_source("App.swift", source, Language::Swift).unwrap();
    let actual = extract_from_source("App.swift", source, Language::Swift, &[], &ExtractCancel::new()).unwrap();
    assert_eq!(actual.nodes.iter().map(|n| &n.id).collect::<Vec<_>>(), expected.nodes.iter().map(|n| &n.id).collect::<Vec<_>>());
    assert_eq!(actual.edges, expected.edges);
    assert_eq!(actual.unresolved_references, expected.unresolved_references);
    assert_eq!(actual.errors, expected.errors);
}
