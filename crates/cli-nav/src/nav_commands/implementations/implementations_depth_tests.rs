// codechi:test zut
//! Depth parsing (fork 4fdda779 src/bin/codegraph.ts:2923).

use super::implementations_depth;

#[test]
fn zut_depth_defaults_parses_and_clamps() {
    for (input, expected) in [
        (None, 1), (Some(""), 1), (Some("abc"), 1), (Some("0"), 1),
        (Some("-3"), 1), (Some("2"), 2), (Some("2x"), 2), (Some("99"), 6),
    ] {
        assert_eq!(implementations_depth(input), expected, "{input:?}");
    }
}
