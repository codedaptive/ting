// codechi:test rit
//! The names a not-found answer suggests: the search's hits for the symbol, read on a real store.

mod integration {
    use super::super::suggested_names;
    use ::shared::Node;
    use ::tool_support::project::test_project::TestProject;
    use serde_json::json;

    #[test]
    fn zit_suggested_names() {
        let node: Node = serde_json::from_value(json!({
            "id": "p", "kind": "function", "name": "parseToken", "qualifiedName": "parseToken",
            "filePath": "lex.ts", "language": "typescript", "startLine": 1, "endLine": 2,
            "startColumn": 0, "endColumn": 0, "updatedAt": 0,
        }))
        .unwrap();
        let p = TestProject::with_rows("nav-suggested-names", &[node], &[], &[], true);
        let project = p.open();
        let rows: [(&str, &str, &[&str]); 2] =
            [("a near name", "parseTok", &["parseToken"]), ("nothing near", "zzzq", &[])];
        for (case, symbol, expected) in rows {
            assert_eq!(suggested_names(&project, symbol).unwrap(), expected, "{case}");
        }
        project.close().unwrap();
    }
}
