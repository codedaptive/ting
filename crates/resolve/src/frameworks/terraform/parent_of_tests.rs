// codechi:test zut
use super::parent_of::parent_of;

// Fork terraform.ts:243-248, with the port's root spelled "".
#[test]
fn zut_parent_of_walks_up_and_stops_above_the_root() {
    let rows = [
        ("modules/flow-log", Some("modules")),
        ("modules", Some("")),
        ("", None),
    ];
    for (dir, expected) in rows {
        assert_eq!(parent_of(dir), expected, "parent_of({dir:?})");
    }
}
