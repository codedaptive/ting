// codechi:test zit
//! Private-cache and no-scan proof for every eligible shape in the public two-plan oracle matrix.

mod integration {
    use super::super::record_reads::record_reads;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::Store;
    use crate::StoreBatch;
    use rusqlite::{params_from_iter, types::Value, Connection};

    #[test]
    fn zit_substring_index_every_oracle_kind_shape_is_accelerated_under_both_native_plans() {
        use NodeKind::*;
        let (_dir, writer) = writer("substring-shape-evidence");
        let all = vec![
            Function, Class, Method, Constant, Interface, Component, Variable, Struct, Union, Trait,
            Protocol, Enum, TypeAlias,
        ];
        let mut nodes = Vec::new();
        for (i, kind) in all.iter().enumerate() {
            // The two equal-length names have opposite rowid and kind-index orders in every kind.
            for (suffix, file) in [("a", "z.ts"), ("b", "a.ts")] {
                let mut n = node(&format!("{i}:{suffix}"), "xItem", file, 1);
                n.kind = *kind;
                nodes.push(n);
            }
        }
        writer
            .write_batch(&StoreBatch {
                nodes: &nodes,
                ..Default::default()
            })
            .unwrap();
        let path = writer.path().to_path_buf();
        drop(writer);
        let raw = Connection::open(&path).unwrap();
        for kind_plan in [true, false] {
            raw.execute_batch("ANALYZE").unwrap();
            let stat4: bool = raw
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='sqlite_stat4')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            if stat4 {
                raw.execute_batch("DELETE FROM sqlite_stat4 WHERE tbl='nodes'")
                    .unwrap();
            }
            raw.execute_batch(if kind_plan {
                "DELETE FROM sqlite_stat1 WHERE tbl='nodes'"
            } else {
                "DELETE FROM sqlite_stat1 WHERE idx='idx_nodes_kind'"
            })
            .unwrap();
            raw.execute(
                "INSERT INTO sqlite_stat1(tbl,idx,stat) VALUES ('nodes','idx_nodes_kind',?1)",
                [if kind_plan {
                    "562636 1001 3 1 1"
                } else {
                    "26 26 1 1 1"
                }],
            )
            .unwrap();
            raw.execute_batch("ANALYZE sqlite_schema").unwrap();
            let reader = Store::open_reader(&path).unwrap();
            let reads = record_reads(&reader);
            for kinds in [
                vec![
                    Class, Interface, Struct, Union, Trait, Protocol, Enum, TypeAlias,
                ],
                vec![Function, Method, Component],
                vec![Function, Method, Component, Variable, Constant],
                vec![Method],
                vec![Constant, Function],
                all.clone(),
                vec![Function, Constant, Function],
            ] {
                let key: Vec<_> = kinds.iter().map(ToString::to_string).collect();
                // Full projection is essential: id-only covering plans are not an oracle for the native path.
                let sql = format!(
                    "EXPLAIN QUERY PLAN SELECT nodes.* FROM nodes WHERE name LIKE ? AND kind IN ({})",
                    vec!["?"; kinds.len()].join(",")
                );
                let mut values = vec![Value::Text("%Item%".into())];
                values.extend(key.iter().cloned().map(Value::Text));
                let plan: Vec<String> = raw
                    .prepare(&sql)
                    .unwrap()
                    .query_map(params_from_iter(values), |r| r.get(3))
                    .unwrap()
                    .map(Result::unwrap)
                    .collect();
                let expected = if plan
                    .iter()
                    .any(|p| p.contains("USING INDEX idx_nodes_kind"))
                {
                    true
                } else {
                    assert!(plan.iter().any(|p| p == "SCAN nodes"), "{plan:?}");
                    false
                };
                if kinds == [Function, Method, Component] {
                    assert_eq!(expected, kind_plan, "forced plan precondition");
                }
                let options = NameSubstringOptions {
                    kinds,
                    limit: -1,
                    ..Default::default()
                };
                assert!(!reader
                    .nodes_by_name_substring("Item", &options)
                    .unwrap()
                    .is_empty());
                {
                    let memo = reader.name_substring_memo.lock().unwrap();
                    let index = memo
                        .as_ref()
                        .unwrap()
                        .1
                        .as_ref()
                        .expect("reader must retain its index");
                    assert_eq!(
                        index.orders.lock().unwrap().get(&key),
                        Some(&Some(expected)),
                        "{key:?} {plan:?}"
                    );
                }
                let full_reads = reads
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|(t, c)| t == "nodes" && c.is_empty())
                    .count();
                assert!(reader
                    .nodes_by_name_substring("missingword", &options)
                    .unwrap()
                    .is_empty());
                assert_eq!(
                    reads
                        .lock()
                        .unwrap()
                        .iter()
                        .filter(|(t, c)| t == "nodes" && c.is_empty())
                        .count(),
                    full_reads,
                    "every eligible shape must search the haystack, not silently use SQL"
                );
            }
            assert_eq!(
                reader
                    .name_substring_memo
                    .lock()
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .1
                    .as_ref()
                    .unwrap()
                    .orders
                    .lock()
                    .unwrap()
                    .len(),
                7
            );
            assert_eq!(
                reads
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|(_, c)| c.iter().any(|c| c == "name"))
                    .count(),
                1
            );
        }
    }
}
