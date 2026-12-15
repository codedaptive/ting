//! The names a not-found answer suggests: the search's hits for the symbol, read on a memory graph.

mod integration {
    use cli_nav_answers::suggested_names;
    use ::shared_model::Node;
    use project_fake::FakeProject;
    use serde_json::json;

    #[test]
    fn zit_suggested_names() {
        let node: Node = serde_json::from_value(json!({
            "id": "p", "kind": "function", "name": "parseToken", "qualifiedName": "parseToken",
            "filePath": "lex.ts", "language": "typescript", "startLine": 1, "endLine": 2,
            "startColumn": 0, "endColumn": 0, "updatedAt": 0,
        }))
        .unwrap();
        let p = FakeProject::seeded("nav-suggested-names", &graph_data::StoreBatch {
        nodes: &[node], edges: &[], files: &[], references: &[],
    }, 1, true).unwrap();
        let project = &p;
        let rows: [(&str, &str, &[&str]); 2] =
            [("a near name", "parseTok", &["parseToken"]), ("nothing near", "zzzq", &[])];
        for (case, symbol, expected) in rows {
            assert_eq!(suggested_names(project, symbol).unwrap(), expected, "{case}");
        }

    }
}
