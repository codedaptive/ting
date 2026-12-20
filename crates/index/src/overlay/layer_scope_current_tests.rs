// codechi:test zut
use std::cell::Cell;

use super::layer_scope_current::layer_scope_current;

#[test]
fn recorded_paths_and_a_matching_nonempty_digest_are_required() {
    for (label, recorded, stored, current, expected, calls) in [
        ("current", true, Some("a"), "a", true, 1),
        ("missing paths", false, Some("a"), "a", false, 0),
        ("missing digest", true, None, "a", false, 0),
        ("empty digest", true, Some(""), "", false, 0),
        ("changed scope", true, Some("a"), "b", false, 1),
    ] {
        let count = Cell::new(0);
        let digest = || {
            count.set(count.get() + 1);
            current.to_owned()
        };
        assert_eq!(layer_scope_current(recorded, stored, &digest), expected, "{label}");
        assert_eq!(count.get(), calls, "{label}");
    }
}
