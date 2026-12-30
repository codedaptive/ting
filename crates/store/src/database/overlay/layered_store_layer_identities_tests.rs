// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::overlay_base::OverlayBase;
    use crate::database::base::write_identity_record::write_identity_record;
    use crate::database::test_store::{file, seeded};
    use crate::identity::{IdentityRecord, OwnGeneration, OwnGenerationInputs, RecordedIdentity};
    use crate::layer_file::LayerIdentity;
    use crate::{FileWrites, LayeredStore, Store, StoreBatch};

    #[test]
    fn layered_identities_are_top_first_and_follow_each_raw_revision() {
        for (changed, label) in [(0, "identities-top"), (1, "identities-middle"), (2, "identities-base")] {
            let (dir, base) = seeded(label);
            let generation = OwnGeneration { folder: "repo".into(), index_folder: ".ccting".into(), generation: 3 };
            let inputs = OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None };
            write_identity_record(base.rows().as_ref(), base.path(), &IdentityRecord::Own {
                generation: generation.clone(), inputs: inputs.clone(), layers_below: vec![],
            }).unwrap();
            let base_path = base.path().to_owned();
            let base_revision = base.content_revision().unwrap();
            let middle = Arc::new(LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap());
            for name in ["first.ts", "second.ts"] {
                middle.write_batch(&StoreBatch { files: &[file(name, "new")], ..Default::default() }).unwrap();
            }
            let middle_base: Arc<dyn OverlayBase> = middle.clone();
            let top = LayeredStore::create(&dir.join("top.db"), middle_base).unwrap();
            let mut expected = vec![
                LayerIdentity { recorded: None, content_revision: top.overlay.content_revision().unwrap() },
                LayerIdentity { recorded: None, content_revision: middle.overlay.content_revision().unwrap() },
                LayerIdentity { recorded: Some(RecordedIdentity::Own { generation, inputs }), content_revision: base_revision },
            ];
            assert_ne!(expected[0].content_revision, expected[1].content_revision, "{label}");
            assert_ne!(expected[1].content_revision, expected[2].content_revision, "{label}");
            assert_ne!(expected[0].content_revision, expected[2].content_revision, "{label}");
            assert_eq!(top.layer_identities().unwrap(), expected, "{label}");
            let batch = StoreBatch { files: &[file("changed.ts", "new")], ..Default::default() };
            let revision = match changed {
                0 => { top.write_batch(&batch).unwrap(); top.overlay.content_revision().unwrap() }
                1 => { middle.write_batch(&batch).unwrap(); middle.overlay.content_revision().unwrap() }
                _ => { let base = Store::open_writer(&base_path).unwrap(); base.write_batch(&batch).unwrap(); base.content_revision().unwrap() }
            };
            assert_ne!(expected[changed].content_revision, revision, "{label}");
            expected[changed].content_revision = revision;
            assert_eq!(top.layer_identities().unwrap(), expected, "{label}");
        }
    }
}
