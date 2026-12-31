// codechi:test rit
//! `framework_reference`: a framework's `UnresolvedRef` as the shared model's `UnresolvedReference`, field by field
//! (the fork pushes the framework's references into `unresolvedReferences` as they are, tree-sitter.ts:10274).

use super::framework_reference::framework_reference;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, ReferenceKind, UnresolvedReference};

fn framework_ref(candidates: Option<Vec<String>>, row_id: Option<i64>, name_tail: Option<String>) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: "route:Sources/App/routes.swift:5:GET:/todos".to_string(),
        reference_name: "TodoController@index".to_string(),
        reference_kind: ReferenceKind::Edge(EdgeKind::References),
        line: 5,
        column: 7,
        file_path: "Sources/App/routes.swift".to_string(),
        language: Language::Swift,
        candidates,
        row_id,
        name_tail,
    }
}

fn reference(candidates: Option<Vec<String>>, row_id: Option<i64>) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "route:Sources/App/routes.swift:5:GET:/todos".to_string(),
        reference_name: "TodoController@index".to_string(),
        reference_kind: ReferenceKind::Edge(EdgeKind::References),
        line: 5,
        column: 7,
        file_path: Some("Sources/App/routes.swift".to_string()),
        language: Some(Language::Swift),
        candidates,
        row_id,
        ..Default::default()
    }
}

#[test]
fn copies_every_field_with_candidates_and_row_id_present() {
    let candidates = Some(vec!["App::TodoController::index".to_string(), "App::Other::index".to_string()]);
    assert_eq!(
        framework_reference(framework_ref(candidates.clone(), Some(42), None)),
        reference(candidates, Some(42))
    );
}

#[test]
fn keeps_absent_candidates_and_row_id_absent() {
    assert_eq!(framework_reference(framework_ref(None, None, None)), reference(None, None));
}

#[test]
fn keeps_an_empty_candidate_list_as_an_empty_list() {
    assert_eq!(framework_reference(framework_ref(Some(Vec::new()), None, None)), reference(Some(Vec::new()), None));
}

#[test]
fn drops_the_name_tail() {
    assert_eq!(
        framework_reference(framework_ref(None, Some(7), Some("index".to_string()))),
        reference(None, Some(7))
    );
}

#[test]
fn copies_a_function_ref_kind() {
    let mut r = framework_ref(None, None, None);
    r.reference_kind = ReferenceKind::FunctionRef;
    let mut expected = reference(None, None);
    expected.reference_kind = ReferenceKind::FunctionRef;
    assert_eq!(framework_reference(r), expected);
}
