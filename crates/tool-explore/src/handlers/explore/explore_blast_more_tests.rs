// codechi:test zut
use super::explore_blast_more::explore_blast_more;

#[test]
fn the_overflow_count_is_named_only_past_the_cap() {
    assert_eq!(explore_blast_more(6, 4, " more"), " +2 more");
    assert_eq!(explore_blast_more(5, 4, ""), " +1");
    assert_eq!(explore_blast_more(4, 4, " more"), "");
}
