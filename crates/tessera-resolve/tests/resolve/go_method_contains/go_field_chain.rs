use super::Indexed;
use shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_go_field_chain", || {
        let cases = [
            (
                "project field and comment",
                "package pkg\ntype Store struct{}\nfunc (s *Store) Exec() {}\ntype Local struct{}\nfunc (l *Local) Exec() {}\ntype Target struct {\n    // conn is the local store\n    conn *Store\n}\nfunc (t *Target) Write() { t.conn.Exec() }\n",
                "Write",
                10,
                true,
            ),
            (
                "outside field type",
                "package pkg\nimport \"database/sql\"\ntype Target struct { conn *sql.DB }\nfunc (t *Target) Write() { t.conn.Exec(\"x\") }\ntype Local struct{}\nfunc (l *Local) Exec(q string) {}\n",
                "Write",
                4,
                false,
            ),
            (
                "undeclared base",
                "package pkg\ntype Local struct{}\nfunc (l *Local) Exec() {}\nfunc Write() { cfg.client.Exec() }\n",
                "Write",
                4,
                false,
            ),
            (
                "call receiver",
                "package pkg\nimport \"net/http\"\ntype Local struct{}\nfunc (l *Local) Exec() {}\nfunc Write(r *http.Request) { r.Context().Exec() }\n",
                "Write",
                5,
                false,
            ),
        ];
        let mut report = Vec::new();
        let mut failures = 0;
        for (row, source, caller, line, project_field) in cases {
            let index = Indexed::new(row, &[("go.mod", "module example.com/pkg\n"), ("pkg.go", source)]);
            let edges = index.outgoing("pkg.go", caller, EdgeKind::Calls);
            let actual: Vec<_> = edges
                .iter()
                .filter(|(edge, node)| edge.line == Some(line) && node.name == "Exec")
                .map(|(edge, node)| {
                    (
                        node.qualified_name.clone(),
                        edge.metadata.as_ref().and_then(|m| m.get("confidence")).cloned(),
                        edge.metadata.as_ref().and_then(|m| m.get("resolvedBy")).cloned(),
                    )
                })
                .collect();
            let expected = if project_field {
                vec![(
                    "Store::Exec".to_string(),
                    Some(serde_json::json!(0.85)),
                    Some(serde_json::json!("instance-method")),
                )]
            } else {
                vec![]
            };
            if actual == expected {
                report.push(format!("PASS {row}"));
            } else {
                failures += 1;
                report.push(format!("FAIL {row}: expected {expected:?}, got {actual:?}"));
            }
        }
        assert_eq!(failures, 0, "{}", report.join("\n"));
    }),
];
