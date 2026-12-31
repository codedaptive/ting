// codechi:test zit

mod integration {
    use std::collections::BTreeSet;

    use rusqlite::types::Value;
    use shared::{EdgeKind, ReferenceKind, UnresolvedReference};

    use super::super::layered_row_id_writes_fixture_tests::{check_copy_causes, pair};
    use crate::database::test_store::{edge, reference};
    use crate::layer_file::{LayerFileReads, OverrideCause};
    use crate::{HideCauses, ReferenceKey, Store, StoreError};

    type Write = fn(&Store) -> (Vec<i64>, Vec<UnresolvedReference>, HideCauses<i64>);

    fn cause(name: &str) -> BTreeSet<OverrideCause> {
        BTreeSet::from([OverrideCause::Name(name.into())])
    }

    fn dup_causes(store: &Store) -> Vec<BTreeSet<OverrideCause>> {
        let dup = ReferenceKey::from(&reference("a", "dup", "a.ts"));
        let overrides = LayerFileReads::reference_overrides(store).unwrap();
        overrides.into_iter().filter(|entry| entry.hidden == dup).map(|entry| entry.causes).collect()
    }

    fn from(store: &Store, from: &str) -> Vec<UnresolvedReference> {
        store.references_from(from, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap()
    }

    fn snapshot(store: &Store, table: &str) -> Vec<Vec<Value>> {
        let raw = rusqlite::Connection::open(store.path()).unwrap();
        let mut query = raw.prepare(&format!("SELECT * FROM {table} ORDER BY rowid")).unwrap();
        let columns = query.column_count();
        query
            .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    }

    #[test]
    fn zit_persisting_a_copy_adds_its_causes() {
        check_copy_causes("resolve-copy", |store, row, causes| {
            store.persist_resolve_batch(&[], &[row.row_id.unwrap()], &[], causes).unwrap().deleted
        });
        check_copy_causes("fail-copy", |store, row, causes| {
            store.persist_resolve_batch(&[], &[], &[row], causes).unwrap().parked
        });
    }

    #[test]
    fn zit_handle_hides_each_base_group_with_the_causes_of_its_ids() {
        let cases: [(&str, Write, Option<(usize, usize)>, Vec<BTreeSet<OverrideCause>>); 3] = [
            (
                "a resolved id and a failed id of one group union their causes",
                |store| {
                    let rows = from(store, "a");
                    let (resolved, failed) = (rows[0].row_id.unwrap(), rows[1].clone());
                    let causes = HideCauses::from([(resolved, cause("x")), (failed.row_id.unwrap(), cause("y"))]);
                    (vec![resolved], vec![failed], causes)
                },
                Some((1, 1)),
                vec![BTreeSet::from([OverrideCause::Name("x".into()), OverrideCause::Name("y".into())])],
            ),
            ("an own row needs no entry", |store| (vec![from(store, "n")[0].row_id.unwrap()], vec![], HideCauses::new()), Some((1, 0)), vec![]),
            ("a base row with no entry is refused", |store| (vec![from(store, "a")[0].row_id.unwrap()], vec![], HideCauses::new()), None, vec![]),
        ];
        for (case, write, expected, dup) in cases {
            let pair = pair("layered-persist-causes");
            let (resolved, failed, causes) = write(&pair.handle);
            let tables = ["edges", "unresolved_refs", "reference_overrides"];
            let before: Vec<_> = tables.iter().map(|table| snapshot(&pair.handle, table)).collect();
            let result = pair.handle.persist_resolve_batch(&[edge("a", "n", EdgeKind::Calls, Some(5))], &resolved, &failed, &causes);
            match expected {
                Some(counts) => {
                    let report = result.unwrap();
                    assert_eq!((report.written.edges, report.deleted, report.parked), (1, counts.0, counts.1), "{case}");
                }
                None => {
                    assert!(matches!(result, Err(StoreError::HideWithoutCause { .. })), "{case}");
                    let after: Vec<_> = tables.iter().map(|table| snapshot(&pair.handle, table)).collect();
                    assert_eq!(after, before, "{case}: nothing written");
                }
            }
            assert_eq!(dup_causes(&pair.handle), dup, "{case}");
        }
    }
}
