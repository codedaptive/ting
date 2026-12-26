use std::cell::Cell;

use super::count_held::count_held;
use super::HeldVerdict::{Held, NotHeld, Unknown};

#[test]
fn count_held_marks_the_measurement_incomplete_only_for_unknown_paths() {
    let unread = Cell::new(false);
    let held = count_held(|path| match path {
        "outside" => NotHeld,
        "failed" => Unknown,
        _ => Held,
    }, &unread);
    for (path, counted, incomplete) in [
        ("outside", false, false),
        ("inside", true, false),
        ("failed", false, true),
        ("another", true, true),
    ] {
        assert_eq!((held(path), unread.get()), (counted, incomplete), "{path}");
    }
}
