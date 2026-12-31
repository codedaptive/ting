// codechi:test zit
mod integration {
    use super::super::hidden_totals::HiddenTotals;
    use crate::database::test_store::{file, seeded};
    use crate::{LayeredStore, Store, StoreBatch};

    #[test]
    fn layered_stored_hidden_totals_require_matching_content_and_chain() {
        for (change, expected) in [("none", Some(HiddenTotals::default())), ("top", None), ("base", None)] {
            let (dir, base) = seeded("stacked-stored-totals");
            let path = base.path().to_owned();
            let middle_path = dir.join("middle.db");
            let middle = LayeredStore::create(&middle_path, Box::new(base)).unwrap();
            let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
            let batch = StoreBatch {
                files: &[file("new.ts", "new")],
                ..Default::default()
            };
            match change {
                "top" => { top.overlay.write_batch(&batch).unwrap(); }
                "base" => {
                    let base = Store::open_writer(&path).unwrap();
                    base.write_batch(&batch).unwrap();
                    let revision = base.content_revision().unwrap();
                    let middle = LayeredStore::open(&middle_path, Box::new(base)).unwrap();
                    middle.write_batch_pinned(&StoreBatch::default(), revision).unwrap();
                }
                _ => {}
            }
            assert_eq!(top.stored_hidden_totals().unwrap(), expected, "{change}");
        }
    }
}
