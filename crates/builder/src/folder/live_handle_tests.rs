// codechi:test zut
use std::path::Path;

use super::{live_holders, LiveHandle};

#[test]
fn live_holders_lists_the_open_handles_of_one_database_until_they_drop() {
    let database = Path::new("/live-handle-tests/a/ccting.db");
    let other_spelling = Path::new("/live-handle-tests/b/../a/ccting.db");
    let other_database = Path::new("/live-handle-tests/b/ccting.db");
    let holders = || [database, other_spelling, other_database].map(live_holders);

    let first = LiveHandle::open(database, "a first read");
    let one_open = holders();
    let second = LiveHandle::open(other_spelling, "a second read");
    let two_open = holders();
    drop(first);
    let first_dropped = holders();
    drop(second);
    let both_dropped = holders();

    let none: Vec<&str> = Vec::new();
    for (name, got, want) in [
        ("one open", one_open, vec!["a first read"]),
        ("two open", two_open, vec!["a first read", "a second read"]),
        ("first dropped", first_dropped, vec!["a second read"]),
        ("both dropped", both_dropped, none.clone()),
    ] {
        assert_eq!(got, [want.clone(), want, none.clone()], "{name}");
    }
}
