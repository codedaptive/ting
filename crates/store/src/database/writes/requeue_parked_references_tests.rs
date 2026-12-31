// codechi:test zit
//! `Store::requeue_parked_references`: parked rows back to pending, all or by tail; pending rows untouched.

mod integration {
    use crate::database::test_store::reference;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::HideCauses;
    use crate::test_dir::TestDir;

    /// A writer with three parked calls, `a -> util.greet` and `b -> other.greet` (tail `greet`) and `a -> render`
    /// (tail `render`), and one pending call `c -> greet`.
    fn parked(label: &str) -> (TestDir, Store) {
        let (dir, store) = writer(label);
        let references = [
            reference("a", "util.greet", "a.ts"),
            reference("a", "render", "a.ts"),
            reference("b", "other.greet", "b.ts"),
        ];
        store
            .write_batch(&StoreBatch {
                references: &references,
                ..StoreBatch::default()
            })
            .expect("write");
        let pending = store.pending_references_after(0, 10, None).expect("read");
        assert_eq!(store.park_references(&pending, &HideCauses::new()).expect("park"), 3);
        store
            .write_batch(&StoreBatch {
                references: &[reference("c", "greet", "c.ts")],
                ..StoreBatch::default()
            })
            .expect("write");
        (dir, store)
    }

    fn pending_names(store: &Store) -> Vec<String> {
        let mut names: Vec<String> = store
            .pending_references_after(0, 10, None)
            .expect("read")
            .into_iter()
            .map(|r| r.reference_name)
            .collect();
        names.sort();
        names
    }

    #[test]
    fn zit_all_parked_references_go_back_to_pending() {
        let (_dir, store) = parked("requeue-all");
        assert_eq!(store.requeue_parked_references(None).expect("requeue"), 3);
        assert_eq!(
            pending_names(&store),
            ["greet", "other.greet", "render", "util.greet"]
        );
        assert_eq!(store.requeue_parked_references(None).expect("again"), 0);
    }

    #[test]
    fn zit_by_name_only_those_parked_under_it() {
        let (_dir, store) = parked("requeue-name");
        assert_eq!(
            store
                .requeue_parked_references(Some(&["greet", "missing"]))
                .expect("requeue"),
            2
        );
        assert_eq!(
            pending_names(&store),
            ["greet", "other.greet", "util.greet"]
        );
        assert_eq!(store.counts().expect("counts").pending_references, 3);
    }

    #[test]
    fn zit_no_names_reopen_nothing_and_still_move_the_revision() {
        let (_dir, store) = parked("requeue-none");
        let before = store.revision().expect("revision");
        assert_eq!(
            store.requeue_parked_references(Some(&[])).expect("requeue"),
            0
        );
        assert_eq!(pending_names(&store), ["greet"]);
        assert_eq!(store.revision().expect("revision"), before + 1);
    }
}
