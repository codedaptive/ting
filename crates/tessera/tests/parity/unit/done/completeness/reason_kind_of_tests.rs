// codechi:test zut
use crate::done::completeness::reason_kind_of;

#[test]
fn zut_reason_kind_of() {
    for (detail, expected) in [
        ("3 unresolved references named parse", Some("unresolved")),
        ("1 unresolved reference named parse", Some("unresolved")),
        ("2 edges bound by name only", Some("name-only")),
        ("dynamic dispatch can reach run, save", Some("dynamic")),
        ("4 files not in the index", Some("not-indexed")),
        ("1 file differs on disk from the index: src/a.rs", Some("stale")),
        ("2 files differ on disk from the index: a.rs, b.rs", Some("stale")),
        ("cut short by the limit of 20", Some("cut-short")),
        ("cut short by depth 2", Some("cut-short")),
        ("the index's last build or sync did not finish, and a sync is finishing it", Some("incomplete-index")),
        ("the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish, and a sync is finishing it: 2 references wait for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish, and a sync is finishing it: 166,980 references wait for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish, and a sync is finishing it: 10 references wait for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish, and a sync is finishing it: 999 references wait for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish, and a sync is finishing it: 1,000 references wait for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish in /r, and a sync is finishing it", Some("incomplete-index")),
        ("the index's last build or sync did not finish in a, b, and a sync is finishing it", Some("incomplete-index")),
        ("the index's last build or sync did not finish in a, b, c, d, e, +2 more, and a sync is finishing it", Some("incomplete-index")),
        ("the index's last build or sync did not finish in a, b, c, d, e, +2 more, and a sync is finishing it: 166,980 references wait for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish in a, and a sync is finishing it: 1 reference waits for resolution", Some("incomplete-index")),
        ("the index's last build or sync did not finish in C:\\r\\a, C:, and a sync is finishing it", Some("incomplete-index")),
        ("the index's last build or sync did not finish in a: 2 references wait for resolution, and a sync is finishing it", None),
        ("the index's last build or sync did not finish in a, b", None),
        ("the index's last build or sync did not finish in a, b: 2 references wait for resolution", None),
        ("the index's last build or sync did not finish in a, b, c, d, e, f, and a sync is finishing it", None),
        ("the index's last build or sync did not finish in a, b, +2 more, and a sync is finishing it", None),
        ("the index's last build or sync did not finish in a, b, c, d, e, +0 more, and a sync is finishing it", None),
        ("the index's last build or sync did not finish in , and a sync is finishing it", None),
        ("the index's last build or sync did not finish, and a sync is finishing it: 1 references wait for resolution", None),
        ("the index's last build or sync did not finish, and a sync is finishing it: 166980 references wait for resolution", None),
        ("the index's last build or sync did not finish, and a sync is finishing it: 0 references wait for resolution", None),
        ("the index's last build or sync did not finish: 2 references wait for resolution", None),
        ("the index's last build or sync did not finish", None),
        ("the index's last build or sync did not finish, and a sync is finishing it: 2 reference waits for resolution", None),
        ("the index's last build or sync did not finish, and a sync is finishing it: 1000 references wait for resolution", None),
        ("query not run: the text search cannot open", Some("not-run")),
        ("files not in the index", None),
        ("0 unresolved references named parse", None),
        ("cut short by ", None),
        ("dynamic dispatch can reach ", None),
        ("unresolved", None),
        ("some files may be missing", None),
    ] {
        assert_eq!(reason_kind_of(detail), expected, "{detail}");
    }
}
