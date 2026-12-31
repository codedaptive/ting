// codechi:test zit
//! Importers join only their source, preserve duplicate file rows, and do not filter provenance.

mod integration {
    use persistence_kit::TypedValue;

    use ::shared::EdgeKind;
    use ::shared::Language;
    use ::shared::Provenance;
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::edge;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::ImportInto;
    use crate::Store;
    use crate::StoreBatch;

    #[test]
    fn zit_resurrect_imports_into_preserves_fork_rows_and_sql_metadata_types() {
        let (dir, store) = writer("imports-into");
        let mut rust = node("r", "r", "other.rs", 1);
        rust.language = Language::Rust;
        let nodes = [
            node("s", "s", "s.ts", 1),
            node("self", "self", "skip.ts", 1),
            rust,
        ];
        let mut edges: Vec<_> = (1..=9)
            .map(|line| edge("s", "missing-target", EdgeKind::Imports, Some(line)))
            .collect();
        edges[0].provenance = Some(Provenance::Heuristic);
        edges.extend([
            edge("r", "missing-target", EdgeKind::Imports, Some(10)),
            edge("self", "missing-target", EdgeKind::Imports, Some(11)),
            edge(
                "missing-source",
                "missing-target",
                EdgeKind::Imports,
                Some(12),
            ),
            edge("s", "missing-target", EdgeKind::Calls, Some(13)),
            edge("s", "another-target", EdgeKind::Imports, Some(14)),
        ]);
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        let metadata = [
            r#"{"refName":"pkg"}"#,
            r#"{"refName":"pkg"}"#,
            r#"{"refName":""}"#,
            r#"{"refName":4}"#,
            r#"{"refName":false}"#,
            r#"{"refName":null}"#,
            "not json",
            r#"{"refName": { "z":1, "a":2 }}"#,
            r#"{"refName": [ "a", 1e2 ]}"#,
        ];
        for (i, raw) in metadata.iter().enumerate() {
            let predicate = persistence_kit::StoragePredicate::Eq(
                persistence_kit::Column::new("edges", "line"),
                TypedValue::Int(i as i64 + 1),
            );
            store
                .rows()
                .update(
                    "edges",
                    std::collections::BTreeMap::from([(
                        "metadata".into(),
                        TypedValue::Text((*raw).into()),
                    )]),
                    &predicate,
                )
                .unwrap();
        }
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let revision = reader.revision().unwrap();
        let found = reader.imports_into("missing-target", "skip.ts").unwrap();
        let mut specifiers: Vec<_> = found
            .iter()
            .filter(|r| r.file_path == "s.ts")
            .map(|r| r.ref_name.clone())
            .collect();
        specifiers.sort();
        let mut expected = vec![
            Some("pkg".into()),
            Some("pkg".into()),
            Some("".into()),
            None,
            None,
            None,
            None,
            Some(r#"{"z":1,"a":2}"#.into()),
            Some(r#"["a",1e2]"#.into()),
        ];
        expected.sort();
        assert_eq!(specifiers, expected);
        assert!(found
            .iter()
            .filter(|r| r.file_path == "s.ts")
            .all(|r| r.language == Language::Typescript));
        assert_eq!(found.len(), 10);
        assert!(found.contains(&ImportInto {
            file_path: "other.rs".into(),
            language: Language::Rust,
            ref_name: None
        }));
        assert!(reader
            .imports_into("unknown", "skip.ts")
            .unwrap()
            .is_empty());
        assert_eq!(
            reader.imports_into("missing-target", "s.ts").unwrap().len(),
            2
        );
        assert_eq!(reader.revision().unwrap(), revision);
        // The edge into another target still exists; it must not be included in this target's importers.
        assert_eq!(
            store
                .rows()
                .count("edges", Some(&text_eq("edges", "target", "another-target")))
                .unwrap(),
            1
        );
    }
}
