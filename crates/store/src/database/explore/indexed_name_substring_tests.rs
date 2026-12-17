// codechi:test zit
//! Memo ownership: reader reuse/visibility, writers always native, and empty new/reconnected stores.

mod integration {
    use super::super::record_reads::record_reads;
    use ::shared::Language;
    use ::shared::NodeKind;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::NameSubstringOptions;
    use crate::Store;
    use crate::StoreBatch;
    use crate::StoreError;
    use persistence_kit::StoragePredicate;

    #[test]
    fn zit_substring_index_retries_commits_during_build_order_probe_and_rehydration() {
        use persistence_kit::{
            OrderClause, RowHandle, RowStore, StorageResult, StorageRow, TypedValue,
        };
        use std::collections::BTreeMap;
        use std::sync::{Arc, Mutex};

        struct CommitAfterRead {
            inner: Arc<dyn RowStore>,
            column: &'static str,
            action: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        }
        impl CommitAfterRead {
            fn fire(&self, table: &str, columns: &[&str]) {
                if table == "nodes"
                    && ((self.column == "*" && columns.is_empty()) || columns.contains(&self.column))
                {
                    if let Some(action) = self.action.lock().unwrap().take() {
                        action();
                    }
                }
            }
        }
        impl RowStore for CommitAfterRead {
            fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
                self.inner.insert(t, v)
            }
            fn upsert(
                &self,
                t: &str,
                v: BTreeMap<String, TypedValue>,
                c: &[String],
            ) -> StorageResult<RowHandle> {
                self.inner.upsert(t, v, c)
            }
            fn update(
                &self,
                t: &str,
                v: BTreeMap<String, TypedValue>,
                p: &StoragePredicate,
            ) -> StorageResult<usize> {
                self.inner.update(t, v, p)
            }
            fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
                self.inner.delete(t, p)
            }
            fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> {
                self.inner.count(t, p)
            }
            fn query(
                &self,
                t: &str,
                p: Option<&StoragePredicate>,
                o: &[OrderClause],
                l: Option<usize>,
                f: Option<usize>,
            ) -> StorageResult<Vec<StorageRow>> {
                let rows = self.inner.query(t, p, o, l, f)?;
                self.fire(t, &[]);
                Ok(rows)
            }
            fn query_projected(
                &self,
                t: &str,
                c: &[&str],
                p: Option<&StoragePredicate>,
                o: &[OrderClause],
                l: Option<usize>,
                f: Option<usize>,
            ) -> StorageResult<Vec<StorageRow>> {
                let rows = self.inner.query_projected(t, c, p, o, l, f)?;
                self.fire(t, c);
                Ok(rows)
            }
        }
        for column in ["name", "updated_at", "*"] {
            let (_dir, writer) = writer("substring-commit-during-read");
            writer
                .write_batch(&StoreBatch {
                    nodes: &[node("a", "Item", "a.ts", 1)],
                    ..Default::default()
                })
                .unwrap();
            let reader = Store::open_reader(writer.path()).unwrap();
            {
                let mut connection = reader.lock_connection();
                connection.rows = Arc::new(CommitAfterRead {
                    inner: connection.rows.clone(),
                    column,
                    action: Mutex::new(Some(Box::new(move || {
                        writer
                            .replace_file_rows(
                                &["a.ts"],
                                &StoreBatch {
                                    nodes: &[node("b", "Item", "a.ts", 1)],
                                    ..Default::default()
                                },
                            )
                            .unwrap();
                    }))),
                });
            }
            let hits = reader.nodes_by_name_substring("Item", &options()).unwrap();
            assert_eq!(
                hits.iter().map(|h| h.node.id.as_str()).collect::<Vec<_>>(),
                ["b"],
                "commit after {column}"
            );
            assert_eq!(
                reader.nodes_by_name_substring("Item", &options()).unwrap(),
                hits
            );
            assert_eq!(
                reader
                    .name_substring_memo
                    .lock()
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .0,
                reader.revision().unwrap()
            );
        }
    }

    fn options() -> NameSubstringOptions {
        NameSubstringOptions {
            kinds: vec![NodeKind::Function],
            limit: -1,
            ..Default::default()
        }
    }

    #[test]
    fn zit_substring_index_reader_sees_commits_and_rebuilds_once_but_not_for_metadata_or_rollback() {
        let (_dir, writer) = writer("substring-visibility");
        let reader = Store::open_reader(writer.path()).unwrap();
        let reads = record_reads(&reader);
        assert!(reader
            .nodes_by_name_substring("Item", &options())
            .unwrap()
            .is_empty());
        assert!(reader.name_substring_memo.lock().unwrap().is_some());
        writer
            .write_batch(&StoreBatch {
                nodes: &[node("a", "Item", "a.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        assert_eq!(
            reader.nodes_by_name_substring("Item", &options()).unwrap()[0]
                .node
                .id,
            "a"
        );
        writer.set_metadata("unrelated", "v", 1).unwrap();
        let rollback: Result<(), StoreError> = writer.write_transaction(|rows| {
            rows.delete("nodes", &StoragePredicate::IsTrue)
                .map_err(StoreError::Kit)?;
            Err(StoreError::ReadOnly)
        });
        assert!(rollback.is_err());
        assert_eq!(
            reader.nodes_by_name_substring("Item", &options()).unwrap()[0]
                .node
                .id,
            "a"
        );
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(_, c)| c.iter().any(|c| c == "name"))
                .count(),
            2
        );
    }

    #[test]
    fn zit_substring_index_writer_never_builds_or_keeps_an_index_and_reads_uncommitted_state() {
        let (_dir, writer) = writer("substring-writer");
        writer
            .write_batch(&StoreBatch {
                nodes: &[node("a", "Item", "a.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        let reads = record_reads(&writer);
        assert_eq!(
            writer
                .nodes_by_name_substring("Item", &options())
                .unwrap()
                .len(),
            1
        );
        let rollback: Result<(), StoreError> = writer.write_transaction(|rows| {
            rows.delete("nodes", &StoragePredicate::IsTrue)
                .map_err(StoreError::Kit)?;
            assert!(writer
                .nodes_by_name_substring("Item", &options())
                .unwrap()
                .is_empty());
            assert!(writer.name_substring_memo.lock().unwrap().is_none());
            Err(StoreError::ReadOnly)
        });
        assert!(rollback.is_err());
        assert_eq!(
            writer
                .nodes_by_name_substring("Item", &options())
                .unwrap()
                .len(),
            1
        );
        assert!(writer.name_substring_memo.lock().unwrap().is_none());
        assert!(reads
            .lock()
            .unwrap()
            .iter()
            .all(|(_, c)| !c.iter().any(|c| c == "name")));
    }

    #[test]
    fn zit_substring_index_new_and_reconnected_stores_start_empty() {
        let (_one, writer) = writer("substring-first");
        let reader = Store::open_reader(writer.path()).unwrap();
        assert!(reader.name_substring_memo.lock().unwrap().is_none());
        reader.nodes_by_name_substring("Item", &options()).unwrap();
        let other = Store::open_reader(writer.path()).unwrap();
        assert!(other.name_substring_memo.lock().unwrap().is_none());
        *writer.name_substring_memo.lock().unwrap() = Some((0, None));
        writer.reconnect().unwrap();
        assert!(writer.name_substring_memo.lock().unwrap().is_none());
    }

    #[test]
    fn zit_substring_index_ineligible_patterns_filters_and_nul_names_keep_sql() {
        let (_dir, writer) = writer("substring-fallback");
        writer
            .write_batch(&StoreBatch {
                nodes: &[node("a", "Item", "a.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        let reader = Store::open_reader(writer.path()).unwrap();
        let reads = record_reads(&reader);
        for (word, options) in [
            ("Item", NameSubstringOptions::default()),
            (
                "Item",
                NameSubstringOptions {
                    languages: vec![Language::Typescript],
                    ..options()
                },
            ),
            (
                "Item",
                NameSubstringOptions {
                    kinds: vec![NodeKind::File],
                    ..options()
                },
            ),
            ("%", options()),
            ("", options()),
            ("a\0", options()),
        ] {
            assert_eq!(
                reader.nodes_by_name_substring(word, &options).unwrap(),
                writer.nodes_by_name_substring(word, &options).unwrap()
            );
        }
        assert!(reader.name_substring_memo.lock().unwrap().is_none());
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, c)| t == "nodes" && c.is_empty())
                .count(),
            6
        );
        writer
            .write_batch(&StoreBatch {
                nodes: &[node("nul", "a\0Item", "nul.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        for _ in 0..2 {
            assert_eq!(
                reader.nodes_by_name_substring("Item", &options()).unwrap(),
                writer.nodes_by_name_substring("Item", &options()).unwrap()
            );
        }
        assert!(matches!(
            &*reader.name_substring_memo.lock().unwrap(),
            Some((_, None))
        ));
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(_, c)| c.iter().any(|c| c == "name"))
                .count(),
            1
        );
        let too_long = "_".repeat(50_001);
        assert!(reader
            .nodes_by_name_substring(&too_long, &options())
            .is_err());
        writer.delete_file_rows("nul.ts").unwrap();
        assert_eq!(
            reader
                .nodes_by_name_substring("Item", &options())
                .unwrap()
                .len(),
            1
        );
        assert!(matches!(
            &*reader.name_substring_memo.lock().unwrap(),
            Some((_, Some(_)))
        ));
    }

    /// Proves by ordering, not timing, that a reader paused after its build does not hold the memo lock against another
    /// reader; holding the memo lock across the build makes this hang. It shows nothing about SQL overlap.
    #[test]
    fn zit_substring_index_one_readers_build_does_not_block_another_reader() {
        use super::super::memo_build_hook::set_memo_build_hook;
        use std::sync::mpsc::channel;

        let (_dir, writer) = writer("substring-overlap");
        writer
            .write_batch(&StoreBatch {
                nodes: &[
                    node("a", "Item", "a.ts", 1),
                    node("b", "OtherItem", "b.ts", 1),
                    node("c", "Other", "c.ts", 1),
                ],
                ..Default::default()
            })
            .unwrap();
        let reader = Store::open_reader(writer.path()).unwrap();
        let expected = writer.nodes_by_name_substring("Item", &options()).unwrap();
        let (entered_tx, entered_rx) = channel();
        let (release_tx, release_rx) = channel();
        std::thread::scope(|scope| {
            let first = scope.spawn(|| {
                set_memo_build_hook(Some(Box::new(move || {
                    entered_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                })));
                let answer = reader.nodes_by_name_substring("Item", &options());
                set_memo_build_hook(None);
                answer
            });
            entered_rx.recv().unwrap();
            let second = reader.nodes_by_name_substring("Item", &options());
            release_tx.send(()).unwrap();
            assert_eq!(second.unwrap(), expected);
            assert_eq!(first.join().unwrap().unwrap(), expected);
        });
        assert!(matches!(
            &*reader.name_substring_memo.lock().unwrap(),
            Some((rev, Some(_))) if *rev == reader.revision().unwrap()
        ));
    }

    #[test]
    fn zit_substring_index_a_build_that_straddles_reconnect_is_not_memoised() {
        use super::super::memo_build_hook::set_memo_build_hook;
        use std::sync::Arc;

        let (_dir, writer) = writer("substring-reconnect-during-build");
        writer
            .write_batch(&StoreBatch {
                nodes: &[node("a", "Item", "a.ts", 1)],
                ..Default::default()
            })
            .unwrap();
        let expected = writer.nodes_by_name_substring("Item", &options()).unwrap();
        let reader = Arc::new(Store::open_reader(writer.path()).unwrap());
        let mut reconnect = Some(Arc::clone(&reader));
        set_memo_build_hook(Some(Box::new(move || {
            if let Some(reader) = reconnect.take() {
                reader.reconnect().unwrap();
            }
        })));
        let answer = reader.nodes_by_name_substring("Item", &options()).unwrap();
        set_memo_build_hook(None);
        assert_eq!(answer, expected);
        assert!(reader.name_substring_memo.lock().unwrap().is_none());
    }
}
