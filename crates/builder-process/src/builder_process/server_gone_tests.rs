// codechi:test zut
use super::server_gone::server_gone;

#[test]
fn zut_server_gone_when_the_builder_is_handed_to_another_parent() {
    for (label, at_start, now, expected) in [
        ("server still the parent", 4242, 4242, false),
        ("server died, reparented to init", 4242, 1, true),
        ("server died, reparented to a subreaper", 4242, 977, true),
    ] {
        assert_eq!(server_gone(at_start, now), expected, "{label}");
    }
}
