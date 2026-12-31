// codechi:test zit
mod integration {
    use crate::database::segment_vocab::test_vocab::{expected, rows, sample_nodes};
    use crate::database::test_store::{node, writer};
    use crate::database::{Store, StoreBatch};
    use rusqlite::Connection;
    use std::cell::Cell;
    use crate::StoreError;

    #[test]
    fn zit_segment_vocab_heal_before_write_on_writer_and_reader() {
        for (reader, fail) in [(false, false), (true, false), (false, true), (true, true)] {
            let (_dir, store) = writer("segment-heal-before");
            store.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
            store.clear_name_segment_vocab().unwrap();
            let path = store.path().to_path_buf();
            let store = if reader { drop(store); Store::open_reader(&path).unwrap() } else { store };
            let calls = Cell::new(0);
            let result = store.heal_segment_vocab_if_empty_before(|| {
                calls.set(calls.get() + 1);
                assert!(rows(&path).is_empty());
                if fail { Err(StoreError::SchemaVersion { found: 123, expected: 456 }) } else { Ok(()) }
            });
            assert_eq!(calls.get(), 1, "reader={reader}, fail={fail}");
            if fail {
                assert!(matches!(result, Err(StoreError::SchemaVersion { found: 123, expected: 456 })));
                assert!(rows(&path).is_empty());
                if reader {
                    let writer = Store::open_writer(&path).unwrap();
                    assert!(writer.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
                    assert_eq!(rows(&path), expected());
                }
            } else {
                assert!(result.unwrap());
                assert_eq!(rows(&path), expected());
            }
        }
    }

    #[test]
    fn zit_segment_vocab_heal_writes_only_pages_with_segments() {
        let mut many_names = vec!["a"; 2001];
        many_names.push("userId");
        for (reader, names, expected) in [
            (false, &["a", "42", "b_c", "abcdefghijklmnopqrstuvwxyzabcdefgh"][..], vec![]),
            (true, &["a", "42", "b_c", "abcdefghijklmnopqrstuvwxyzabcdefgh"][..], vec![]),
            (false, &["a", "userId"][..], vec![("id", "userId"), ("user", "userId")]),
            (true, &["a", "userId"][..], vec![("id", "userId"), ("user", "userId")]),
            (false, many_names.as_slice(), vec![("id", "userId"), ("user", "userId")]),
            (true, many_names.as_slice(), vec![("id", "userId"), ("user", "userId")]),
        ] {
            let (_dir, store) = writer("segment-heal-segment-pages");
            let nodes: Vec<_> = names.iter().enumerate().map(|(i, name)| node(&i.to_string(), name, "a.ts", 1)).collect();
            store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
            store.clear_name_segment_vocab().unwrap();
            let path = store.path().to_path_buf();
            let store = if reader { drop(store); Store::open_reader(&path).unwrap() } else { store };
            let revision = store.revision().unwrap();
            let calls = Cell::new(0);
            let result = store.heal_segment_vocab_if_empty_before(|| {
                calls.set(calls.get() + 1);
                assert!(rows(&path).is_empty());
                Ok(())
            });
            assert_eq!(calls.get(), u32::from(!expected.is_empty()), "reader={reader}, names={names:?}");
            assert!(matches!(result, Ok(true)), "reader={reader}, names={names:?}");
            assert_eq!(rows(&path), expected.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>());
            let after = Store::open_reader(&path).unwrap().revision().unwrap();
            if expected.is_empty() {
                assert_eq!(after, revision, "reader={reader}");
            } else {
                assert_ne!(after, revision, "reader={reader}");
            }
        }
    }

    #[test]
    fn zit_segment_vocab_heal_before_write_skips_when_nothing_to_write() {
        for case in ["existing", "empty", "nonsegmentable"] {
            let (_dir, store) = writer("segment-heal-before-skip");
            let nodes = match case {
                "existing" => sample_nodes(),
                "nonsegmentable" => sample_nodes().into_iter().filter(|n| matches!(n.kind, shared::NodeKind::File | shared::NodeKind::Import)).collect(),
                _ => Vec::new(),
            };
            store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
            let before = rows(store.path());
            let calls = Cell::new(0);
            let result = store.heal_segment_vocab_if_empty_before(|| { calls.set(calls.get() + 1); Ok(()) }).unwrap();
            assert_eq!(calls.get(), 0, "{case}");
            assert_eq!(result, case != "empty", "{case}");
            assert_eq!(rows(store.path()), if case == "existing" { expected() } else { vec![] }, "{case}");
            assert_eq!(rows(store.path()), before, "{case}");
        }
    }

    #[test]
    fn zit_segment_vocab_heal_writer_rebuilds_and_is_idempotent() {
        let (_dir, store) = writer("segment-heal-writer");
        store.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        store.clear_name_segment_vocab().unwrap();
        assert!(store.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        assert_eq!(rows(store.path()), expected());
        assert!(store.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        assert_eq!(rows(store.path()), expected());
    }

    #[test]
    fn zit_segment_vocab_heal_nonempty_does_not_rebuild() {
        let (_dir, store) = writer("segment-heal-existing");
        store.write_batch(&StoreBatch { nodes: &[node("n", "userId", "a.ts", 1)], ..StoreBatch::default() }).unwrap();
        let raw = Connection::open(store.path()).unwrap();
        raw.execute("DELETE FROM name_segment_vocab WHERE segment='id'", []).unwrap();
        assert!(store.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        assert_eq!(rows(store.path()), [("user".into(), "userId".into())]);
    }

    #[test]
    fn zit_segment_vocab_heal_empty_graph_returns_false() {
        let (_dir, store) = writer("segment-heal-empty");
        assert!(!store.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        assert!(rows(store.path()).is_empty());
    }

    #[test]
    fn zit_segment_vocab_heal_reader_reopens_writer() {
        let (_dir, store) = writer("segment-heal-reader");
        store.write_batch(&StoreBatch { nodes: &sample_nodes(), ..StoreBatch::default() }).unwrap();
        store.clear_name_segment_vocab().unwrap();
        let path = store.path().to_path_buf();
        drop(store);
        let reader = Store::open_reader(&path).unwrap();
        assert!(reader.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        assert_eq!(rows(&path), expected());
    }

    #[test]
    fn zit_segment_vocab_heal_pages_and_deduplicates() {
        let (_dir, store) = writer("segment-heal-pages");
        let mut nodes: Vec<_> = (0..2500).map(|i| node(&format!("id{i}"), &format!("fnAlpha{i:04}"), "a.ts", 1)).collect();
        nodes.push(node("duplicate", "fnAlpha0001", "b.ts", 1));
        store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
        store.clear_name_segment_vocab().unwrap();
        assert!(store.heal_segment_vocab_if_empty_before(|| Ok(())).unwrap());
        let result = rows(store.path());
        assert_eq!(result.len(), 5000);
        assert!(result.contains(&("fn".into(), "fnAlpha0001".into())));
        assert!(result.contains(&("alpha0001".into(), "fnAlpha0001".into())));
        assert!(result.contains(&("alpha2499".into(), "fnAlpha2499".into())));
    }
}
