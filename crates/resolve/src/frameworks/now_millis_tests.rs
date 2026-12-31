// codechi:test zut
use super::now_millis::now_millis;

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_now_millis_lies_between_two_clock_reads() {
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let value = now_millis();
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert!((before..=after).contains(&value));
    }

    #[test]
    fn zit_now_millis_is_after_2020() {
        assert!(now_millis() > 1_577_836_800_000);
    }
}
