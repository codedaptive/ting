// codechi:test zit
//! The five fork cache behaviours: reader revision memo, writers always fresh, empty on new/reconnect.

mod integration {
    use super::super::add_file::add_file;
    use super::super::record_reads::record_reads;
    use crate::database::test_store::writer;
    use crate::DominantFileResult;
    use crate::Store;
    use crate::StoreError;
    use persistence_kit::StoragePredicate;

    #[test]
    fn zit_dominant_reader_reuses_the_answer_until_the_graph_revision_moves() {
        let (_dir, writer) = writer("dominant-memo");
        add_file(&writer, "core/engine.ts", 40, false);
        add_file(&writer, "ext/plugin.ts", 5, false);
        let reader = Store::open_reader(writer.path()).unwrap();
        let reads = record_reads(&reader);
        for _ in 0..4 {
            assert_eq!(
                reader.dominant_file().unwrap().unwrap().file_path,
                "core/engine.ts"
            );
        }
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, _)| t == "edges")
                .count(),
            1
        );
        assert!(reader.dominant_file_memo.lock().unwrap().is_some());
        writer.set_metadata("unrelated", "v", 1).unwrap();
        reader.dominant_file().unwrap();
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, _)| t == "edges")
                .count(),
            1
        );
    }

    #[test]
    fn zit_dominant_a_commit_recomputes_the_reader_and_matches_the_fresh_writer() {
        let (_dir, writer) = writer("dominant-commit");
        add_file(&writer, "core/engine.ts", 40, false);
        let reader = Store::open_reader(writer.path()).unwrap();
        reader.dominant_file().unwrap();
        let reads = record_reads(&reader);
        add_file(&writer, "ext/plugin.ts", 120, false);
        assert_eq!(
            reader.dominant_file().unwrap(),
            writer.dominant_file().unwrap()
        );
        assert_eq!(
            reader.dominant_file().unwrap().unwrap().file_path,
            "ext/plugin.ts"
        );
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, _)| t == "edges")
                .count(),
            1
        );
    }

    #[test]
    fn zit_dominant_reader_sees_another_connection_commit_and_a_cached_none_expires() {
        let (_dir, writer) = writer("dominant-none");
        let reader = Store::open_reader(writer.path()).unwrap();
        assert_eq!(reader.dominant_file().unwrap(), None);
        assert!(reader.dominant_file_memo.lock().unwrap().is_some());
        add_file(&writer, "core.ts", 25, false);
        assert_eq!(
            reader.dominant_file().unwrap(),
            Some(DominantFileResult {
                file_path: "core.ts".into(),
                edge_count: 25,
                next_edge_count: 0
            })
        );
    }

    #[test]
    fn zit_dominant_writer_keeps_no_memo_and_answers_its_own_rolled_back_transaction() {
        let (_dir, writer) = writer("dominant-rollback");
        add_file(&writer, "core.ts", 40, false);
        let before = writer.dominant_file().unwrap();
        let reads = record_reads(&writer);
        for _ in 0..2 {
            assert_eq!(writer.dominant_file().unwrap(), before);
        }
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, _)| t == "edges")
                .count(),
            2
        );
        let revision = writer.revision().unwrap();
        let rolled_back: Result<(), StoreError> = writer.write_transaction(|rows| {
            rows.delete("edges", &StoragePredicate::IsTrue)
                .map_err(StoreError::Kit)?;
            assert_eq!(writer.dominant_file().unwrap(), None);
            assert!(writer.dominant_file_memo.lock().unwrap().is_none());
            Err(StoreError::ReadOnly)
        });
        assert!(rolled_back.is_err());
        assert_eq!(writer.revision().unwrap(), revision);
        assert_eq!(writer.dominant_file().unwrap(), before);
        assert!(writer.dominant_file_memo.lock().unwrap().is_none());
    }

    #[test]
    fn zit_dominant_new_and_reconnected_stores_start_empty_even_at_equal_revisions() {
        let (_one, first) = writer("dominant-first");
        let (_two, second) = writer("dominant-second");
        // Empty independent stores have the same revision, so connection-local ownership matters even before writes.
        assert_eq!(first.revision().unwrap(), second.revision().unwrap());
        let reader = Store::open_reader(first.path()).unwrap();
        assert!(reader.dominant_file_memo.lock().unwrap().is_none());
        reader.dominant_file().unwrap();
        let other = Store::open_reader(second.path()).unwrap();
        assert!(other.dominant_file_memo.lock().unwrap().is_none());
        assert_eq!(other.dominant_file().unwrap(), None);
        // A writer cannot populate its memo through the API; plant one to prove reconnect explicitly drops the field.
        *first.dominant_file_memo.lock().unwrap() = Some((0, None));
        first.reconnect().unwrap();
        assert!(first.dominant_file_memo.lock().unwrap().is_none());
    }

    /// Proves by ordering, not timing, that a reader paused after its build does not hold the memo lock against another
    /// reader; holding the memo lock across the build makes this hang. It shows nothing about SQL overlap.
    #[test]
    fn zit_dominant_one_readers_build_does_not_block_another_reader() {
        use super::super::memo_build_hook::set_memo_build_hook;
        use std::sync::mpsc::channel;

        let (_dir, writer) = writer("dominant-overlap");
        add_file(&writer, "core/engine.ts", 40, false);
        let reader = Store::open_reader(writer.path()).unwrap();
        let expected = writer.dominant_file().unwrap();
        let (entered_tx, entered_rx) = channel();
        let (release_tx, release_rx) = channel();
        std::thread::scope(|scope| {
            let first = scope.spawn(|| {
                set_memo_build_hook(Some(Box::new(move || {
                    entered_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                })));
                let answer = reader.dominant_file();
                set_memo_build_hook(None);
                answer
            });
            entered_rx.recv().unwrap();
            let second = reader.dominant_file();
            release_tx.send(()).unwrap();
            assert_eq!(second.unwrap(), expected);
            assert_eq!(first.join().unwrap().unwrap(), expected);
        });
    }

    #[test]
    fn zit_dominant_a_commit_before_the_recheck_is_not_memoised() {
        use super::super::memo_build_hook::set_memo_build_hook;
        use std::sync::Arc;

        let (_dir, writer) = writer("dominant-commit-during-compute");
        add_file(&writer, "core/engine.ts", 40, false);
        let writer = Arc::new(writer);
        let reader = Store::open_reader(writer.path()).unwrap();
        let mut commit = Some(Arc::clone(&writer));
        set_memo_build_hook(Some(Box::new(move || {
            if let Some(writer) = commit.take() {
                add_file(&writer, "ext/plugin.ts", 120, false);
            }
        })));
        let answer = reader.dominant_file().unwrap();
        set_memo_build_hook(None);
        assert_eq!(answer, writer.dominant_file().unwrap());
        assert_eq!(answer.as_ref().unwrap().file_path, "ext/plugin.ts");
        assert_eq!(
            reader.dominant_file_memo.lock().unwrap().as_ref().unwrap().0,
            reader.revision().unwrap()
        );
        assert_eq!(reader.dominant_file().unwrap(), answer);
    }

    #[test]
    fn zit_dominant_a_build_that_straddles_reconnect_is_not_memoised() {
        use super::super::memo_build_hook::set_memo_build_hook;
        use std::sync::Arc;

        let (_dir, writer) = writer("dominant-reconnect-during-compute");
        add_file(&writer, "core/engine.ts", 40, false);
        let expected = writer.dominant_file().unwrap();
        let reader = Arc::new(Store::open_reader(writer.path()).unwrap());
        let mut reconnect = Some(Arc::clone(&reader));
        set_memo_build_hook(Some(Box::new(move || {
            if let Some(reader) = reconnect.take() {
                reader.reconnect().unwrap();
            }
        })));
        let answer = reader.dominant_file().unwrap();
        set_memo_build_hook(None);
        assert_eq!(answer, expected);
        assert!(reader.dominant_file_memo.lock().unwrap().is_none());
    }
}
