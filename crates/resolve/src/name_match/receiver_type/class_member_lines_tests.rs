// codechi:test zit
//! A class's member-declaration lines.

use super::class_member_lines::class_member_lines;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const FILE: &str = "class Screen {
    var cache: ImageCache! // the cache
    /* var hidden: Hidden
       still hidden */ let shown: Shown
    func run() {
        let inner: Inner = Inner()
    }
    let label = \"a { b\"

}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn header_and_body_lines_without_bodies_comments_or_blanks() {
    let ctx = swift_project(&[("Sources/A/S.swift", FILE)]);
    let cls = node_at(&ctx, "Sources/A/S.swift", 1);
    let got = class_member_lines(&cls, &ctx);
    let texts: Vec<(&str, u32)> = got.iter().map(|(t, d)| (t.trim(), *d)).collect();
    assert_eq!(
        texts,
        [
            ("class Screen {", 0),
            ("var cache: ImageCache!", 1),
            ("let shown: Shown", 1),
            ("func run() {", 1),
            ("let label = \"\"", 1),
            ("}", 1),
        ]
    );
}
