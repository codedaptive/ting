// codechi:test zit
//! `bump_counter`: the counter under the key it is given starts from the clock, then counts by one; other keys
//! are left alone; an unreadable counter fails and is left as it is.

mod integration {
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::database::search::bump_counter::bump_counter;
    use crate::database::test_store::writer;

    fn micros_now() -> u64 {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock after 1970");
        u64::try_from(elapsed.as_micros()).expect("fits")
    }

    #[test]
    fn zit_starts_from_the_clock_then_counts_by_one_under_its_key() {
        let (_dir, store) = writer("bump-counter");
        store.set_metadata("other", "3", 1).expect("set");
        let rows = store.rows();
        let before = micros_now();
        let first = bump_counter(rows.as_ref(), "mine").expect("bump");
        assert!(first >= before && first <= micros_now(), "{first}");
        assert_eq!(bump_counter(rows.as_ref(), "mine").expect("bump"), first + 1);
        assert_eq!(store.metadata("mine").expect("read"), Some((first + 1).to_string()));
        assert_eq!(store.metadata("other").expect("read"), Some("3".into()));
    }

    #[test]
    fn zit_counts_on_from_a_stored_value() {
        let (_dir, store) = writer("bump-counter-stored");
        store.set_metadata("mine", "41", 1).expect("set");
        assert_eq!(bump_counter(store.rows().as_ref(), "mine").expect("bump"), 42);
    }

    #[test]
    fn zit_an_unreadable_counter_is_an_error_and_is_left_as_it_is() {
        let (_dir, store) = writer("bump-counter-bad");
        store.set_metadata("mine", "x", 1).expect("set");
        assert!(bump_counter(store.rows().as_ref(), "mine").is_err());
        assert_eq!(store.metadata("mine").expect("read"), Some("x".into()));
    }
}
