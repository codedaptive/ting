use ::graph_traversal::Subgraph;
use tool_explore_context::*;
#[test]
fn empty_context_still_has_structured_arrays() {
    let c = build_task_context("", Subgraph::default(), &Default::default(), &mut |_| panic!("empty")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&format_context_as_json(&c).unwrap()).unwrap();
    for key in ["nodes", "edges", "entryPoints", "codeBlocks", "relatedFiles"] {
        assert!(v[key].as_array().unwrap().is_empty());
    }
}

#[test]
fn nav_rework_populated_node_projection_matches_pinned_json_text() {
    use ::shared_model::Language;
    use ::shared_model::NodeKind;
    use ::shared_model::Visibility;
    use graph_reader::contracts::rows::node;
    let mut n = node("alpha", NodeKind::Function, "alpha", "alpha", "src/a.rs", Language::Rust, 1);
    n.end_line = 2;
    n.signature = Some("fn alpha()".into());
    n.docstring = Some("docs".into());
    n.visibility = Some(Visibility::Public);
    n.is_exported = Some(true);
    n.is_async = Some(false);
    n.is_static = Some(false);
    let mut sub = Subgraph::default();
    sub.insert(n);
    sub.roots = vec!["alpha".into()];
    let c = build_task_context(
        "alpha",
        sub,
        &BuildContextOptions { include_code: false, ..Default::default() },
        &mut |_| panic!("no read"),
    )
    .unwrap();
    let json = format_context_as_json(&c).unwrap();
    let node_text = r#"    {
      "id": "alpha",
      "kind": "function",
      "name": "alpha",
      "qualifiedName": "alpha",
      "filePath": "src/a.rs",
      "language": "rust",
      "startLine": 1,
      "endLine": 2,
      "signature": "fn alpha()",
      "docstring": "docs",
      "visibility": "public",
      "isExported": true,
      "isAsync": false,
      "isStatic": false
    }"#;
    assert_eq!(json.matches(node_text).count(), 2, "{json}");
}
