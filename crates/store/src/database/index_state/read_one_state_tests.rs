// codechi:test zit
//! `Store::read_one_state`: a quiet store answers with its state; writes and changes to `indexed_at_commit`, `write_count`, `index_incomplete` or `copied_in` send the read round again.

mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{IndexCompletion, LayerId, LayerState, StateRead, Store, StoreBatch};

    #[test]
    fn zit_read_one_state() {
        let (_dir, store) = writer("read-one-state");
        let nodes = [node("a1", "alpha", "a.ts", 1)];
        let files = [file("a.ts", "ha")];
        let batch = StoreBatch {
            nodes: &nodes,
            files: &files,
            ..Default::default()
        };
        store
            .finish_index_job(&batch, &[("indexed_at_commit", "abc123")], 2)
            .unwrap();
        let expected = StateRead::Read {
            value: 1,
            states: vec![LayerState {
                layer: LayerId::new(store.path()),
                recorded_revision: Some("abc123".into()),
                writes: 1,
                completion: IndexCompletion::Complete,
                origin: None,
            }],
        };
        let reader = Store::open_reader(store.path()).unwrap();
        for (case, opened) in [("writer", &store), ("reader", &reader)] {
            let mut reads = 0;
            let answer = opened.read_one_state(|s| {
                reads += 1;
                Ok(s.nodes_by_file("a.ts")?.len())
            });
            assert_eq!(answer.unwrap(), expected, "{case}");
            assert_eq!(reads, 1, "{case}: one read");
        }
    }

    #[test]
    fn zit_read_one_state_reads_again_after_a_commit() {
        for case in ["rows-only batch", "recorded revision", "incomplete mark", "copied-in mark"] {
            let (_dir, store) = writer("read-one-state-commit");
            let mut reads = 0;
            let answer = store.read_one_state(|s| {
                reads += 1;
                let value = if case == "rows-only batch" {
                    s.nodes_by_file("a.ts")?.first().map(|n| n.id.clone())
                } else if case == "recorded revision" {
                    s.metadata("indexed_at_commit")?
                } else if case == "copied-in mark" {
                    Some(s.copied_in()?.to_string())
                } else {
                    None
                };
                if reads == 1 {
                    if case == "rows-only batch" {
                        let nodes = [node("a1", "alpha", "a.ts", 1)];
                        let files = [file("a.ts", "ha")];
                        store.write_batch(&StoreBatch {
                            nodes: &nodes,
                            files: &files,
                            ..Default::default()
                        })?;
                    } else if case == "recorded revision" {
                        store.set_metadata("indexed_at_commit", "def456", 1)?;
                    } else if case == "copied-in mark" {
                        store.mark_copied_in(1)?;
                    } else {
                        store.begin_index_job(1)?;
                    }
                }
                Ok(value)
            }).unwrap();
            assert_eq!(reads, 2, "{case}: reads");
            let StateRead::Read { value, states } = answer else {
                panic!("{case}: expected a settled read");
            };
            match case {
                "rows-only batch" => assert_eq!(value.as_deref(), Some("a1"), "{case}"),
                "recorded revision" => {
                    assert_eq!(value.as_deref(), Some("def456"), "{case}");
                    assert_eq!(states[0].recorded_revision.as_deref(), Some("def456"), "{case}");
                }
                "incomplete mark" => {
                    assert_eq!(states[0].completion, IndexCompletion::Incomplete, "{case}");
                }
                "copied-in mark" => assert_eq!(value.as_deref(), Some("true"), "{case}"),
                _ => unreachable!(),
            }
        }
    }
}
