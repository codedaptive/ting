// codechi:test zut
use super::include_reaches_below::include_reaches_below;

#[test]
fn zut_include_reaches_below() {
    for (pattern, folder, expected) in [
        ("gen/**", "gen/x/", true),
        ("**/*.rs", "gen/x/", true),
        ("gen/**/x", "gen/y/", true),
        ("gen/*.rs", "gen/x/", false),
        ("gen/sub/**", "gen/sub/x/", true),
        ("gen/sub/**", "gen/other/", false),
        ("gen/", "gen/x/", true),
        ("*.rs", "gen/x/", true),
        ("other/**", "gen/x/", false),
        ("/G?n/[xy]*/file.rs", "gen/x1", true),
        ("gen/{x,y}/file.rs", "gen/x/", false),
        ("gen/sub/", "gen/sub", true),
        ("gen/sub", "gen/sub/", true),
        ("gen/sub", "gen/sub/deep/", true),
        ("/", "gen/", false),
        ("", "gen/", false),
        ("gen/*", "gen/x/", true),
        ("gen/*.rs", "gen/", true),
    ] {
        assert_eq!(include_reaches_below(&[pattern.into()], folder), expected, "{pattern} {folder}");
    }
}
