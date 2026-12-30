// codechi:test zit
//! Retry eligibility uses the three frozen lookup populations and an independent receiver range.

use std::collections::BTreeMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::database::test_store::reference;
use crate::database::test_store::writer;
use crate::test_dir::TestDir;
use crate::Store;
use crate::StoreBatch;
use crate::HideCauses;

pub(super) fn parked(label: &str, entries: &[(&str, &str)]) -> (TestDir, Store) {
    let (dir, store) = writer(label);
    let refs: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let mut r = reference("s", name, "s.ts");
            r.line = i as u32 + 1;
            r.candidates = Some(vec!["candidate".into()]);
            r
        })
        .collect();
    store
        .write_batch(&StoreBatch {
            references: &refs,
            ..StoreBatch::default()
        })
        .unwrap();
    let refs = store
        .pending_references_after(0, entries.len() + 1, None)
        .unwrap();
    store.park_references(&refs, &HideCauses::new()).unwrap();
    for (r, (_, tail)) in refs.iter().zip(entries) {
        // A resolver can park a binding's unchanged written name under the module it awaits.
        let values = BTreeMap::from([
            ("name_tail".into(), TypedValue::Text((*tail).into())),
            (
                "module_parked".into(),
                TypedValue::Int(i64::from(tail.starts_with("module:"))),
            ),
        ]);
        let predicate = StoragePredicate::Eq(
            Column::new("unresolved_refs", "id"),
            TypedValue::Int(r.row_id.unwrap()),
        );
        store
            .rows()
            .update("unresolved_refs", values, &predicate)
            .unwrap();
    }
    (dir, store)
}

mod integration {
    use std::collections::{BTreeMap, BTreeSet};

    use crate::database::query::ascending::ascending;
    use crate::database::test_store::reference;
    use crate::row::sql_row;
    use crate::row::SqlValue;
    use crate::Store;
    use crate::StoreBatch;
    use crate::StoreError;

    use super::parked;

    fn rows(store: &Store) -> Vec<BTreeMap<String, SqlValue>> {
        store
            .rows()
            .query(
                "unresolved_refs",
                None,
                &ascending("unresolved_refs", &["id"]),
                None,
                None,
            )
            .unwrap()
            .into_iter()
            .map(|r| sql_row(r).unwrap())
            .collect()
    }

    fn pending_lines(store: &Store) -> Vec<u32> {
        store
            .pending_references_after(0, 100, None)
            .unwrap()
            .into_iter()
            .map(|r| r.line)
            .collect()
    }

    #[test]
    fn zit_retryable_requeue_name_and_module_ceilings_skip_whole_keys_and_keep_equal() {
        let (_dir, store) = parked(
            "retry-ceilings",
            &[
                ("a.get", "get"),
                ("b.get", "get"),
                ("rare", "rare"),
                ("lazy-import:a/m", "module:m"),
                ("lazy-import:b/m", "module:m"),
            ],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get", "rare", "module:m"], 0, 0)
                .unwrap(),
            0
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get", "rare", "module:m"], 1, 2)
                .unwrap(),
            3
        );
        assert_eq!(pending_lines(&store), [3, 4, 5]);
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get"], 2, 0)
                .unwrap(),
            2
        );
    }

    #[test]
    fn zit_retryable_requeue_tail_and_module_member_share_one_preupdate_population() {
        let (_dir, store) = parked(
            "retry-shared",
            &[("a.get", "get"), ("b.get", "module:b"), ("get", "module:c")],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get"], 1, 100)
                .unwrap(),
            1,
            "whole-name pass has its own population; undotted names do not count as members"
        );
        assert_eq!(pending_lines(&store), [3]);
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get"], 1, 100)
                .unwrap(),
            0
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get", "get"], 2, 100)
                .unwrap(),
            2,
            "both populations are counted before either is updated"
        );
        assert_eq!(pending_lines(&store), [1, 2, 3]);
    }

    #[test]
    fn zit_retryable_requeue_module_tail_uses_its_own_count_not_the_shared_member_count() {
        let (_dir, store) = parked(
            "retry-module-own",
            &[("route", "module:m"), ("a.module:m", "module:other")],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["module:m"], 0, 1)
                .unwrap(),
            1
        );
        assert_eq!(pending_lines(&store), [1]);
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["module:m"], 1, 0)
                .unwrap(),
            1
        );
        assert_eq!(pending_lines(&store), [1, 2]);
    }

    #[test]
    fn zit_retryable_requeue_whole_name_ceiling_is_not_the_module_ceiling() {
        let (_dir, store) = parked(
            "retry-whole",
            &[("binding", "module:a"), ("binding", "module:b")],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["binding"], 1, 100)
                .unwrap(),
            0
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["binding"], 2, 0)
                .unwrap(),
            2
        );
    }

    #[test]
    fn zit_retryable_requeue_receiver_pass_is_independent_of_shared_tail_population() {
        let (_dir, store) = parked(
            "retry-receiver",
            &[
                ("a.binding", "binding"),
                ("b.binding", "binding"),
                ("binding.get", "module:pkg"),
                ("bindingX.get", "module:pkg"),
                ("binding/get", "module:pkg"),
                ("binding.get", "get"),
            ],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["binding"], 1, 0)
                .unwrap(),
            1
        );
        assert_eq!(pending_lines(&store), [3]);
    }

    #[test]
    fn zit_retryable_requeue_receiver_range_skips_over_ceiling_without_taking_a_subset() {
        let (_dir, store) = parked(
            "retry-receiver-range",
            &[
                ("store.", "module:p"),
                ("store..get", "module:p"),
                ("store/get", "module:p"),
                ("storeX.get", "module:p"),
            ],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["store"], 1, 100)
                .unwrap(),
            0
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["store"], 2, 0)
                .unwrap(),
            2
        );
        assert_eq!(pending_lines(&store), [1, 2]);
    }

    #[test]
    fn zit_retryable_requeue_receiver_names_are_exactly_the_supplied_ascii_pattern() {
        let (_dir, store) = parked(
            "retry-receiver-ascii",
            &[
                ("ok_1$.get", "module:p"),
                ("$ok.get", "module:p"),
                ("_ok.get", "module:p"),
                ("é.get", "module:p"),
                ("1ok.get", "module:p"),
                ("bad-name.get", "module:p"),
                ("module:p.get", "module:p"),
                ("file.ts.get", "module:p"),
                (".get", "module:p"),
            ],
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(
                    &["ok_1$", "$ok", "_ok", "é", "1ok", "bad-name", "module:p", "file.ts", ""],
                    1,
                    0
                )
                .unwrap(),
            3
        );
        assert_eq!(pending_lines(&store), [1, 2, 3]);
    }

    #[test]
    fn zit_retryable_requeue_deduplicates_passes_names_and_changes_only_failed_statuses() {
        let (dir, store) = parked(
            "retry-preserve",
            &[
                ("x.get", "get"),
                ("x.get", "module:x"),
                ("untouched", "untouched"),
            ],
        );
        store
            .write_batch(&StoreBatch {
                references: &[reference("s", "x.get", "pending.ts")],
                ..StoreBatch::default()
            })
            .unwrap();
        let before = rows(&store);
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let revision = reader.revision().unwrap();
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get", "module:x", "x.get", "x", "get"], 2, 1)
                .unwrap(),
            2
        );
        assert_eq!(reader.revision().unwrap(), revision + 1);
        let mut expected = before;
        for row in &mut expected[..2] {
            row.insert("status".into(), SqlValue::Text("pending".into()));
        }
        assert_eq!(rows(&store), expected);
        assert_eq!(pending_lines(&reader), [1, 2, 1]);
        assert_eq!(
            store
                .requeue_retryable_parked_references(&["get", "x"], 2, 1)
                .unwrap(),
            0
        );
    }

    #[test]
    fn zit_retryable_requeue_empty_keys_are_valid_but_no_names_is_an_empty_writer_transaction() {
        let (dir, store) = parked(
            "retry-empty",
            &[("", ""), ("a.", "module:p"), ("other", "other")],
        );
        let before = rows(&store);
        let revision = store.revision().unwrap();
        assert_eq!(
            store
                .requeue_retryable_parked_references(&[], 10, 10)
                .unwrap(),
            0
        );
        assert_eq!(store.revision().unwrap(), revision + 1);
        assert_eq!(rows(&store), before);
        assert_eq!(
            store
                .requeue_retryable_parked_references(&[""], 1, 100)
                .unwrap(),
            0
        );
        assert_eq!(
            store
                .requeue_retryable_parked_references(&[""], 2, 0)
                .unwrap(),
            2
        );
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        for names in [&[][..], &["other"][..]] {
            assert!(matches!(
                reader.requeue_retryable_parked_references(names, 10, 10),
                Err(StoreError::ReadOnly)
            ));
        }
    }

    #[test]
    fn zit_retryable_requeue_revision_failure_rolls_back_every_status() {
        let (_dir, store) = parked("retry-rollback", &[("get", "get"), ("a.get", "module:a")]);
        let before = rows(&store);
        store.set_metadata("revision", "invalid", 0).unwrap();
        assert!(store
            .requeue_retryable_parked_references(&["get", "a"], 2, 10)
            .is_err());
        assert_eq!(rows(&store), before);
    }

    #[test]
    fn zit_retryable_requeue_many_keys_cross_chunks_and_unbounded_ceilings_do_not_overflow() {
        let (_dir, store) = parked(
            "retry-chunks",
            &[("last.get", "module:last"), ("get", "get")],
        );
        let mut names: Vec<String> = (0..30_001).map(|i| format!("absent:{i}")).collect();
        names.extend(["get".into(), "last".into()]);
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!(
            store
                .requeue_retryable_parked_references(&names, usize::MAX, usize::MAX)
                .unwrap(),
            2
        );
        assert_eq!(pending_lines(&store), [1, 2]);
        assert_eq!(
            pending_lines(&store)
                .into_iter()
                .collect::<BTreeSet<_>>()
                .len(),
            2
        );
    }
}
