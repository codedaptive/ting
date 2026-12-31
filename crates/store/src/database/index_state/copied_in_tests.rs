// codechi:test zit
//! `Store::copied_in` reads only its own mark, including on an overlay handle.

mod integration {
    use crate::database::test_store::writer;
    use crate::{LayeredStore, Store};

    #[test]
    fn zit_copied_in() {
        for (case, base_mark, overlay_mark, expected) in [
            ("fresh writer", false, false, false),
            ("fresh reader", false, false, false),
            ("marked", true, false, true),
            ("base only", true, false, false),
            ("overlay only", false, true, true),
        ] {
            let (dir, base) = writer(case);
            if base_mark { base.mark_copied_in(1).unwrap(); }
            let store = if case == "base only" || case == "overlay only" {
                LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store()
            } else { base };
            if overlay_mark { store.mark_copied_in(2).unwrap(); }
            let reader = (case == "fresh reader").then(|| Store::open_reader(store.path()).unwrap());
            let target = reader.as_ref().unwrap_or(&store);
            assert_eq!(target.copied_in().unwrap(), expected, "{case}");
        }
    }
}
