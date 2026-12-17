// codechi:test zit
//! Through-name selection has a nonempty first-dot prefix, both endpoint joins, and SQL TEXT matching.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::Language;
    use ::shared::Provenance;
    use crate::database::test_store::edge;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::Store;
    use crate::StoreBatch;

    #[test]
    fn zit_resurrect_imports_through_uses_first_dot_exact_names_and_both_endpoint_joins() {
        let (dir, store) = writer("edges-through");
        let mut source = node("s", "s", "s.ts", 1);
        source.language = Language::Javascript;
        let nodes = [
            source,
            node("t", "t", "t.ts", 1),
            node("other", "other", "other.ts", 1),
        ];
        let names = [
            "x", "x.y", "x.y.z", ".x", "x.", "xx.y", "a.x", "X.y", "", "é.z",
        ];
        let mut edges: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let mut e = edge("s", "t", EdgeKind::Calls, Some(i as u32 + 1));
                e.metadata = Some(serde_json::Map::from_iter([(
                    "refName".into(),
                    (*name).into(),
                )]));
                e
            })
            .collect();
        for (source, target, kind, provenance) in [
            ("s", "t", EdgeKind::Contains, None),
            ("s", "t", EdgeKind::Calls, Some(Provenance::Heuristic)),
            ("s", "missing-target", EdgeKind::Calls, None),
            ("missing-source", "t", EdgeKind::Calls, None),
            ("other", "t", EdgeKind::Imports, None),
        ] {
            let mut e = edge(source, target, kind, Some(edges.len() as u32 + 1));
            e.provenance = provenance;
            e.metadata = Some(serde_json::Map::from_iter([("refName".into(), "x".into())]));
            edges.push(e);
        }
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let revision = reader.revision().unwrap();
        let mut found = reader
            .resolution_edges_through("s.ts", &["x", "x", "absent"])
            .unwrap();
        found.sort_by_key(|(e, _)| e.edge.line);
        assert_eq!(
            found
                .iter()
                .map(|(e, _)| e.edge.line.unwrap())
                .collect::<Vec<_>>(),
            [1, 2, 3, 5]
        );
        for (resolved, target) in &found {
            assert!(resolved.edge_id > 0);
            assert_eq!(
                resolved.edge,
                edges[resolved.edge.line.unwrap() as usize - 1]
            );
            assert_eq!(resolved.source_file_path, "s.ts");
            assert_eq!(resolved.source_language, Language::Javascript);
            assert_eq!(target, "t.ts");
        }
        assert!(reader
            .resolution_edges_through("s.ts", &["x.y"])
            .unwrap()
            .iter()
            .all(|(e, _)| e.edge.line == Some(2)));
        assert_eq!(
            reader
                .resolution_edges_through("s.ts", &[".x"])
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            reader
                .resolution_edges_through("s.ts", &[""])
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            reader
                .resolution_edges_through("s.ts", &["é"])
                .unwrap()
                .len(),
            1
        );
        assert!(reader
            .resolution_edges_through("s.ts", &[])
            .unwrap()
            .is_empty());
        assert!(reader
            .resolution_edges_through("missing.ts", &["x"])
            .unwrap()
            .is_empty());
        assert_eq!(reader.revision().unwrap(), revision);
    }

    #[test]
    fn zit_resurrect_imports_through_metadata_matches_the_fork_sqlite_oracle() {
        let (dir, store) = writer("edges-through-json");
        let nodes = [node("s", "s", "s.ts", 1), node("t", "t", "t.ts", 1)];
        let metadata = [
            r#"{"refName":"x"}"#,
            r#"{"refName":12}"#,
            r#"{"refName":true}"#,
            r#"{"refName":null}"#,
            "{",
            "{}",
            "[]",
            r#"{"refName": { "b": 1e2, "a": "x.y" }}"#,
            r#"{"refName": [ "x", 1.00 ]}"#,
            r#"{"refName":"x", "refName":"no"}"#,
        ];
        let edges: Vec<_> = (1..=metadata.len())
            .map(|line| edge("s", "t", EdgeKind::References, Some(line as u32)))
            .collect();
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let raw = rusqlite::Connection::open(dir.join(".ccting/ccting.db")).unwrap();
        for (i, metadata) in metadata.iter().enumerate() {
            raw.execute(
                "UPDATE edges SET metadata=?1 WHERE line=?2",
                rusqlite::params![metadata, i as i64 + 1],
            )
            .unwrap();
        }
        let names = ["x", "12", "1", r#"{"b":1e2,"a":"x.y"}"#, r#"["x",1.00]"#];
        let names_json = serde_json::to_string(&names).unwrap();
        let mut oracle = raw.prepare("SELECT line FROM (SELECT e.*, CASE WHEN json_valid(e.metadata) THEN json_extract(e.metadata, '$.refName') END AS ref_name FROM nodes src JOIN edges e ON e.source=src.id JOIN nodes tgt ON tgt.id=e.target WHERE src.file_path=?1 AND e.kind!='contains' AND (e.provenance IS NULL OR e.provenance!='heuristic')) WHERE ref_name IN (SELECT value FROM json_each(?2)) OR (instr(ref_name, '.') > 1 AND substr(ref_name,1,instr(ref_name,'.')-1) IN (SELECT value FROM json_each(?2))) ORDER BY line").unwrap();
        let expected: Vec<u32> = oracle
            .query_map(rusqlite::params!["s.ts", names_json], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(expected, [1, 8, 9, 10]);
        let mut found: Vec<_> = store
            .resolution_edges_through("s.ts", &names)
            .unwrap()
            .iter()
            .map(|(e, _)| e.edge.line.unwrap())
            .collect();
        found.sort_unstable();
        assert_eq!(found, expected);
    }
}
