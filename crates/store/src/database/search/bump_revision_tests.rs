// codechi:test zit
//! `bump_revision`: the first value comes from the clock, each later one is one more, and an unreadable counter
//! fails rather than starts over.

mod integration {
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::database::search::bump_revision::bump_revision;
    use crate::database::search::read_revision::read_revision;
    use crate::database::search::revision_key::REVISION_KEY;
    use crate::database::test_store::writer;

    fn micros_now() -> u64 {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock after 1970");
        u64::try_from(elapsed.as_micros()).expect("fits")
    }

    #[test]
    fn zit_starts_from_the_clock_then_counts_by_one() {
        let (_dir, store) = writer("bump-revision");
        let rows = store.rows();
        let before = micros_now();
        let first = bump_revision(rows.as_ref()).expect("bump");
        assert!(first >= before && first <= micros_now(), "{first}");
        assert_eq!(bump_revision(rows.as_ref()).expect("bump"), first + 1);
        assert_eq!(read_revision(rows.as_ref()).expect("read"), Some(first + 1));
    }

    #[test]
    fn zit_counts_on_from_a_stored_value() {
        let (_dir, store) = writer("bump-revision-stored");
        store.set_metadata(REVISION_KEY, "7", 1).expect("set");
        assert_eq!(bump_revision(store.rows().as_ref()).expect("bump"), 8);
    }

    #[test]
    fn zit_an_unreadable_counter_is_an_error_and_is_left_as_it_is() {
        let (_dir, store) = writer("bump-revision-bad");
        store.set_metadata(REVISION_KEY, "x", 1).expect("set");
        assert!(bump_revision(store.rows().as_ref()).is_err());
        assert_eq!(
            store.metadata(REVISION_KEY).expect("read"),
            Some("x".into())
        );
    }
}
