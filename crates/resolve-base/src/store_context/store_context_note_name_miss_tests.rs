// codechi:test zit
mod integration {
    use super::super::{MemoBounds, StoreContext};
    use crate::test_support::TempStore;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_counts_misses_only_while_waiting_to_load_names() {
        let t = TempStore::new("note-name-miss");
        for (state, bounds, initial, names, expected) in [
            ("disabled", MemoBounds::none(), 0, None, 0),
            ("loaded", MemoBounds::default(), 2048, Some(Default::default()), 2048),
            ("waiting", MemoBounds::default(), 0, None, 1),
        ] {
            let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), bounds);
            {
                let mut memo = ctx.memo.lock().unwrap();
                memo.name_misses = initial;
                memo.names = names;
            }
            ctx.note_name_miss();
            assert_eq!(ctx.memo.lock().unwrap().name_misses, expected, "{state}");
        }
    }
}
