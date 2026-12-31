// codechi:test rit
mod integration {
    use std::cell::Cell;

    use shared::NodeKind;

    use crate::database::segment_vocab::test_vocab::rows;
    use crate::database::test_store::{node, writer};
    use crate::{LayeredStore, StoreBatch, StoreError};

    #[test]
    fn zit_layered_heal_writes_only_pages_with_segments() {
        let mut many_names = vec!["a"; 2001];
        many_names.push("userId");
        for (names, expected) in [
            (&["a", "42", "b_c", "abcdefghijklmnopqrstuvwxyzabcdefgh"][..], vec![]),
            (&["a", "userId"][..], vec![("id", "userId"), ("user", "userId")]),
            (many_names.as_slice(), vec![("id", "userId"), ("user", "userId")]),
        ] {
            let (dir, base) = writer("layered-heal-segment-pages");
            let nodes: Vec<_> = names.iter().enumerate().map(|(i, name)| node(&i.to_string(), name, "a.ts", 1)).collect();
            base.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
            base.clear_name_segment_vocab().unwrap();
            let base_path = base.path().to_path_buf();
            let overlay_path = dir.join("overlay.db");
            let handle = LayeredStore::create(&overlay_path, Box::new(base)).unwrap().into_store();
            let base_reader = crate::Store::open_reader(&base_path).unwrap();
            let base_revision = base_reader.revision().unwrap();
            let revision = handle.revision().unwrap();
            let calls = Cell::new(0);
            let result = handle.heal_segment_vocab_if_empty_before(|| {
                calls.set(calls.get() + 1);
                assert!(rows(&overlay_path).is_empty());
                Ok(())
            });
            assert_eq!(calls.get(), u32::from(!expected.is_empty()), "names={names:?}");
            assert!(matches!(result, Ok(true)), "names={names:?}");
            assert_eq!(rows(&overlay_path), expected.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>());
            assert!(rows(&base_path).is_empty());
            assert_eq!(base_reader.revision().unwrap(), base_revision);
            if expected.is_empty() {
                assert_eq!(handle.revision().unwrap(), revision);
            } else {
                assert_ne!(handle.revision().unwrap(), revision);
            }
        }
    }

    #[test]
    fn zit_layered_heal_before_write() {
        for case in ["write", "error", "existing", "empty", "nonsegmentable"] {
            let (dir, base) = writer("layered-heal-before");
            if case == "nonsegmentable" {
                let mut file = node("f", "userId.ts", "a.ts", 1);
                file.kind = NodeKind::File;
                base.write_batch(&StoreBatch { nodes: &[file], ..StoreBatch::default() }).unwrap();
            } else if case != "empty" {
                base.write_batch(&StoreBatch {
                    nodes: &[node("a", "userId", "a.ts", 1)], ..StoreBatch::default()
                }).unwrap();
            }
            if case != "existing" {
                base.clear_name_segment_vocab().unwrap();
            }
            let base_path = base.path().to_path_buf();
            let overlay_path = dir.join("overlay.db");
            let handle = LayeredStore::create(&overlay_path, Box::new(base)).unwrap().into_store();
            let calls = Cell::new(0);
            let result = handle.heal_segment_vocab_if_empty_before(|| {
                calls.set(calls.get() + 1);
                assert!(handle.name_segment_vocab_after(None, 10).unwrap().is_empty());
                assert!(rows(&overlay_path).is_empty());
                if case == "error" { Err(StoreError::SchemaVersion { found: 123, expected: 456 }) } else { Ok(()) }
            });
            assert_eq!(calls.get(), u32::from(case == "write" || case == "error"), "{case}");
            if case == "error" {
                assert!(matches!(result, Err(StoreError::SchemaVersion { found: 123, expected: 456 })));
            } else {
                assert_eq!(result.unwrap(), case != "empty", "{case}");
            }
            let expected = vec![("id".to_string(), "userId".to_string()), ("user".to_string(), "userId".to_string())];
            assert_eq!(handle.name_segment_vocab_after(None, 10).unwrap(), if case == "write" || case == "existing" { expected.clone() } else { vec![] }, "{case}");
            assert_eq!(rows(&overlay_path), if case == "write" { expected.clone() } else { vec![] }, "{case}");
            assert_eq!(rows(&base_path), if case == "existing" { expected } else { vec![] }, "{case}");
        }
    }
}
