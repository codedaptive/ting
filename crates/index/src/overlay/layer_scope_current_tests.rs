// codechi:test zut
use super::layer_scope_current::layer_scope_current;

#[test]
fn recorded_paths_and_a_matching_nonempty_digest_are_required() {
    for (label, recorded, stored, current, expected) in [
        ("current", true, Some("a"), "a", true),
        ("missing paths", false, Some("a"), "a", false),
        ("missing digest", true, None, "a", false),
        ("empty digest", true, Some(""), "", false),
        ("changed scope", true, Some("a"), "b", false),
    ] {
        assert_eq!(layer_scope_current(recorded, stored, current), expected, "{label}");
    }
}
