// codechi:test rit
//! `TopLevelSignatureNodes for Store`: kind, language, top-level, signature and name filters, in kind, file, line,
//! id order.

mod integration {
    use ::shared::{Language, Node, NodeKind};
    use crate::database::overlay::top_level_signature_nodes::TopLevelSignatureNodes;
    use crate::database::test_store::{node, writer};
    use crate::database::StoreBatch;

    /// A top-level node (`qualified_name == name`) of `kind` in `language`, its signature `signature`.
    fn top(id: &str, kind: NodeKind, language: Language, file: &str, line: u32, signature: Option<&str>) -> Node {
        Node {
            kind,
            language,
            qualified_name: id.into(),
            signature: signature.map(Into::into),
            ..node(id, id, file, line)
        }
    }

    #[test]
    fn zit_top_level_signature_nodes_filters_and_orders() {
        use Language::{Python, Typescript as Ts};
        use NodeKind::{Constant, Function, Variable};
        let (_dir, store) = writer("top-level-signature-nodes");
        let nested = Node { qualified_name: "a.ts::nested".into(), ..top("nested", Constant, Ts, "a.ts", 4, Some("= join")) };
        let nodes = [
            top("v1", Variable, Ts, "a.ts", 1, Some("= fns.join")),
            top("c1", Constant, Ts, "a.ts", 5, Some("= join()")),
            top("c3", Constant, Ts, "a.ts", 2, Some("= other")),
            top("c2", Constant, Ts, "B.ts", 3, Some("= join")),
            top("c0", Constant, Ts, "a.ts", 2, Some("= x.other")),
            top("f1", Function, Ts, "a.ts", 3, Some("(join)")),
            top("p1", Constant, Python, "p.py", 1, Some("= join")),
            top("n1", Constant, Ts, "a.ts", 9, None),
            top("u1", Constant, Ts, "a.ts", 7, Some("= JOIN")),
            nested,
        ];
        store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).expect("write");
        let both = [Variable, Constant];
        let cases: [(&str, &[NodeKind], &[Language], &[&str], &[&str]); 8] = [
            // "constant" < "variable" byte-wise; byte order puts `B.ts` before `a.ts`; c0 and c3 share a line.
            ("or of names, ordered", &both, &[Ts], &["join", "other"], &["c2", "c0", "c3", "c1", "v1"]),
            ("one name", &both, &[Ts], &["other"], &["c0", "c3"]),
            ("case-sensitive", &both, &[Ts], &["JOIN"], &["u1"]),
            ("kind filter", &[Variable], &[Ts], &["join"], &["v1"]),
            ("language filter", &both, &[Python], &["join"], &["p1"]),
            ("no kinds", &[], &[Ts], &["join"], &[]),
            ("no languages", &both, &[], &["join"], &[]),
            ("no names", &both, &[Ts], &[], &[]),
        ];
        for (case, kinds, languages, names, expected) in cases {
            let ids: Vec<String> = store
                .top_level_signature_nodes(kinds, languages, names)
                .expect("read")
                .into_iter()
                .map(|n| n.id)
                .collect();
            assert_eq!(ids, expected, "{case}");
        }
    }
}
