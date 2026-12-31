// codechi:test zit
//! `LayeredStore::read_one_state`: a quiet stack answers its read with two states, the overlay's then the base's; a write transaction on a layer, or a `set_metadata` of `indexed_at_commit`, `write_count` or `index_incomplete`, during the read sends it round again; `set_metadata` of the pin is refused and the read is not repeated.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::schema::BASE_CONTENT_REVISION_KEY;
    use crate::{IndexCompletion, LayerId, LayerState, LayeredStore, MetadataWrites, StateRead, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_read_one_state() {
        let (dir, base) = writer("layered-read-one-state");
        base.finish_index_job(
            &StoreBatch::default(),
            &[("indexed_at_commit", "abc123")],
            1,
        )
        .unwrap();
        let base_path = base.path().to_path_buf();
        let overlay_path = dir.join("overlay.db");
        let layer = LayeredStore::create(&overlay_path, Box::new(base)).unwrap();
        layer.overlay.set_metadata("write_count", "4", 1).unwrap();
        let mut reads = 0;
        let answer = layer.read_one_state(|stack| {
            reads += 1;
            stack.write_count()
        });
        let expected = StateRead::Read {
            value: 4,
            states: vec![
                LayerState {
                    layer: LayerId::new(&overlay_path),
                    recorded_revision: None,
                    writes: 4,
                    completion: IndexCompletion::Complete,
                    origin: None,
                },
                LayerState {
                    layer: LayerId::new(&base_path),
                    recorded_revision: Some("abc123".into()),
                    writes: 1,
                    completion: IndexCompletion::Complete,
                    origin: None,
                },
            ],
        };
        assert_eq!(answer.unwrap(), expected);
        assert_eq!(reads, 1);

        let (dir, base) = writer("layered-read-one-state-zero");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let mut reads = 0;
        let answer = layer.read_one_state(|stack| {
            reads += 1;
            Ok((stack.write_count().is_ok(), stack.write_count().is_ok()))
        }).unwrap();
        let StateRead::Read { value, states } = answer else {
            panic!("write 0: expected a settled read");
        };
        assert_eq!(reads, 1, "write 0: reads");
        assert_eq!(value, (true, true), "write 0: both reads succeeded");
        assert_eq!(states[0].writes, 0, "write 0: overlay");
        assert_eq!(states[1].writes, 0, "write 0: base");
    }

    /// The one value a row's mid-read write changes, as text so every row compares the same type.
    fn probe(case: &str, stack: &LayeredStore, base_writer: &Store) -> Result<String, StoreError> {
        Ok(match case {
            "overlay commit" => format!("{:?}", stack.overlay.revision()?),
            "base commit" => format!("{:?}", base_writer.revision()?),
            "pin commit" | "pin by set_metadata" => format!("{:?}", stack.base_pin()?),
            "indexed_at_commit" => format!("{:?}", stack.overlay.metadata("indexed_at_commit")?),
            "write_count" => format!("{:?}", stack.write_count()?),
            _ => unreachable!(),
        })
    }

    #[test]
    fn zit_layered_read_one_state_reads_again_after_a_commit() {
        for case in ["overlay commit", "base commit", "pin commit", "indexed_at_commit", "write_count", "pin by set_metadata"] {
            let (dir, base) = writer("layered-read-one-state-commit");
            let base_writer = Store::open_writer(base.path()).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            if case == "pin commit" {
                let files = [file("a.ts", "ha")];
                base_writer.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
            }
            let pin = layer.base_pin().unwrap();
            let before = probe(case, &layer, &base_writer).unwrap();
            let mut refusal = None;
            let mut reads = 0;
            // Each round returns the probe taken before its write, so a settled answer from round 1 carries `before`.
            let answer = layer.read_one_state(|stack| {
                reads += 1;
                let seen = (probe(case, stack, &base_writer)?, stack.write_count().is_ok());
                if reads == 1 {
                    match case {
                        "overlay commit" => { stack.overlay.write_batch(&StoreBatch::default())?; }
                        "base commit" => { base_writer.write_batch(&StoreBatch::default())?; }
                        "pin commit" => { stack.write_batch_pinned(&StoreBatch::default(), base_writer.content_revision()?)?; }
                        "indexed_at_commit" => MetadataWrites::set_metadata(stack, "indexed_at_commit", "", 1)?,
                        "write_count" => { stack.finish_index_job(&StoreBatch::default(), &[], 1)?; }
                        "pin by set_metadata" => {
                            refusal = Some(MetadataWrites::set_metadata(stack, BASE_CONTENT_REVISION_KEY, "999", 1));
                        }
                        _ => unreachable!(),
                    }
                }
                Ok(seen)
            });
            let StateRead::Read { value, states } = answer.unwrap() else {
                panic!("{case}: expected a settled read");
            };
            let expected = match case {
                "overlay commit" => format!("{:?}", layer.overlay.revision().unwrap()),
                "base commit" => format!("{:?}", base_writer.revision().unwrap()),
                "pin commit" => format!("{:?}", Some(base_writer.content_revision().unwrap())),
                "indexed_at_commit" => format!("{:?}", Some("")),
                "write_count" => format!("{:?}", layer.write_count().unwrap()),
                "pin by set_metadata" => format!("{:?}", pin),
                _ => unreachable!(),
            };
            assert_eq!(value, (expected.clone(), true), "{case}: settled probe");
            if case == "pin by set_metadata" {
                assert!(matches!(refusal, Some(Err(StoreError::PinBySetMetadata))), "{case}: pin write must be refused");
                assert_eq!(layer.base_pin().unwrap(), pin, "{case}: pin unchanged");
                assert_eq!(reads, 1, "{case}: reads");
                continue;
            }
            assert_ne!(before, expected, "{case}: the write moves the probe");
            assert_eq!(reads, 2, "{case}: reads");
            if case == "indexed_at_commit" {
                assert_eq!(states[0].recorded_revision, Some(String::new()), "{case}: recorded revision");
            }
            if case == "write_count" {
                assert_eq!(format!("{:?}", states[0].writes), expected, "{case}: overlay writes");
            }
        }
    }
}
