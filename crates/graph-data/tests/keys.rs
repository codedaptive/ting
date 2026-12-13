use graph_data::{EdgeKey, NameSubstringOptions, ReferenceKey};
use shared_model::{Edge, EdgeKind, Language, Provenance, ReferenceKind, UnresolvedReference};

#[test]
fn keys_only_include_identity_columns() {
    let mut e = Edge {
        source: "a".into(),
        target: "b".into(),
        kind: EdgeKind::Calls,
        line: None,
        column: Some(0),
        provenance: None,
        metadata: None,
    };
    let key = EdgeKey::from(&e);
    e.provenance = Some(Provenance::Scip);
    e.metadata = Some(Default::default());
    assert_eq!(EdgeKey::from(&e), key);
    e.line = Some(0);
    assert_ne!(EdgeKey::from(&e), key);
    assert_eq!(
        key,
        EdgeKey { source: "a".into(), target: "b".into(), kind: EdgeKind::Calls, line: None, col: Some(0) }
    );
    let mut r = UnresolvedReference {
        from_node_id: "from".into(),
        reference_name: "name".into(),
        reference_kind: ReferenceKind::FunctionRef,
        line: u32::MAX,
        column: 0,
        ..Default::default()
    };
    let key = ReferenceKey::from(&r);
    assert_eq!(
        key,
        ReferenceKey {
            from_node_id: "from".into(),
            reference_name: "name".into(),
            reference_kind: ReferenceKind::FunctionRef,
            line: u32::MAX,
            col: 0,
        }
    );
    r.language = Some(Language::Rust);
    r.row_id = Some(1);
    r.file_path = Some("file".into());
    r.candidates = Some(vec!["other".into()]);
    assert_eq!(ReferenceKey::from(&r), key);
    r.column += 1;
    assert_ne!(ReferenceKey::from(&r), key);
}

#[test]
fn default_search_is_unfiltered() {
    let o = NameSubstringOptions::default();
    assert_eq!(o.limit, 30);
    assert!(o.kinds.is_empty() && o.languages.is_empty() && !o.exclude_prefix);
}
